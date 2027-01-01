//! The worksheet functions. Each one takes converted arguments and gives a number, a truth value or a text,
//! or a `Fail` that becomes `#VALUE!` or `#NUM!`.
use crate::abi::{
    XLERR_NUM, XLERR_VALUE, XLTYPE_BOOL, XLTYPE_ERR, XLTYPE_INT, XLTYPE_MASK, XLTYPE_MISSING,
    XLTYPE_MULTI, XLTYPE_NIL, XLTYPE_NUM, XLTYPE_STR, Xloper12, into_result,
};
use core::cell::RefCell;
use core::ffi::c_char;
use core::panic::AssertUnwindSafe;
use ricemath_fortranio_capi::{
    RM_FORTRANIO_INVALID_INPUT, RM_FORTRANIO_KIND_INT8, RM_FORTRANIO_KIND_LOGICAL,
    RM_FORTRANIO_KIND_REAL8, RM_FORTRANIO_KIND_TEXT, RM_FORTRANIO_LENGTH, RM_FORTRANIO_OVERFLOW,
    rm_fortranio_compare_arrays, rm_fortranio_compare_text, rm_fortranio_detail,
    rm_fortranio_digits_fixed, rm_fortranio_format_free, rm_fortranio_format_parse,
    rm_fortranio_format_read, rm_fortranio_format_write, rm_fortranio_parse_int_field,
    rm_fortranio_parse_logical_field, rm_fortranio_parse_real_field, rm_fortranio_parse_real_free,
    rm_fortranio_value,
};
use std::panic::catch_unwind;

thread_local! {
    static LAST_ERROR: RefCell<String> = const { RefCell::new(String::new()) };
}

/// An argument that Excel passed, converted.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    /// A number.
    Num(f64),
    /// A text.
    Text(String),
    /// A truth value.
    Bool(bool),
    /// The argument was left out, or the cell is empty.
    Missing,
    /// An error value of a cell.
    Err(i32),
    /// A block of cells, row by row; `None` for a cell that is not a number.
    Block {
        /// Rows.
        rows: usize,
        /// Columns.
        cols: usize,
        /// The cells.
        data: Vec<Option<f64>>,
    },
}

/// A failure: the kind (a code of the C library), the argument name and the reason.
#[derive(Debug, Clone)]
pub struct Fail {
    /// Code of the C library (`RM_FORTRANIO_*`).
    pub kind: i32,
    /// Name of the argument.
    pub arg: String,
    /// Reason.
    pub reason: String,
    /// Position in the text, or 0.
    pub position: u64,
}

impl Fail {
    fn new(kind: i32, arg: &str, reason: &str) -> Self {
        Self {
            kind,
            arg: arg.to_string(),
            reason: reason.to_string(),
            position: 0,
        }
    }
    /// The Excel error code: `#NUM!` for a number out of range, otherwise `#VALUE!`.
    #[must_use]
    pub fn excel_code(&self) -> i32 {
        if self.kind == RM_FORTRANIO_OVERFLOW {
            XLERR_NUM
        } else {
            XLERR_VALUE
        }
    }
    /// The text that `RM.FORTRANIO.LAST_ERROR` gives.
    #[must_use]
    pub fn describe(&self) -> String {
        let kind = match self.kind {
            1 => "InvalidInput",
            2 => "Length",
            3 => "Overflow",
            4 => "NullPointer",
            _ => "Internal",
        };
        format!(
            "{kind}: argument {}: {} (position {})",
            self.arg, self.reason, self.position
        )
    }
}

type Res<T> = Result<T, Fail>;

/// The result of a function.
#[derive(Debug, Clone, PartialEq)]
pub enum Out {
    /// A number.
    Num(f64),
    /// A truth value.
    Bool(bool),
    /// A text.
    Text(String),
}

/// Reads one argument of Excel.
///
/// # Safety
/// `p` is null or points to a valid `Xloper12` (and its block, if any).
#[must_use]
pub unsafe fn read_arg(p: *const Xloper12) -> Arg {
    if p.is_null() {
        return Arg::Missing;
    }
    // SAFETY: by the contract, `p` is valid; the union field read matches the type bits.
    let v = unsafe { &*p };
    match v.xltype & XLTYPE_MASK {
        XLTYPE_NUM => Arg::Num(
            // SAFETY: the matching type tag selects this union member.
            unsafe { v.val.num },
        ),
        XLTYPE_INT => Arg::Num(f64::from(
            // SAFETY: the matching type tag selects this union member.
            unsafe { v.val.int },
        )),
        XLTYPE_BOOL => Arg::Bool(
            // SAFETY: the matching type tag selects this union member.
            unsafe { v.val.xbool } != 0,
        ),
        XLTYPE_ERR => Arg::Err(
            // SAFETY: the matching type tag selects this union member.
            unsafe { v.val.err },
        ),
        XLTYPE_STR => {
            // SAFETY: the matching type tag selects this union member.
            let t = unsafe { v.val.text };
            if t.is_null() {
                return Arg::Text(String::new());
            }
            let n = usize::from(
                // SAFETY: the text allocation begins with its length.
                unsafe { *t },
            );
            // SAFETY: the UTF-16 units follow the length prefix.
            let start = unsafe { t.add(1) };
            // SAFETY: the caller guarantees n live UTF-16 units.
            let units = unsafe { core::slice::from_raw_parts(start, n) };
            Arg::Text(String::from_utf16_lossy(units))
        }
        XLTYPE_MULTI => {
            // SAFETY: the matching type tag selects this union member.
            let a = unsafe { v.val.array };
            let (rows, cols) = (
                usize::try_from(a.rows).unwrap_or(0),
                usize::try_from(a.columns).unwrap_or(0),
            );
            let mut data = Vec::with_capacity(rows.saturating_mul(cols).min(1 << 20));
            if !a.values.is_null() {
                for i in 0..rows * cols {
                    // SAFETY: the block contains rows * cols live values.
                    let cell = unsafe { a.values.add(i) };
                    // SAFETY: cell points to one value in the caller's block.
                    data.push(match unsafe { read_arg(cell) } {
                        Arg::Num(x) => Some(x),
                        _ => None,
                    });
                }
            }
            Arg::Block { rows, cols, data }
        }
        XLTYPE_MISSING | XLTYPE_NIL => Arg::Missing,
        _ => Arg::Err(XLERR_VALUE),
    }
}

fn arg_of(args: &[Arg], i: usize) -> &Arg {
    args.get(i).unwrap_or(&Arg::Missing)
}

fn text(args: &[Arg], i: usize, name: &str) -> Res<String> {
    match arg_of(args, i) {
        Arg::Text(s) => Ok(s.clone()),
        Arg::Num(x) => Ok(format!("{x}")),
        _ => Err(Fail::new(
            RM_FORTRANIO_INVALID_INPUT,
            name,
            "a text is needed",
        )),
    }
}

fn num(args: &[Arg], i: usize, name: &str) -> Res<f64> {
    match arg_of(args, i) {
        Arg::Num(x) => Ok(*x),
        Arg::Bool(b) => Ok(f64::from(u8::from(*b))),
        _ => Err(Fail::new(
            RM_FORTRANIO_INVALID_INPUT,
            name,
            "a number is needed",
        )),
    }
}

fn opt_num(args: &[Arg], i: usize, name: &str, default: f64) -> Res<f64> {
    if matches!(arg_of(args, i), Arg::Missing) {
        Ok(default)
    } else {
        num(args, i, name)
    }
}

/// A whole number from `lo` to `hi`; a number out of range gives `#NUM!`.
fn whole(x: f64, name: &str, lo: f64, hi: f64) -> Res<i64> {
    if x.fract() != 0.0 || x < lo || x > hi || !x.is_finite() {
        return Err(Fail::new(
            RM_FORTRANIO_OVERFLOW,
            name,
            "a whole number in range is needed",
        ));
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "whole rejects nonfinite, fractional and out-of-range values before this required float-to-integer conversion."
    )]
    Ok(x as i64)
}

fn width(args: &[Arg], i: usize, name: &str) -> Res<usize> {
    let x = whole(num(args, i, name)?, name, 0.0, 1e6)?;
    Ok(usize::try_from(x).unwrap_or(0))
}

fn flag(args: &[Arg], i: usize, name: &str) -> Res<i32> {
    Ok(i32::from(opt_num(args, i, name, 0.0)? != 0.0))
}

fn detail() -> rm_fortranio_detail {
    rm_fortranio_detail {
        kind: 0,
        position: 0,
        arg: [0; 32],
        reason: [0; 128],
    }
}

fn cstr(b: &[c_char]) -> String {
    let bytes: Vec<u8> = b
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| u8::from_ne_bytes(c.to_ne_bytes()))
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn check(status: i32, d: &rm_fortranio_detail) -> Res<()> {
    if status == 0 {
        return Ok(());
    }
    Err(Fail {
        kind: status,
        arg: cstr(&d.arg),
        reason: cstr(&d.reason),
        position: d.position,
    })
}

/// Calls a C function that writes a zero ended text; grows the buffer once if it is too small.
fn with_text(
    mut call: impl FnMut(*mut c_char, usize, &mut usize, &mut rm_fortranio_detail) -> i32,
) -> Res<String> {
    let mut cap = 1024usize;
    for _ in 0..2 {
        let mut buf = vec![0u8; cap];
        let mut needed = 0usize;
        let mut d = detail();
        let s = call(buf.as_mut_ptr().cast(), cap, &mut needed, &mut d);
        if s == RM_FORTRANIO_LENGTH && needed > cap {
            cap = needed;
            continue;
        }
        check(s, &d)?;
        buf.truncate(needed.saturating_sub(1));
        return Ok(String::from_utf8_lossy(&buf).into_owned());
    }
    Err(Fail::new(RM_FORTRANIO_LENGTH, "out", "result is too large"))
}

fn real_free(args: &[Arg]) -> Res<Out> {
    let t = text(args, 0, "text")?;
    let mut out = 0.0f64;
    let mut d = detail();
    // SAFETY: the pointers are valid for the length given; `out` and `d` are writable.
    let s = unsafe {
        rm_fortranio_parse_real_free(t.as_ptr().cast(), t.len(), &raw mut out, &raw mut d)
    };
    check(s, &d)?;
    finite(out, "text")
}

fn finite(x: f64, name: &str) -> Res<Out> {
    if x.is_finite() {
        Ok(Out::Num(x))
    } else {
        Err(Fail::new(
            RM_FORTRANIO_OVERFLOW,
            name,
            "the number is not finite",
        ))
    }
}

fn real_field(args: &[Arg]) -> Res<Out> {
    let t = text(args, 0, "text")?;
    let w = width(args, 1, "w")?;
    let dd = width(args, 2, "d")?;
    let scale = i32::try_from(whole(
        opt_num(args, 3, "scale", 0.0)?,
        "scale",
        -1000.0,
        1000.0,
    )?)
    .unwrap_or(0);
    let bz = flag(args, 4, "blanks_zero")?;
    let mut out = 0.0f64;
    let mut d = detail();
    // SAFETY: the pointers are valid for the length given; `out` and `d` are writable.
    let s = unsafe {
        rm_fortranio_parse_real_field(
            t.as_ptr().cast(),
            t.len(),
            w,
            dd,
            scale,
            bz,
            &raw mut out,
            &raw mut d,
        )
    };
    check(s, &d)?;
    finite(out, "text")
}

fn int_field(args: &[Arg]) -> Res<Out> {
    let t = text(args, 0, "text")?;
    let w = width(args, 1, "w")?;
    let bz = flag(args, 2, "blanks_zero")?;
    let mut out = 0i64;
    let mut d = detail();
    // SAFETY: the pointers are valid for the length given; `out` and `d` are writable.
    let s = unsafe {
        rm_fortranio_parse_int_field(t.as_ptr().cast(), t.len(), w, bz, &raw mut out, &raw mut d)
    };
    check(s, &d)?;
    if out.unsigned_abs() > (1u64 << 53) {
        return Err(Fail::new(
            RM_FORTRANIO_OVERFLOW,
            "text",
            "the integer is too large for a cell",
        ));
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "Excel stores numbers as f64, so the C integer must be converted to the cell representation."
    )]
    Ok(Out::Num(out as f64))
}

fn logical_field(args: &[Arg]) -> Res<Out> {
    let t = text(args, 0, "text")?;
    let w = width(args, 1, "w")?;
    let mut out = 0i32;
    let mut d = detail();
    // SAFETY: the pointers are valid for the length given; `out` and `d` are writable.
    let s = unsafe {
        rm_fortranio_parse_logical_field(t.as_ptr().cast(), t.len(), w, &raw mut out, &raw mut d)
    };
    check(s, &d)?;
    Ok(Out::Bool(out != 0))
}

fn digits(args: &[Arg]) -> Res<Out> {
    let x = num(args, 0, "x")?;
    let n = width(args, 1, "d")?;
    // SAFETY: `with_text` gives a writable buffer of `cap` bytes.
    let s =
        with_text(|b, cap, need, d| unsafe { rm_fortranio_digits_fixed(x, n, b, cap, need, d) })?;
    Ok(Out::Text(s))
}

fn library_error(error: ricemath_fortranio::value::Error, arg: &str) -> Fail {
    use ricemath_fortranio::value::ErrorKind;
    Fail {
        kind: if error.kind == ErrorKind::Overflow {
            RM_FORTRANIO_OVERFLOW
        } else {
            RM_FORTRANIO_INVALID_INPUT
        },
        arg: arg.to_string(),
        reason: error.reason,
        position: u64::try_from(error.position).unwrap_or(u64::MAX),
    }
}

fn cell_integer(value: &impl ToString) -> Res<Out> {
    let x: f64 = value
        .to_string()
        .parse()
        .map_err(|_| Fail::new(RM_FORTRANIO_OVERFLOW, "text", "integer conversion failed"))?;
    if x.abs() > 9_007_199_254_740_992.0 {
        return Err(Fail::new(
            RM_FORTRANIO_OVERFLOW,
            "text",
            "the integer is too large for a cell",
        ));
    }
    Ok(Out::Num(x))
}

fn parse_radix_field(args: &[Arg]) -> Res<Out> {
    use ricemath_fortranio::number::{Blanks, parse_radix_field};
    let source = text(args, 0, "text")?;
    let w = width(args, 1, "w")?;
    let radix = u32::try_from(whole(num(args, 2, "radix")?, "radix", 0.0, 36.0)?)
        .map_err(|_| Fail::new(RM_FORTRANIO_OVERFLOW, "radix", "base is out of range"))?;
    let blanks = if flag(args, 3, "blanks_zero")? == 0 {
        Blanks::Null
    } else {
        Blanks::Zero
    };
    let value =
        parse_radix_field(&source, w, radix, blanks).map_err(|e| library_error(e, "text"))?;
    // Check the integer before conversion: rounding must not hide an excess over 2^53.
    if value > (1_u64 << 53) {
        return Err(Fail::new(
            RM_FORTRANIO_OVERFLOW,
            "text",
            "the integer is too large for a cell",
        ));
    }
    cell_integer(&value)
}

fn digits_exp(args: &[Arg]) -> Res<Out> {
    let x = num(args, 0, "x")?;
    finite(x, "x")?;
    let digits = width(args, 1, "n")?;
    let part = whole(opt_num(args, 2, "part", 1.0)?, "part", 1.0, 2.0)?;
    if digits > 32767 {
        return Err(Fail::new(
            RM_FORTRANIO_LENGTH,
            "n",
            "too many digits for a cell",
        ));
    }
    let (text, exponent) = ricemath_fortranio::number::digits_exp(x, digits);
    if part == 2 {
        Ok(Out::Num(f64::from(exponent)))
    } else {
        Ok(Out::Text(text))
    }
}

fn expand_tabs(args: &[Arg]) -> Res<Out> {
    let source = text(args, 0, "text")?;
    Ok(Out::Text(ricemath_fortranio::fixed::expand_tabs(&source)))
}

fn list_read(args: &[Arg]) -> Res<Out> {
    use ricemath_fortranio::list::{ListOptions, read_list_with};
    use ricemath_fortranio::value::{Kind, Value};
    let source = text(args, 0, "text")?;
    let types = text(args, 1, "kinds")?;
    let index = usize::try_from(whole(num(args, 2, "index")?, "index", 1.0, 12.0)?)
        .map_err(|_| Fail::new(RM_FORTRANIO_OVERFLOW, "index", "index is out of range"))?;
    let mut kinds = Vec::new();
    let mut values = Vec::new();
    for item in types.split(',') {
        if kinds.len() == 12 {
            return Err(Fail::new(
                RM_FORTRANIO_LENGTH,
                "kinds",
                "at most twelve items are supported",
            ));
        }
        let (kind, value) = match item.trim() {
            "R8" => (Kind::Real8, Value::Real8(0.0)),
            "I4" => (Kind::Int4, Value::Int4(0)),
            "I8" => (Kind::Int8, Value::Int(0)),
            "L" => (Kind::Logical, Value::Logical(false)),
            item => {
                let len = item
                    .strip_prefix('A')
                    .and_then(|s| s.parse::<usize>().ok())
                    .filter(|n| *n <= 32767)
                    .ok_or_else(|| {
                        Fail::new(
                            RM_FORTRANIO_INVALID_INPUT,
                            "kinds",
                            "use R8, I4, I8, L or A followed by a text width",
                        )
                    })?;
                (Kind::Text(len), Value::Text(String::new()))
            }
        };
        kinds.push(kind);
        values.push(value);
    }
    if index > kinds.len() {
        return Err(Fail::new(
            RM_FORTRANIO_OVERFLOW,
            "index",
            "index exceeds the number of kinds",
        ));
    }
    let options = ListOptions {
        decimal_comma: flag(args, 3, "decimal_comma")? != 0,
    };
    let set = read_list_with(&source, &kinds, &mut values, &options)
        .map_err(|e| library_error(e, "text"))?;
    if !set.get(index - 1).copied().unwrap_or(false) {
        return Err(Fail::new(
            RM_FORTRANIO_INVALID_INPUT,
            "text",
            "selected item is unset by a null item or slash",
        ));
    }
    match values.get(index - 1) {
        Some(Value::Real8(x)) => finite(*x, "text"),
        Some(Value::Int(x)) if x.unsigned_abs() <= (1_u64 << 53) => cell_integer(x),
        Some(Value::Int4(x)) => cell_integer(x),
        Some(Value::Logical(b)) => Ok(Out::Bool(*b)),
        Some(Value::Text(s)) => Ok(Out::Text(s.clone())),
        _ => Err(Fail::new(
            RM_FORTRANIO_OVERFLOW,
            "text",
            "the integer is too large for a cell",
        )),
    }
}

fn list_write(args: &[Arg]) -> Res<Out> {
    use ricemath_fortranio::value::ValueRef;
    let mut values = Vec::new();
    for (index, name) in ["value1", "value2", "value3", "value4"].iter().enumerate() {
        match arg_of(args, index) {
            Arg::Missing if index > 0 => {}
            Arg::Num(x) => {
                finite(*x, name)?;
                values.push(ValueRef::Real8(*x));
            }
            Arg::Bool(b) => values.push(ValueRef::Logical(*b)),
            Arg::Text(s) => values.push(ValueRef::Text(s)),
            _ => {
                return Err(Fail::new(
                    RM_FORTRANIO_INVALID_INPUT,
                    name,
                    "a number, text or truth value is needed",
                ));
            }
        }
    }
    Ok(Out::Text(
        ricemath_fortranio::list::write_list(&values, 80).join("\n"),
    ))
}

fn zero_value(kind: i32) -> rm_fortranio_value {
    rm_fortranio_value {
        kind,
        i: 0,
        re: 0.0,
        im: 0.0,
        text: core::ptr::null_mut(),
        text_len: 0,
    }
}

fn parse_format(f: &str) -> Res<*mut ricemath_fortranio_capi::rm_fortranio_format> {
    let mut h = core::ptr::null_mut();
    let mut d = detail();
    // SAFETY: the text pointer is valid for its length; `h` and `d` are writable.
    let s =
        unsafe { rm_fortranio_format_parse(f.as_ptr().cast(), f.len(), &raw mut h, &raw mut d) };
    check(s, &d)?;
    Ok(h)
}

fn format_write(args: &[Arg]) -> Res<Out> {
    let f = text(args, 0, "format")?;
    let names = ["value1", "value2", "value3", "value4"];
    let mut items: Vec<(&str, &Arg)> = Vec::new();
    for (k, n) in names.iter().enumerate() {
        let a = arg_of(args, k + 1);
        if matches!(a, Arg::Missing) {
            break;
        }
        items.push((n, a));
    }
    let texts: Vec<String> = items
        .iter()
        .map(|(_, a)| {
            if let Arg::Text(s) = a {
                s.clone()
            } else {
                String::new()
            }
        })
        .collect();
    // Each number is tried as a real first; when the FORMAT fails, whole numbers are tried as integers,
    // in every combination (at most 4 values).
    let candidates: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, (_, a))| matches!(a, Arg::Num(x) if x.fract() == 0.0 && x.abs() < 9e15))
        .map(|(k, _)| k)
        .collect();
    let mut first: Option<Fail> = None;
    for mask in 0u32..(1 << candidates.len()) {
        let as_int = |k: usize| {
            candidates
                .iter()
                .position(|&c| c == k)
                .is_some_and(|bit| mask >> bit & 1 == 1)
        };
        let mut vals = Vec::new();
        for (k, (n, a)) in items.iter().enumerate() {
            let mut v = zero_value(RM_FORTRANIO_KIND_REAL8);
            match a {
                Arg::Num(x) if as_int(k) => {
                    v.kind = RM_FORTRANIO_KIND_INT8;
                    v.i = whole(*x, n, -9e15, 9e15)?;
                }
                Arg::Num(x) => v.re = *x,
                Arg::Bool(b) => {
                    v.kind = RM_FORTRANIO_KIND_LOGICAL;
                    v.i = i64::from(*b);
                }
                Arg::Text(_) => {
                    v.kind = RM_FORTRANIO_KIND_TEXT;
                    let text = texts.get(k).ok_or_else(|| {
                        Fail::new(RM_FORTRANIO_INVALID_INPUT, n, "missing text value")
                    })?;
                    v.text = text.as_ptr().cast_mut().cast();
                    v.text_len = text.len();
                }
                _ => {
                    return Err(Fail::new(
                        RM_FORTRANIO_INVALID_INPUT,
                        n,
                        "a number, text or truth value is needed",
                    ));
                }
            }
            vals.push(v);
        }
        let h = parse_format(&f)?;
        // SAFETY: `h` is a parsed format; the values and the text buffers are valid for this call.
        let r = with_text(|b, cap, need, d| unsafe {
            rm_fortranio_format_write(h, vals.as_ptr(), vals.len(), b, cap, need, d)
        });
        // SAFETY: `h` came from `rm_fortranio_format_parse` and is freed once.
        unsafe { rm_fortranio_format_free(h) };
        match r {
            Ok(s) => return Ok(Out::Text(s.trim_end_matches('\n').to_string())),
            Err(e) => first = first.or(Some(e)),
        }
    }
    Err(first.unwrap_or_else(|| Fail::new(RM_FORTRANIO_INVALID_INPUT, "format", "write failed")))
}

fn format_read(args: &[Arg]) -> Res<Out> {
    let f = text(args, 0, "format")?;
    let rec = text(args, 1, "record")?;
    let index = usize::try_from(whole(num(args, 2, "index")?, "index", 1.0, 12.0)?).unwrap_or(1);
    let mut records = rec;
    records.push('\n');
    // The kind of each item is not known: real and integer are tried in every combination for the first `index` items.
    let mut first: Option<Fail> = None;
    for mask in 0u32..(1 << index) {
        let h = parse_format(&f)?;
        let mut vals: Vec<rm_fortranio_value> = (0..index)
            .map(|k| {
                zero_value(if mask >> k & 1 == 1 {
                    RM_FORTRANIO_KIND_INT8
                } else {
                    RM_FORTRANIO_KIND_REAL8
                })
            })
            .collect();
        let mut d = detail();
        // SAFETY: `h` is a parsed format; the buffers are valid for their lengths.
        let s = unsafe {
            rm_fortranio_format_read(
                h,
                records.as_ptr().cast(),
                records.len(),
                vals.as_mut_ptr(),
                index,
                &raw mut d,
            )
        };
        // SAFETY: `h` came from `rm_fortranio_format_parse` and is freed once.
        unsafe { rm_fortranio_format_free(h) };
        match check(s, &d) {
            Ok(()) => {
                let v = vals.get(index - 1).ok_or_else(|| {
                    Fail::new(RM_FORTRANIO_INVALID_INPUT, "record", "missing value")
                })?;
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "Excel stores numbers as f64, so the C integer must be converted to the cell representation."
                )]
                return finite(
                    if v.kind == RM_FORTRANIO_KIND_REAL8 {
                        v.re
                    } else {
                        v.i as f64
                    },
                    "record",
                );
            }
            Err(e) => first = first.or(Some(e)),
        }
    }
    Err(first.unwrap_or_else(|| Fail::new(RM_FORTRANIO_INVALID_INPUT, "record", "read failed")))
}

fn fixed_columns(args: &[Arg]) -> Res<Out> {
    let line = text(args, 0, "line")?;
    let spec = text(args, 1, "widths")?;
    let index = usize::try_from(whole(num(args, 2, "index")?, "index", 1.0, 10000.0)?).unwrap_or(1);
    let mut widths = Vec::new();
    for part in spec.split(',') {
        let w: usize = part.trim().parse().map_err(|_| {
            Fail::new(
                RM_FORTRANIO_INVALID_INPUT,
                "widths",
                "a list of whole numbers with commas is needed",
            )
        })?;
        widths.push(w);
    }
    let fields = ricemath_fortranio::fixed::fixed_columns(&line, &widths, false);
    fields
        .get(index - 1)
        .map(|s| Out::Text(s.clone()))
        .ok_or_else(|| {
            Fail::new(
                RM_FORTRANIO_OVERFLOW,
                "index",
                "the index is larger than the number of fields",
            )
        })
}

fn tolerances(
    args: &[Arg],
    at: usize,
) -> Res<ricemath_fortranio_capi::rm_fortranio_compare_options> {
    let abs_tol = opt_num(args, at, "abs_tol", 0.0)?;
    let rel_tol = opt_num(args, at + 1, "rel_tol", 0.0)?;
    if abs_tol < 0.0 || rel_tol < 0.0 {
        return Err(Fail::new(
            RM_FORTRANIO_OVERFLOW,
            "abs_tol",
            "a tolerance cannot be negative",
        ));
    }
    Ok(ricemath_fortranio_capi::rm_fortranio_compare_options {
        abs_tol,
        rel_tol,
        printed_digits: 0,
        nan_equal: 0,
        exact_blanks: 0,
    })
}

fn compare_text(args: &[Arg]) -> Res<Out> {
    let a = text(args, 0, "a")?;
    let b = text(args, 1, "b")?;
    let o = tolerances(args, 2)?;
    let mut equal = 0i32;
    // SAFETY: the texts are valid for their lengths; `with_text` gives a writable buffer.
    with_text(|buf, cap, need, d| unsafe {
        rm_fortranio_compare_text(
            a.as_ptr().cast(),
            a.len(),
            b.as_ptr().cast(),
            b.len(),
            &raw const o,
            buf,
            cap,
            need,
            &raw mut equal,
            d,
        )
    })?;
    Ok(Out::Bool(equal != 0))
}

fn block(a: &Arg, name: &str) -> Res<(usize, usize, Vec<Option<f64>>)> {
    match a {
        Arg::Num(x) => Ok((1, 1, vec![Some(*x)])),
        Arg::Block { rows, cols, data } => Ok((*rows, *cols, data.clone())),
        _ => Err(Fail::new(
            RM_FORTRANIO_INVALID_INPUT,
            name,
            "a number or a range of numbers is needed",
        )),
    }
}

fn column_major(rows: usize, cols: usize, data: &[Option<f64>], name: &str) -> Res<Vec<f64>> {
    let mut out = Vec::with_capacity(data.len());
    for c in 0..cols {
        for r in 0..rows {
            out.push(data.get(r * cols + c).copied().flatten().ok_or_else(|| {
                Fail::new(
                    RM_FORTRANIO_INVALID_INPUT,
                    name,
                    "each cell must be a number",
                )
            })?);
        }
    }
    Ok(out)
}

fn compare_ranges(args: &[Arg]) -> Res<Out> {
    let (ra, ca, da) = block(arg_of(args, 0), "a")?;
    let (rb, cb, db) = block(arg_of(args, 1), "b")?;
    if (ra, ca) != (rb, cb) {
        return Err(Fail::new(
            RM_FORTRANIO_INVALID_INPUT,
            "b",
            "the two ranges must have the same shape",
        ));
    }
    let o = tolerances(args, 2)?;
    let a = column_major(ra, ca, &da, "a")?;
    let b = column_major(rb, cb, &db, "b")?;
    let shape = [ra, ca];
    let mut equal = 0i32;
    // SAFETY: the arrays hold `n` doubles, the shape has 2 entries; `with_text` gives a writable buffer.
    with_text(|buf, cap, need, d| unsafe {
        rm_fortranio_compare_arrays(
            a.as_ptr(),
            b.as_ptr(),
            a.len(),
            shape.as_ptr(),
            2,
            &raw const o,
            buf,
            cap,
            need,
            &raw mut equal,
            d,
        )
    })?;
    Ok(Out::Bool(equal != 0))
}

fn last_error(_args: &[Arg]) -> Out {
    Out::Text(LAST_ERROR.with(|e| e.borrow().clone()))
}

/// One registered function.
#[derive(Debug)]
pub struct FnDef {
    /// The worksheet name, `RM.FORTRANIO.<NAME>`.
    pub name: &'static str,
    /// The exported symbol.
    pub export: &'static str,
    /// Name and help text of each argument.
    pub args: &'static [(&'static str, &'static str)],
    /// Help text of the function.
    pub help: &'static str,
    /// The function.
    pub run: fn(&[Arg]) -> Res<Out>,
}

const T: &str = "Text of the field or record";

/// All functions of the add-in.
pub static FUNCTIONS: &[FnDef] = &[
    FnDef {
        name: "RM.FORTRANIO.PARSE_REAL_FREE",
        export: "rm_xll_parse_real_free",
        run: real_free,
        args: &[(
            "text",
            "Number as Fortran list-directed text, for example 1.5D3 or 1.5-3",
        )],
        help: "Reads a real number from Fortran text (D exponent, missing exponent letter)",
    },
    FnDef {
        name: "RM.FORTRANIO.PARSE_REAL_FIELD",
        export: "rm_xll_parse_real_field",
        run: real_field,
        args: &[
            ("text", T),
            ("w", "Field width in characters"),
            ("d", "Digits after the implied decimal point"),
            ("scale", "Scale factor k of kP (default 0)"),
            (
                "blanks_zero",
                "1 reads blanks as zeros (BZ), 0 ignores them (BN)",
            ),
        ],
        help: "Reads a real number from a fixed width field as the F, E, D or G edit descriptor does",
    },
    FnDef {
        name: "RM.FORTRANIO.PARSE_INT_FIELD",
        export: "rm_xll_parse_int_field",
        run: int_field,
        args: &[
            ("text", T),
            ("w", "Field width in characters"),
            (
                "blanks_zero",
                "1 reads blanks as zeros (BZ), 0 ignores them (BN)",
            ),
        ],
        help: "Reads a whole number from a fixed width field as the I edit descriptor does",
    },
    FnDef {
        name: "RM.FORTRANIO.PARSE_LOGICAL_FIELD",
        export: "rm_xll_parse_logical_field",
        run: logical_field,
        args: &[("text", T), ("w", "Field width in characters")],
        help: "Reads a truth value from a field as the L edit descriptor does",
    },
    FnDef {
        name: "RM.FORTRANIO.DIGITS_FIXED",
        export: "rm_xll_digits_fixed",
        run: digits,
        args: &[("x", "The number"), ("d", "Digits after the decimal point")],
        help: "Exact decimal digits of a number with d digits after the point, rounded half to even on the binary value",
    },
    FnDef {
        name: "RM.FORTRANIO.FORMAT_WRITE",
        export: "rm_xll_format_write",
        run: format_write,
        args: &[
            ("format", "Fortran FORMAT, for example (I5,F8.3)"),
            ("value1", "First value: number, text or truth value"),
            ("value2", "Second value (optional)"),
            ("value3", "Third value (optional)"),
            ("value4", "Fourth value (optional)"),
        ],
        help: "Writes one record with a Fortran FORMAT as gfortran does",
    },
    FnDef {
        name: "RM.FORTRANIO.FORMAT_READ",
        export: "rm_xll_format_read",
        run: format_read,
        args: &[
            ("format", "Fortran FORMAT, for example (I5,F8.3)"),
            ("record", "Text of one input record"),
            ("index", "Which item to give, counted from 1"),
        ],
        help: "Reads one record with a Fortran FORMAT and gives one numeric item",
    },
    FnDef {
        name: "RM.FORTRANIO.FIXED_COLUMNS",
        export: "rm_xll_fixed_columns",
        run: fixed_columns,
        args: &[
            ("line", "Card image or line of text"),
            (
                "widths",
                "Field widths separated by commas, for example 4,2,3",
            ),
            ("index", "Which field to give, counted from 1"),
        ],
        help: "Cuts a line into fixed width fields and gives one of them",
    },
    FnDef {
        name: "RM.FORTRANIO.COMPARE_TEXT",
        export: "rm_xll_compare_text",
        run: compare_text,
        args: &[
            ("a", "First text"),
            ("b", "Second text"),
            ("abs_tol", "Absolute tolerance (default 0)"),
            ("rel_tol", "Relative tolerance (default 0)"),
        ],
        help: "TRUE when two texts are equal after their numbers are compared with the tolerances",
    },
    FnDef {
        name: "RM.FORTRANIO.COMPARE_RANGES",
        export: "rm_xll_compare_ranges",
        run: compare_ranges,
        args: &[
            ("a", "First range of numbers"),
            ("b", "Second range of numbers, same shape"),
            ("abs_tol", "Absolute tolerance (default 0)"),
            ("rel_tol", "Relative tolerance (default 0)"),
        ],
        help: "TRUE when each pair of cells of two ranges agrees within the tolerances",
    },
    FnDef {
        name: "RM.FORTRANIO.LAST_ERROR",
        export: "rm_xll_last_error",
        run: |args| Ok(last_error(args)),
        args: &[],
        help: "Text of the last error of this add-in: its kind, the argument name and the reason",
    },
    FnDef {
        name: "RM.FORTRANIO.PARSE_RADIX_FIELD",
        export: "rm_xll_parse_radix_field",
        run: parse_radix_field,
        args: &[
            ("text", "Text of the field"),
            ("w", "Field width"),
            ("radix", "Base: 2, 8 or 16"),
            ("blanks_zero", "1 reads blanks as zeros (default 0)"),
        ],
        help: "Reads a binary, octal or hexadecimal field",
    },
    FnDef {
        name: "RM.FORTRANIO.DIGITS_EXP",
        export: "rm_xll_digits_exp",
        run: digits_exp,
        args: &[
            ("x", "Finite number"),
            ("n", "Number of significant digits"),
            (
                "part",
                "1 gives digit text (default), 2 gives the decimal exponent",
            ),
        ],
        help: "Exact significant digits or decimal exponent",
    },
    FnDef {
        name: "RM.FORTRANIO.EXPAND_TABS",
        export: "rm_xll_expand_tabs",
        run: expand_tabs,
        args: &[("text", "Text with tabs")],
        help: "Replaces tabs with blanks to the next tab stop",
    },
    FnDef {
        name: "RM.FORTRANIO.LIST_READ",
        export: "rm_xll_list_read",
        run: list_read,
        args: &[
            ("text", "List-directed text"),
            (
                "kinds",
                "Comma-separated R8, I4, I8, L or Awidth, at most twelve",
            ),
            ("index", "Item counted from 1"),
            (
                "decimal_comma",
                "1 uses decimal comma and semicolon separators (default 0)",
            ),
        ],
        help: "Reads one selected list-directed item; unset items give an error",
    },
    FnDef {
        name: "RM.FORTRANIO.LIST_WRITE",
        export: "rm_xll_list_write",
        run: list_write,
        args: &[
            ("value1", "First value: number, text or truth value"),
            ("value2", "Second value (optional)"),
            ("value3", "Third value (optional)"),
            ("value4", "Fourth value (optional)"),
        ],
        help: "Writes list-directed text with line length 80",
    },
];

/// Runs a function of the table by its worksheet name with the given arguments. No panic leaves this function.
#[must_use]
pub fn call(def: &FnDef, args: &[Arg]) -> Xloper12 {
    let r = catch_unwind(AssertUnwindSafe(|| (def.run)(args)));
    let (v, err) = match r {
        Ok(Ok(Out::Num(x))) => (Xloper12::num(x), None),
        Ok(Ok(Out::Bool(b))) => (Xloper12::boolean(b), None),
        Ok(Ok(Out::Text(s))) => match Xloper12::text(&s) {
            Some(v) => (v, None),
            None => (
                Xloper12::error(XLERR_VALUE),
                Some(Fail::new(
                    RM_FORTRANIO_LENGTH,
                    "result",
                    "text is longer than 32767 characters",
                )),
            ),
        },
        Ok(Err(f)) => (Xloper12::error(f.excel_code()), Some(f)),
        Err(_) => (
            Xloper12::error(XLERR_VALUE),
            Some(Fail::new(5, "", "internal error")),
        ),
    };
    if def.name != "RM.FORTRANIO.LAST_ERROR" {
        if let Some(f) = err {
            LAST_ERROR.with(|e| *e.borrow_mut() = f.describe());
        }
    }
    v
}

/// Entry for an exported symbol: converts the pointers, runs the function, gives a result for `xlAutoFree12`.
///
/// # Safety
/// Each pointer is null or points to a valid `Xloper12`.
#[must_use]
pub unsafe fn entry(index: usize, ptrs: &[*const Xloper12]) -> *mut Xloper12 {
    let Some(def) = FUNCTIONS.get(index) else {
        return into_result(Xloper12::error(XLERR_VALUE));
    };
    // SAFETY: by the contract of this function.
    let args: Vec<Arg> = ptrs.iter().map(|&p| unsafe { read_arg(p) }).collect();
    into_result(call(def, &args))
}
