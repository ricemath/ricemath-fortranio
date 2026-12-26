//! C interface of `ricemath-fortranio`.
//!
//! Every export is `rm_fortranio_<name>` and returns an `i32` status. The functions keep no thread-local state and
//! never let a panic cross the C boundary. On an error the output arguments keep their values; only the optional
//! detail struct and, for a buffer that is too small, the `needed` count are written. The crate uses `unsafe` only to
//! read and write the memory that the caller passes; each use has a `// SAFETY:` comment.
#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]

use core::ffi::c_char;
use ricemath_fortranio::capture::{CaseReader, Data, Dir, Tolerances, replay};
use ricemath_fortranio::compare::{self, Options, Tolerance};
use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::parse::parse as parse_format;
use ricemath_fortranio::format::read::read_formatted;
use ricemath_fortranio::format::write::write_formatted;
use ricemath_fortranio::list;
use ricemath_fortranio::number::{self, Blanks};
use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, RecordWriter, Records};
use ricemath_fortranio::value::{ErrorKind, Kind, Value, ValueRef};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Success.
pub const RM_FORTRANIO_OK: i32 = 0;
/// The input is not valid (Rust rejected it).
pub const RM_FORTRANIO_INVALID_INPUT: i32 = 1;
/// A length is wrong or a caller buffer is too small.
pub const RM_FORTRANIO_LENGTH: i32 = 2;
/// A value does not fit its type.
pub const RM_FORTRANIO_OVERFLOW: i32 = 3;
/// A required pointer is null.
pub const RM_FORTRANIO_NULL_POINTER: i32 = 4;
/// A bug in the library (a panic was caught).
pub const RM_FORTRANIO_INTERNAL: i32 = 5;

/// Kind code: 4-byte integer.
pub const RM_FORTRANIO_KIND_INT4: i32 = 0;
/// Kind code: 8-byte integer.
pub const RM_FORTRANIO_KIND_INT8: i32 = 1;
/// Kind code: single real.
pub const RM_FORTRANIO_KIND_REAL4: i32 = 2;
/// Kind code: double real.
pub const RM_FORTRANIO_KIND_REAL8: i32 = 3;
/// Kind code: single complex.
pub const RM_FORTRANIO_KIND_COMPLEX4: i32 = 4;
/// Kind code: double complex.
pub const RM_FORTRANIO_KIND_COMPLEX8: i32 = 5;
/// Kind code: logical.
pub const RM_FORTRANIO_KIND_LOGICAL: i32 = 6;
/// Kind code: character text.
pub const RM_FORTRANIO_KIND_TEXT: i32 = 7;

/// Detail of an error.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct rm_fortranio_detail {
    /// The status kind.
    pub kind: i32,
    /// Byte position in the input, when known.
    pub position: u64,
    /// Name of the argument, zero ended.
    pub arg: [c_char; 32],
    /// Reason, zero ended.
    pub reason: [c_char; 128],
}

/// A tagged value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct rm_fortranio_value {
    /// One of the `RM_FORTRANIO_KIND_*` codes.
    pub kind: i32,
    /// Integer and logical value.
    pub i: i64,
    /// Real value, or the real part.
    pub re: f64,
    /// Imaginary part.
    pub im: f64,
    /// Text; for a read it is a caller buffer of `text_len` bytes.
    pub text: *mut c_char,
    /// Length of the text.
    pub text_len: usize,
}

/// Options of a comparison. A null pointer means exact numbers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct rm_fortranio_compare_options {
    /// Absolute tolerance.
    pub abs_tol: f64,
    /// Relative tolerance.
    pub rel_tol: f64,
    /// Non-zero: agree to one unit of the last printed place.
    pub printed_digits: i32,
    /// Non-zero: NaN agrees with NaN.
    pub nan_equal: i32,
    /// Non-zero: do not join blanks.
    pub exact_blanks: i32,
}

/// A parsed FORMAT.
pub struct rm_fortranio_format(Format);
/// A reader of unformatted records.
pub struct rm_fortranio_records {
    data: Vec<u8>,
    layout: Layout,
    pos: usize,
}
/// A writer of unformatted records.
pub struct rm_fortranio_writer(RecordWriter);

struct E {
    kind: i32,
    arg: &'static str,
    reason: String,
    position: u64,
}

type R<T = ()> = Result<T, E>;

fn e(kind: i32, arg: &'static str, reason: &str) -> E {
    E {
        kind,
        arg,
        reason: reason.to_string(),
        position: 0,
    }
}

fn from_err(arg: &'static str, x: &ricemath_fortranio::value::Error) -> E {
    let kind = match x.kind {
        ErrorKind::Overflow => RM_FORTRANIO_OVERFLOW,
        ErrorKind::Limit => RM_FORTRANIO_LENGTH,
        _ => RM_FORTRANIO_INVALID_INPUT,
    };
    E {
        kind,
        arg,
        reason: x.reason.clone(),
        position: x.position as u64,
    }
}

fn fill(dst: &mut [c_char], s: &str) {
    let mut n = 0;
    for (d, b) in dst.iter_mut().zip(s.bytes()).take(dst.len() - 1) {
        *d = b as c_char;
        n += 1;
    }
    dst[n] = 0;
}

/// Runs `f`, turns a panic into `INTERNAL` and fills the optional detail on an error.
unsafe fn run(detail: *mut rm_fortranio_detail, f: impl FnOnce() -> R) -> i32 {
    let r = catch_unwind(AssertUnwindSafe(f))
        .unwrap_or_else(|_| Err(e(RM_FORTRANIO_INTERNAL, "", "internal error")));
    match r {
        Ok(()) => RM_FORTRANIO_OK,
        Err(x) => {
            if !detail.is_null() {
                // SAFETY: the caller promises that a non-null detail points to a writable struct.
                let d = unsafe { &mut *detail };
                d.kind = x.kind;
                d.position = x.position;
                fill(&mut d.arg, x.arg);
                fill(&mut d.reason, &x.reason);
            }
            x.kind
        }
    }
}

/// Input slice from pointer and length. A null pointer with length 0 is an empty slice.
macro_rules! slice {
    ($p:expr, $n:expr, $name:expr) => {{
        let (p, n) = ($p, $n);
        if n == 0 {
            &[][..]
        } else if p.is_null() {
            return Err(e(RM_FORTRANIO_NULL_POINTER, $name, "null pointer"));
        } else {
            // SAFETY: the caller promises that `p` points to `n` readable elements.
            unsafe { core::slice::from_raw_parts(p, n) }
        }
    }};
}

macro_rules! text {
    ($p:expr, $n:expr, $name:expr) => {{
        let b: &[u8] = slice!($p.cast::<u8>(), $n, $name);
        match core::str::from_utf8(b) {
            Ok(s) => s,
            Err(x) => {
                let mut z = e(RM_FORTRANIO_INVALID_INPUT, $name, "text is not UTF-8");
                z.position = x.valid_up_to() as u64;
                return Err(z);
            }
        }
    }};
}

/// Pointer that must not be null.
macro_rules! nn {
    ($p:expr, $name:expr) => {{
        if $p.is_null() {
            return Err(e(RM_FORTRANIO_NULL_POINTER, $name, "null pointer"));
        }
    }};
}

/// Writes one value through a non-null pointer.
macro_rules! put {
    ($p:expr, $v:expr) => {
        // SAFETY: the pointer was checked to be non-null; the caller promises that it is writable.
        unsafe { *$p = $v }
    };
}

/// Copies bytes to a caller buffer. `nul` adds a zero byte. Sets `needed`; a short buffer is `LENGTH`.
fn put_bytes(out: *mut u8, cap: usize, needed: *mut usize, s: &[u8], nul: bool) -> R {
    nn!(needed, "needed");
    let need = s.len() + usize::from(nul);
    put!(needed, need);
    if cap < need {
        return Err(e(RM_FORTRANIO_LENGTH, "out", "buffer is too small"));
    }
    if need > 0 {
        nn!(out, "out");
        // SAFETY: `out` is non-null and the caller promises `cap >= need` writable bytes.
        let dst = unsafe { core::slice::from_raw_parts_mut(out, need) };
        dst[..s.len()].copy_from_slice(s);
        if nul {
            dst[s.len()] = 0;
        }
    }
    Ok(())
}

fn blanks(b: i32) -> Blanks {
    if b == 0 { Blanks::Null } else { Blanks::Zero }
}

// ---- numbers ----

/// Reads a real number in list-directed form (double).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_parse_real_free(
    text: *const c_char,
    len: usize,
    out: *mut f64,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let t = text!(text, len, "text");
            let v = number::parse_real_free(t).map_err(|x| from_err("text", &x))?;
            put!(out, v);
            Ok(())
        })
    }
}

/// Reads a real number in list-directed form (single).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_parse_real_free_f32(
    text: *const c_char,
    len: usize,
    out: *mut f32,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let t = text!(text, len, "text");
            let v = number::parse_real_free_f32(t).map_err(|x| from_err("text", &x))?;
            put!(out, v);
            Ok(())
        })
    }
}

/// Reads an `Fw.d` field (double). `blanks`: 0 null, else zero. `scale` is the `P` factor.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_parse_real_field(
    text: *const c_char,
    len: usize,
    w: usize,
    d: usize,
    scale: i32,
    blanks_zero: i32,
    out: *mut f64,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let t = text!(text, len, "text");
            let v = number::parse_real_field(t, w, d, scale, blanks(blanks_zero))
                .map_err(|x| from_err("text", &x))?;
            put!(out, v);
            Ok(())
        })
    }
}

/// Reads an `Fw.d` field (single).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_parse_real_field_f32(
    text: *const c_char,
    len: usize,
    w: usize,
    d: usize,
    scale: i32,
    blanks_zero: i32,
    out: *mut f32,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let t = text!(text, len, "text");
            let v = number::parse_real_field_f32(t, w, d, scale, blanks(blanks_zero))
                .map_err(|x| from_err("text", &x))?;
            put!(out, v);
            Ok(())
        })
    }
}

/// Reads an `Iw` field (Rust `i64`, C `int64_t`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_parse_int_field(
    text: *const c_char,
    len: usize,
    w: usize,
    blanks_zero: i32,
    out: *mut i64,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let t = text!(text, len, "text");
            let v = number::parse_int_field(t, w, blanks(blanks_zero))
                .map_err(|x| from_err("text", &x))?;
            put!(out, v);
            Ok(())
        })
    }
}

/// Reads a `Bw`, `Ow` or `Zw` field; `radix` is 2, 8 or 16.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_parse_radix_field(
    text: *const c_char,
    len: usize,
    w: usize,
    radix: u32,
    blanks_zero: i32,
    out: *mut u64,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let t = text!(text, len, "text");
            let v = number::parse_radix_field(t, w, radix, blanks(blanks_zero))
                .map_err(|x| from_err("text", &x))?;
            put!(out, v);
            Ok(())
        })
    }
}

/// Reads an `Lw` field; the result is 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_parse_logical_field(
    text: *const c_char,
    len: usize,
    w: usize,
    out: *mut i32,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let t = text!(text, len, "text");
            let v = number::parse_logical_field(t, w).map_err(|x| from_err("text", &x))?;
            put!(out, i32::from(v));
            Ok(())
        })
    }
}

/// Exact digits of `x` with `d` places after the point, zero ended, in a caller buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_digits_fixed(
    x: f64,
    d: usize,
    out: *mut c_char,
    cap: usize,
    needed: *mut usize,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            let s = number::digits_fixed(x, d);
            put_bytes(out.cast(), cap, needed, s.as_bytes(), true)
        })
    }
}

/// `n` significant digits of `x` and the decimal exponent, zero ended.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_digits_exp(
    x: f64,
    n: usize,
    out: *mut c_char,
    cap: usize,
    needed: *mut usize,
    exponent: *mut i32,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(exponent, "exponent");
            let (s, ex) = number::digits_exp(x, n);
            put_bytes(out.cast(), cap, needed, s.as_bytes(), true)?;
            put!(exponent, ex);
            Ok(())
        })
    }
}

/// Replaces tabs by blanks to the next multiple of 8 columns, zero ended.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_expand_tabs(
    text: *const c_char,
    len: usize,
    out: *mut c_char,
    cap: usize,
    needed: *mut usize,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            let t = text!(text, len, "text");
            let s = ricemath_fortranio::fixed::expand_tabs(t);
            put_bytes(out.cast(), cap, needed, s.as_bytes(), true)
        })
    }
}

// ---- tagged values ----

fn kind_of(v: &rm_fortranio_value) -> R<Kind> {
    Ok(match v.kind {
        RM_FORTRANIO_KIND_INT4 => Kind::Int4,
        RM_FORTRANIO_KIND_INT8 => Kind::Int8,
        RM_FORTRANIO_KIND_REAL4 => Kind::Real4,
        RM_FORTRANIO_KIND_REAL8 => Kind::Real8,
        RM_FORTRANIO_KIND_COMPLEX4 => Kind::Complex4,
        RM_FORTRANIO_KIND_COMPLEX8 => Kind::Complex8,
        RM_FORTRANIO_KIND_LOGICAL => Kind::Logical,
        RM_FORTRANIO_KIND_TEXT => Kind::Text(v.text_len),
        _ => return Err(e(RM_FORTRANIO_INVALID_INPUT, "values", "unknown kind code")),
    })
}

fn values_in<'a>(p: *const rm_fortranio_value, n: usize) -> R<Vec<(rm_fortranio_value, &'a str)>> {
    let vs: &[rm_fortranio_value] = slice!(p, n, "values");
    let mut out = Vec::with_capacity(n);
    for v in vs {
        let t = if v.kind == RM_FORTRANIO_KIND_TEXT {
            let b: &[u8] = slice!(v.text.cast_const().cast::<u8>(), v.text_len, "values");
            core::str::from_utf8(b)
                .map_err(|_| e(RM_FORTRANIO_INVALID_INPUT, "values", "text is not UTF-8"))?
        } else {
            ""
        };
        kind_of(v)?;
        out.push((*v, t));
    }
    Ok(out)
}

fn refs<'a>(vs: &[(rm_fortranio_value, &'a str)]) -> R<Vec<ValueRef<'a>>> {
    vs.iter()
        .map(|(v, t)| {
            Ok(match v.kind {
                RM_FORTRANIO_KIND_INT4 => ValueRef::Int4(
                    i32::try_from(v.i)
                        .map_err(|_| e(RM_FORTRANIO_OVERFLOW, "values", "int4 out of range"))?,
                ),
                RM_FORTRANIO_KIND_INT8 => ValueRef::Int(v.i),
                RM_FORTRANIO_KIND_REAL4 => ValueRef::Real4(v.re as f32),
                RM_FORTRANIO_KIND_REAL8 => ValueRef::Real8(v.re),
                RM_FORTRANIO_KIND_COMPLEX4 => ValueRef::Complex4(v.re as f32, v.im as f32),
                RM_FORTRANIO_KIND_COMPLEX8 => ValueRef::Complex8(v.re, v.im),
                RM_FORTRANIO_KIND_LOGICAL => ValueRef::Logical(v.i != 0),
                _ => ValueRef::Text(t),
            })
        })
        .collect()
}

/// Checks the shape of the output values and returns their kinds.
fn kinds_out(p: *mut rm_fortranio_value, n: usize) -> R<(Vec<rm_fortranio_value>, Vec<Kind>)> {
    let vs: &[rm_fortranio_value] = slice!(p.cast_const(), n, "values");
    let mut kinds = Vec::with_capacity(n);
    for v in vs {
        kinds.push(kind_of(v)?);
        if v.kind == RM_FORTRANIO_KIND_TEXT && v.text_len > 0 && v.text.is_null() {
            return Err(e(RM_FORTRANIO_NULL_POINTER, "values", "null text buffer"));
        }
    }
    Ok((vs.to_vec(), kinds))
}

/// Stores read values after all of them are known to be good.
fn values_store(p: *mut rm_fortranio_value, old: &[rm_fortranio_value], got: &[Value]) -> R {
    if got.len() != old.len() {
        return Err(e(RM_FORTRANIO_INTERNAL, "values", "count of values differs"));
    }
    for (k, (o, g)) in old.iter().zip(got).enumerate() {
        let mut v = *o;
        match g {
            Value::Int(x) => v.i = *x,
            Value::Int4(x) => v.i = i64::from(*x),
            Value::Real4(x) => v.re = f64::from(*x),
            Value::Real8(x) => v.re = *x,
            Value::Complex4(a, b) => {
                v.re = f64::from(*a);
                v.im = f64::from(*b);
            }
            Value::Complex8(a, b) => {
                v.re = *a;
                v.im = *b;
            }
            Value::Logical(x) => v.i = i64::from(*x),
            Value::Text(t) => {
                if v.text_len > 0 {
                    let mut b = t.as_bytes().to_vec();
                    b.resize(v.text_len, b' ');
                    // SAFETY: the text pointer was checked to be non-null; the caller promises `text_len` bytes.
                    let dst = unsafe { core::slice::from_raw_parts_mut(v.text.cast::<u8>(), v.text_len) };
                    dst.copy_from_slice(&b);
                }
            }
        }
        // SAFETY: `p` was checked to hold `old.len()` elements and `k` is below that.
        unsafe { *p.add(k) = v };
    }
    Ok(())
}

// ---- FORMAT ----

/// Parses a FORMAT text. The handle is freed with `rm_fortranio_format_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_format_parse(
    text: *const c_char,
    len: usize,
    out: *mut *mut rm_fortranio_format,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let t = text!(text, len, "text");
            let f = parse_format(t).map_err(|x| from_err("text", &x))?;
            put!(out, Box::into_raw(Box::new(rm_fortranio_format(f))));
            Ok(())
        })
    }
}

/// Frees a parsed FORMAT. A null handle is allowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_format_free(handle: *mut rm_fortranio_format) {
    if !handle.is_null() {
        // SAFETY: the handle came from `rm_fortranio_format_parse` and is freed once.
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// Reads values with a FORMAT. `records` holds the input records, each ended by a newline. The kind of each
/// value (and the width of a text) is set on input; the values are set on success.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_format_read(
    handle: *const rm_fortranio_format,
    records: *const c_char,
    len: usize,
    values: *mut rm_fortranio_value,
    n: usize,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(handle, "handle");
            let t = text!(records, len, "records");
            let (old, kinds) = kinds_out(values, n)?;
            let recs: Vec<&str> = if t.is_empty() {
                Vec::new()
            } else {
                t.strip_suffix('\n').unwrap_or(t).split('\n').collect()
            };
            let mut got = Vec::new();
            // SAFETY: the handle is non-null and came from `rm_fortranio_format_parse`.
            let f = unsafe { &(*handle).0 };
            read_formatted(f, &recs, &kinds, &mut got).map_err(|x| from_err("records", &x))?;
            values_store(values, &old, &got)
        })
    }
}

/// Writes values with a FORMAT. The records are joined, each ended by a newline, and zero ended.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_format_write(
    handle: *const rm_fortranio_format,
    values: *const rm_fortranio_value,
    n: usize,
    out: *mut c_char,
    cap: usize,
    needed: *mut usize,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(handle, "handle");
            let vin = values_in(values, n)?;
            let r = refs(&vin)?;
            // SAFETY: the handle is non-null and came from `rm_fortranio_format_parse`.
            let f = unsafe { &(*handle).0 };
            let recs = write_formatted(f, &r).map_err(|x| from_err("values", &x))?;
            let mut s = String::new();
            for r in recs {
                s.push_str(&r);
                s.push('\n');
            }
            put_bytes(out.cast(), cap, needed, s.as_bytes(), true)
        })
    }
}

// ---- list-directed ----

/// Reads values from list-directed text. `defaulted` (may be null) gets 1 for a value left unset by a null item.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_list_read(
    text: *const c_char,
    len: usize,
    decimal_comma: i32,
    values: *mut rm_fortranio_value,
    n: usize,
    defaulted: *mut u8,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            let t = text!(text, len, "text");
            let (old, kinds) = kinds_out(values, n)?;
            // The Rust reader fills the slice in place; it starts from the zero of each kind.
            let mut got: Vec<Value> = kinds
                .iter()
                .map(|k| match k {
                    Kind::Int4 => Value::Int4(0),
                    Kind::Int8 => Value::Int(0),
                    Kind::Real4 => Value::Real4(0.0),
                    Kind::Real8 => Value::Real8(0.0),
                    Kind::Complex4 => Value::Complex4(0.0, 0.0),
                    Kind::Complex8 => Value::Complex8(0.0, 0.0),
                    Kind::Logical => Value::Logical(false),
                    Kind::Text(w) => Value::Text(" ".repeat(*w)),
                })
                .collect();
            let opts = list::ListOptions {
                decimal_comma: decimal_comma != 0,
            };
            let set = list::read_list_with(t, &kinds, &mut got, &opts)
                .map_err(|x| from_err("text", &x))?;
            values_store(values, &old, &got)?;
            if !defaulted.is_null() {
                for (k, s) in set.iter().take(n).enumerate() {
                    // SAFETY: the caller promises `n` writable bytes at `defaulted`.
                    unsafe { *defaulted.add(k) = u8::from(!*s) };
                }
            }
            Ok(())
        })
    }
}

/// Writes values in list-directed form. Records end with a newline; the text is zero ended.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_list_write(
    values: *const rm_fortranio_value,
    n: usize,
    line_length: usize,
    out: *mut c_char,
    cap: usize,
    needed: *mut usize,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            let vin = values_in(values, n)?;
            let r = refs(&vin)?;
            let mut s = String::new();
            for l in list::write_list(&r, line_length) {
                s.push_str(&l);
                s.push('\n');
            }
            put_bytes(out.cast(), cap, needed, s.as_bytes(), true)
        })
    }
}

// ---- unformatted records ----

fn layout(marker: i32, endian: i32) -> R<Layout> {
    let marker = match marker {
        4 => MarkerSize::Four,
        8 => MarkerSize::Eight,
        _ => return Err(e(RM_FORTRANIO_INVALID_INPUT, "marker", "marker size must be 4 or 8")),
    };
    let endian = match endian {
        0 => Endian::Little,
        1 => Endian::Big,
        _ => return Err(e(RM_FORTRANIO_INVALID_INPUT, "endian", "endian must be 0 or 1")),
    };
    Ok(Layout { marker, endian })
}

/// Opens a reader on a copy of `data`. `marker` is 4 or 8; `endian` is 0 (little) or 1 (big).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_records_new(
    data: *const u8,
    len: usize,
    marker: i32,
    endian: i32,
    out: *mut *mut rm_fortranio_records,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let d: &[u8] = slice!(data, len, "data");
            let layout = layout(marker, endian)?;
            let r = rm_fortranio_records {
                data: d.to_vec(),
                layout,
                pos: 0,
            };
            put!(out, Box::into_raw(Box::new(r)));
            Ok(())
        })
    }
}

/// Frees a reader. A null handle is allowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_records_free(handle: *mut rm_fortranio_records) {
    if !handle.is_null() {
        // SAFETY: the handle came from `rm_fortranio_records_new` and is freed once.
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// Reads the next record into a caller buffer (no zero byte). `has_record` is 0 at the end of the data.
/// When the buffer is too small, `needed` is set and the reader does not move.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_records_next(
    handle: *mut rm_fortranio_records,
    out: *mut u8,
    cap: usize,
    needed: *mut usize,
    has_record: *mut i32,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(handle, "handle");
            nn!(has_record, "has_record");
            // SAFETY: the handle is non-null and came from `rm_fortranio_records_new`.
            let h = unsafe { &mut *handle };
            let mut it = Records::new(&h.data[h.pos..], h.layout);
            match it.next() {
                None => {
                    nn!(needed, "needed");
                    put!(needed, 0);
                    put!(has_record, 0);
                }
                Some(Err(x)) => {
                    return Err(E {
                        kind: RM_FORTRANIO_INVALID_INPUT,
                        arg: "data",
                        reason: x.reason,
                        position: (h.pos as u64) + x.position,
                    });
                }
                Some(Ok(rec)) => {
                    put_bytes(out, cap, needed, &rec, false)?;
                    h.pos += it.position();
                    put!(has_record, 1);
                }
            }
            Ok(())
        })
    }
}

/// Opens a writer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_writer_new(
    marker: i32,
    endian: i32,
    out: *mut *mut rm_fortranio_writer,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(out, "out");
            let l = layout(marker, endian)?;
            put!(out, Box::into_raw(Box::new(rm_fortranio_writer(RecordWriter::new(l)))));
            Ok(())
        })
    }
}

/// Frees a writer. A null handle is allowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_writer_free(handle: *mut rm_fortranio_writer) {
    if !handle.is_null() {
        // SAFETY: the handle came from `rm_fortranio_writer_new` and is freed once.
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// Appends one record.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_writer_write(
    handle: *mut rm_fortranio_writer,
    data: *const u8,
    len: usize,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(handle, "handle");
            let d: &[u8] = slice!(data, len, "data");
            // SAFETY: the handle is non-null and came from `rm_fortranio_writer_new`.
            unsafe { (*handle).0.write_record(d) };
            Ok(())
        })
    }
}

/// Copies the bytes written so far to a caller buffer (no zero byte).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_writer_bytes(
    handle: *const rm_fortranio_writer,
    out: *mut u8,
    cap: usize,
    needed: *mut usize,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(handle, "handle");
            // SAFETY: the handle is non-null and came from `rm_fortranio_writer_new`.
            let b = unsafe { (*handle).0.as_bytes() };
            put_bytes(out, cap, needed, b, false)
        })
    }
}

// ---- compare ----

fn options(o: *const rm_fortranio_compare_options) -> Options {
    let mut r = Options::default();
    if !o.is_null() {
        // SAFETY: the caller promises that a non-null pointer points to a readable struct.
        let o = unsafe { *o };
        r.abs_tol = o.abs_tol;
        r.rel_tol = o.rel_tol;
        r.printed_digits = o.printed_digits != 0;
        r.nan_equal = o.nan_equal != 0;
        r.exact_blanks = o.exact_blanks != 0;
    }
    r
}

fn report(rep: &compare::Report, out: *mut c_char, cap: usize, needed: *mut usize, equal: *mut i32) -> R {
    nn!(equal, "equal");
    put_bytes(out.cast(), cap, needed, rep.to_text().as_bytes(), true)?;
    put!(equal, i32::from(rep.equal));
    Ok(())
}

/// Compares two texts by their numbers. The report text is zero ended; `equal` is 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_compare_text(
    a: *const c_char,
    a_len: usize,
    b: *const c_char,
    b_len: usize,
    opts: *const rm_fortranio_compare_options,
    out: *mut c_char,
    cap: usize,
    needed: *mut usize,
    equal: *mut i32,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            let ta = text!(a, a_len, "a");
            let tb = text!(b, b_len, "b");
            let rep = compare::compare_text(ta, tb, &options(opts));
            report(&rep, out, cap, needed, equal)
        })
    }
}

/// Compares two arrays of doubles of the given shape (column-major).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_compare_arrays(
    a: *const f64,
    b: *const f64,
    n: usize,
    shape: *const usize,
    ndim: usize,
    opts: *const rm_fortranio_compare_options,
    out: *mut c_char,
    cap: usize,
    needed: *mut usize,
    equal: *mut i32,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            let va: &[f64] = slice!(a, n, "a");
            let vb: &[f64] = slice!(b, n, "b");
            let sh: &[usize] = slice!(shape, ndim, "shape");
            let rep = compare::compare_arrays(va, vb, sh, &options(opts))
                .map_err(|x| from_err("shape", &x))?;
            report(&rep, out, cap, needed, equal)
        })
    }
}

/// Compares two arrays of floats of the given shape.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_compare_arrays_f32(
    a: *const f32,
    b: *const f32,
    n: usize,
    shape: *const usize,
    ndim: usize,
    opts: *const rm_fortranio_compare_options,
    out: *mut c_char,
    cap: usize,
    needed: *mut usize,
    equal: *mut i32,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            let va: &[f32] = slice!(a, n, "a");
            let vb: &[f32] = slice!(b, n, "b");
            let sh: &[usize] = slice!(shape, ndim, "shape");
            let rep = compare::compare_arrays_f32(va, vb, sh, &options(opts))
                .map_err(|x| from_err("shape", &x))?;
            report(&rep, out, cap, needed, equal)
        })
    }
}

// ---- replay ----

/// Replays recorded calls against their own recorded outputs and writes the replay report (zero ended).
/// `equal` is 1 when all outputs agree within the tolerances. A port in C is not supported by this export.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fortranio_replay_report(
    cases: *const u8,
    len: usize,
    abs_tol: f64,
    rel_tol: f64,
    out: *mut c_char,
    cap: usize,
    needed: *mut usize,
    equal: *mut i32,
    detail: *mut rm_fortranio_detail,
) -> i32 {
    unsafe {
        run(detail, || {
            nn!(equal, "equal");
            let d: &[u8] = slice!(cases, len, "cases");
            let mut src = d;
            let mut reader = CaseReader::new(&mut src).map_err(|x| E {
                kind: RM_FORTRANIO_INVALID_INPUT,
                arg: "cases",
                reason: x.reason,
                position: x.position,
            })?;
            let tol = Tolerances {
                default: Tolerance {
                    abs: Some(abs_tol),
                    rel: Some(rel_tol),
                },
                args: Vec::new(),
            };
            let rep = replay(&mut reader, &tol, |call| {
                call.args
                    .iter()
                    .filter(|a| a.dir != Dir::In)
                    .filter_map(|a| a.after_data().ok().map(|x: Data| (a.name.clone(), x)))
                    .collect()
            })
            .map_err(|x| E {
                kind: RM_FORTRANIO_INVALID_INPUT,
                arg: "cases",
                reason: x.reason,
                position: x.position,
            })?;
            nn!(needed, "needed");
            put_bytes(out.cast(), cap, needed, rep.to_text().as_bytes(), true)?;
            put!(equal, i32::from(rep.equal()));
            Ok(())
        })
    }
}
