//! List-directed input and output. Rules are in `spec/list.md`.
//!
//! List-directed output is the choice of each compiler. [`write_list`] copies gfortran 15; to compare its
//! output with that of another compiler, use the number-aware compare tool, not text equality.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(
    clippy::cast_sign_loss,
    clippy::too_many_lines,
    reason = "checked sign before the cast; long match over the format codes"
)]

use crate::number::{
    Blanks, digits_exp, parse_int_field, parse_logical_field, parse_real_free, parse_real_free_f32,
};
use crate::value::{Error, ErrorKind, Kind, Value, ValueRef};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// Options of [`read_list_with`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ListOptions {
    /// `DECIMAL='COMMA'`: a comma is the decimal point and `;` separates values.
    pub decimal_comma: bool,
}

fn blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n')
}

struct Rd<'a> {
    b: &'a [u8],
    i: usize,
    dc: bool,
}

impl Rd<'_> {
    fn skip_blanks(&mut self) {
        while self.i < self.b.len() && blank(self.b[self.i]) {
            self.i += 1;
        }
    }
    /// The separator between values: `,`, or `;` with DC.
    fn is_sep(&self, c: u8) -> bool {
        if self.dc { c == b';' } else { c == b',' }
    }
    /// A character that ends a token that is not text.
    fn ends_token(&self, c: u8) -> bool {
        blank(c) || c == b'/' || c == b',' && !self.dc || c == b';'
    }
    /// Consumes blanks and one separator after a value.
    fn finish_value(&mut self) -> Result<(), Error> {
        self.skip_blanks();
        if self.i < self.b.len() {
            let c = self.b[self.i];
            if self.is_sep(c) {
                self.i += 1;
            } else if c == b';' {
                return Err(Error::new(
                    ErrorKind::BadNumber,
                    self.i,
                    "a semicolon is a separator only with decimal comma",
                ));
            }
        }
        Ok(())
    }
    /// Reads a quoted string from `self.i` (at the quote); returns the end of the token.
    fn quoted_end(&self) -> Result<usize, Error> {
        let q = self.b[self.i];
        let mut j = self.i + 1;
        while j < self.b.len() {
            if self.b[j] == q {
                if self.b.get(j + 1) == Some(&q) {
                    j += 2;
                    continue;
                }
                return Ok(j + 1);
            }
            j += 1;
        }
        Err(Error::new(
            ErrorKind::EndOfInput,
            self.b.len(),
            "text in quotes is not closed",
        ))
    }
    /// The end of the token that starts at `self.i`, for the kind `kind`.
    fn token_end(&self, kind: Kind) -> Result<usize, Error> {
        let c = self.b[self.i];
        if c == b'\'' || c == b'"' {
            return self.quoted_end();
        }
        if c == b'(' && matches!(kind, Kind::Complex4 | Kind::Complex8) {
            return match self.b[self.i..].iter().position(|&x| x == b')') {
                Some(p) => Ok(self.i + p + 1),
                None => Err(Error::new(
                    ErrorKind::EndOfInput,
                    self.b.len(),
                    "a complex value is not closed",
                )),
            };
        }
        let text = matches!(kind, Kind::Text(_));
        let mut j = self.i;
        while j < self.b.len() {
            let x = self.b[j];
            let stop = if text {
                blank(x) || x == b'/' || self.is_sep(x)
            } else {
                self.ends_token(x)
            };
            if stop {
                break;
            }
            j += 1;
        }
        Ok(j)
    }
}

fn shift(mut e: Error, base: usize) -> Error {
    e.position += base;
    e
}

fn real_token(tok: &str, dc: bool, base: usize, wide: bool) -> Result<Value, Error> {
    let t = if dc {
        if let Some(p) = tok.find('.') {
            return Err(Error::new(
                ErrorKind::BadNumber,
                base + p,
                "a point is not a decimal mark with decimal comma",
            ));
        }
        tok.replace(',', ".")
    } else {
        String::from(tok)
    };
    if wide {
        parse_real_free(&t).map(Value::Real8)
    } else {
        parse_real_free_f32(&t).map(Value::Real4)
    }
    .map_err(|e| shift(e, base))
}

fn unquote(tok: &str, len: usize) -> Value {
    let b = tok.as_bytes();
    let mut s = String::new();
    if matches!(b.first(), Some(b'\'' | b'"')) {
        let q = b[0];
        let inner = &tok[1..tok.len() - 1];
        let pair = [q, q];
        let pair = core::str::from_utf8(&pair).unwrap_or("");
        let single = &tok[..1];
        s = inner.replace(pair, single).replace(['\n', '\r'], "");
    } else {
        s.push_str(tok);
    }
    let mut out: String = s.chars().take(len).collect();
    while out.chars().count() < len {
        out.push(' ');
    }
    Value::Text(out)
}

fn convert(kind: Kind, tok: &str, base: usize, dc: bool) -> Result<Value, Error> {
    match kind {
        Kind::Int4 | Kind::Int8 => {
            let v = parse_int_field(tok, tok.len(), Blanks::Null).map_err(|e| shift(e, base))?;
            if kind == Kind::Int8 {
                Ok(Value::Int(v))
            } else {
                i32::try_from(v).map(Value::Int4).map_err(|_| {
                    Error::new(ErrorKind::Overflow, base, "value too large for 4 bytes")
                })
            }
        }
        Kind::Real4 => real_token(tok, dc, base, false),
        Kind::Real8 => real_token(tok, dc, base, true),
        Kind::Logical => parse_logical_field(tok, tok.len())
            .map(Value::Logical)
            .map_err(|e| shift(e, base)),
        Kind::Text(n) => Ok(unquote(tok, n)),
        Kind::Complex4 | Kind::Complex8 => {
            let bad = |r: &str| Error::new(ErrorKind::BadNumber, base, r);
            let inner = tok
                .strip_prefix('(')
                .and_then(|t| t.strip_suffix(')'))
                .ok_or_else(|| bad("a complex value is (real, imaginary)"))?;
            let sep = if dc { ';' } else { ',' };
            let (re, im) = inner
                .split_once(sep)
                .ok_or_else(|| bad("a complex value needs two parts"))?;
            let wide = kind == Kind::Complex8;
            let a = real_token(re.trim_matches([' ', '\t', '\n', '\r']), dc, base + 1, wide)?;
            let b = real_token(im.trim_matches([' ', '\t', '\n', '\r']), dc, base + 1, wide)?;
            Ok(match (a, b) {
                (Value::Real8(x), Value::Real8(y)) => Value::Complex8(x, y),
                (Value::Real4(x), Value::Real4(y)) => Value::Complex4(x, y),
                _ => return Err(bad("a complex value needs two reals")),
            })
        }
    }
}

/// Reads list-directed values from `text` into `out`, with the rules of gfortran, and tells which values were set.
///
/// `kinds[i]` is the type wanted for `out[i]`; the value in `out[i]` stays when the input has a null value for it.
/// Values are separated by blanks, tabs, line ends or a comma; a `/` ends the read and leaves the rest as it is.
/// `r*c` repeats a value, `r*` gives `r` null values, an empty place between two commas is a null value. A complex
/// value is `(re,im)`; text is with single or double quotes (a doubled quote is one quote, a line end inside quotes
/// is dropped) or without quotes up to the next separator. Text is padded with blanks or cut to its length.
/// A logical is `T`, `F`, `.TRUE.`, `.FALSE.` in any case.
///
/// # Errors
/// `BadNumber`, `Overflow` or `BadLogical` for a wrong value, with the byte position in `text`; `EndOfInput` when the
/// text ends before all values are read; `Mismatch` when `kinds`, `out` have different lengths, or a repeat count is
/// 0 or too large; `Limit`. Values read before the error stay in `out` and are not reported as set.
///
/// # Limits
/// Repeat counts up to 1000000000. The result has one entry for each kind.
///
/// # Examples
/// ```
/// use ricemath_fortranio::list::read_list;
/// use ricemath_fortranio::value::{Kind, Value};
/// let mut out = [Value::Real8(-99.0), Value::Real8(-99.0), Value::Real8(-99.0)];
/// let set = read_list("2*4,/", &[Kind::Real8; 3], &mut out).unwrap();
/// assert_eq!(set, [true, true, false]);
/// assert_eq!(out[1], Value::Real8(4.0));
/// assert_eq!(out[2], Value::Real8(-99.0));
/// ```
pub fn read_list(text: &str, kinds: &[Kind], out: &mut [Value]) -> Result<Vec<bool>, Error> {
    read_list_with(text, kinds, out, &ListOptions::default())
}

/// Like [`read_list`], with options.
///
/// # Errors
/// As [`read_list`].
///
/// # Examples
/// ```
/// use ricemath_fortranio::list::{read_list_with, ListOptions};
/// use ricemath_fortranio::value::{Kind, Value};
/// let mut out = [Value::Real8(0.0), Value::Real8(0.0)];
/// let o = ListOptions { decimal_comma: true };
/// read_list_with("1,5; 2,5", &[Kind::Real8; 2], &mut out, &o).unwrap();
/// assert_eq!(out[1], Value::Real8(2.5));
/// ```
pub fn read_list_with(
    text: &str,
    kinds: &[Kind],
    out: &mut [Value],
    options: &ListOptions,
) -> Result<Vec<bool>, Error> {
    const MAX_REPEAT: u64 = 1_000_000_000;
    if kinds.len() != out.len() {
        return Err(Error::new(
            ErrorKind::Mismatch,
            0,
            "kinds and out have different lengths",
        ));
    }
    let mut set = vec![false; kinds.len()];
    let mut rd = Rd {
        b: text.as_bytes(),
        i: 0,
        dc: options.decimal_comma,
    };
    let mut slot = 0;
    while slot < kinds.len() {
        rd.skip_blanks();
        if rd.i >= rd.b.len() {
            return Err(Error::new(
                ErrorKind::EndOfInput,
                rd.i,
                "the input ends before all values are read",
            ));
        }
        let c = rd.b[rd.i];
        if c == b'/' {
            break;
        }
        let lone_comma = rd.dc && c == b',' && rd.b.get(rd.i + 1).is_none_or(|&x| blank(x));
        if rd.is_sep(c) || lone_comma {
            rd.i += 1;
            slot += 1;
            continue;
        }
        // an optional repeat count
        let mut repeat: u64 = 1;
        let mut star = false;
        let digits = rd.b[rd.i..]
            .iter()
            .take_while(|x| x.is_ascii_digit())
            .count();
        if digits > 0 && rd.b.get(rd.i + digits) == Some(&b'*') {
            let n: u64 = text[rd.i..rd.i + digits].parse().unwrap_or(u64::MAX);
            if n == 0 || n > MAX_REPEAT {
                return Err(Error::new(
                    ErrorKind::Mismatch,
                    rd.i,
                    "the repeat count must be from 1 to 1000000000",
                ));
            }
            repeat = n;
            star = true;
            rd.i += digits + 1;
        }
        let null =
            star && (rd.i >= rd.b.len() || rd.ends_token(rd.b[rd.i]) || rd.is_sep(rd.b[rd.i]));
        if null {
            slot = slot.saturating_add(usize::try_from(repeat).unwrap_or(usize::MAX));
            rd.finish_value()?;
            continue;
        }
        if rd.i >= rd.b.len() {
            return Err(Error::new(
                ErrorKind::EndOfInput,
                rd.i,
                "a value is missing after the repeat count",
            ));
        }
        let start = rd.i;
        // gfortran reads the value after a repeat count as if the decimal mark were a point
        let dc_saved = rd.dc;
        if star {
            rd.dc = false;
        }
        let end = rd.token_end(kinds[slot])?;
        if !rd.dc && matches!(kinds[slot], Kind::Int4 | Kind::Int8) && rd.b.get(end) == Some(&b';')
        {
            return Err(Error::new(
                ErrorKind::BadNumber,
                end,
                "a semicolon is a separator only with decimal comma",
            ));
        }
        rd.i = end;
        let mut n = repeat;
        while n > 0 && slot < kinds.len() {
            let tok = &text[start..end];
            out[slot] = convert(kinds[slot], tok, start, rd.dc && !star)?;
            set[slot] = true;
            slot += 1;
            n -= 1;
        }
        let fin = rd.finish_value();
        rd.dc = dc_saved;
        fin?;
    }
    Ok(set)
}

// ---------------------------------------------------------------------------------------------------------------
// Output.

/// Digits of a real for list output, with the layout of gfortran: `sig` significant digits, the F form for
/// `0.1 <= |x| < 10^sig`, else the E form with `exp_digits` digits in the exponent; `extra` is added to the digits
/// of the E form (1 inside a complex value). Returns the text and whether it is the F form.
fn real_text(
    x: f64,
    sig: usize,
    exp_digits: usize,
    extra: usize,
    inf_short: bool,
) -> (String, bool) {
    if x.is_nan() {
        return (String::from("NaN"), false);
    }
    let neg = x.is_sign_negative();
    let sign = if neg { "-" } else { "" };
    if x.is_infinite() {
        let name = if inf_short { "Inf" } else { "Infinity" };
        return (format!("{sign}{name}"), false);
    }
    let a = x.abs();
    let (ds, k) = digits_exp(a, sig);
    let sig_i = i32::try_from(sig).unwrap_or(i32::MAX);
    if a == 0.0 {
        let zeros = "0".repeat(sig - 1);
        return (format!("{sign}0.{zeros}"), true);
    }
    if (-1..sig_i).contains(&k) {
        let body = if k < 0 {
            format!("0.{ds}")
        } else {
            let cut = k as usize + 1;
            format!("{}.{}", &ds[..cut], &ds[cut..])
        };
        return (format!("{sign}{body}"), true);
    }
    let (ds, k) = digits_exp(a, sig + extra);
    let esign = if k < 0 { '-' } else { '+' };
    let mag = format!("{:0width$}", k.unsigned_abs(), width = exp_digits);
    (
        format!("{sign}{}.{}E{esign}{mag}", &ds[..1], &ds[1..]),
        false,
    )
}

fn pad_left(s: &str, w: usize) -> String {
    let n = s.chars().count();
    let mut out = " ".repeat(w.saturating_sub(n));
    out.push_str(s);
    out
}

/// The text of a real item, without the separator blank: `sig` is 17 (8 bytes) or 9 (4 bytes).
fn real_item(x: f64, wide: bool) -> String {
    let (sig, ed, field) = if wide { (17, 3, 25) } else { (9, 2, 16) };
    let (t, is_f) = real_text(x, sig, ed, 0, false);
    if is_f {
        // the F form has a sign place and then blanks as wide as the exponent field of the E form
        let trail = ed + 2;
        let mut s = pad_left(&t, field - trail);
        s.push_str(&" ".repeat(trail));
        s
    } else {
        pad_left(&t, field)
    }
}

fn complex_item(re: f64, im: f64, wide: bool) -> String {
    let (sig, ed, total) = if wide { (17, 3, 53) } else { (9, 2, 35) };
    let a = real_text(re, sig, ed, 1, true).0;
    let b = real_text(im, sig, ed, 1, true).0;
    pad_left(&format!("({a},{b})"), total)
}

/// Writes values as `PRINT *` of gfortran does and returns the records, without line ends.
///
/// Each record starts with one blank. A number or a logical has a blank before it; the width of a number is
/// fixed for its kind (an integer of 4 bytes: 11, of 8 bytes: 20; a real of 8 bytes: 25, of 4 bytes: 16; a complex
/// of 8 bytes: 53, of 4 bytes: 35), and a real in F form has blanks after it. A text is written as it is, with no
/// blank between two texts. With `line_length > 0`, an item that does not fit starts a new record (gfortran does
/// not do this: with a short `RECL` it stops with an error; use 0 for the output of gfortran). A text longer than
/// the line is not cut.
///
/// List-directed output is the choice of each compiler; this function copies gfortran 15 and writes no repeat
/// counts (gfortran writes none outside NAMELIST). A comparison with the output of another compiler needs the
/// number-aware compare tool.
///
/// # Errors
/// None: the function does not fail.
///
/// # Limits
/// One record for each line; the work is linear in the size of the values.
///
/// # Examples
/// ```
/// use ricemath_fortranio::list::write_list;
/// use ricemath_fortranio::value::ValueRef;
/// assert_eq!(write_list(&[ValueRef::Real8(1.5)], 0), ["   1.5000000000000000     "]);
/// assert_eq!(write_list(&[ValueRef::Int4(1), ValueRef::Logical(true)], 0), ["           1 T"]);
/// assert_eq!(write_list(&[ValueRef::Text("ab"), ValueRef::Text("cd")], 0), [" abcd"]);
/// ```
#[must_use]
pub fn write_list(values: &[ValueRef<'_>], line_length: usize) -> Vec<String> {
    let mut records = Vec::new();
    let mut cur = String::new();
    let mut len = 0usize;
    let mut prev_text = false;
    for v in values {
        let (body, is_text) = match *v {
            ValueRef::Int(x) => (pad_left(&format!("{x}"), 20), false),
            ValueRef::Int4(x) => (pad_left(&format!("{x}"), 11), false),
            ValueRef::Real4(x) => (real_item(f64::from(x), false), false),
            ValueRef::Real8(x) => (real_item(x, true), false),
            ValueRef::Complex4(a, b) => (complex_item(f64::from(a), f64::from(b), false), false),
            ValueRef::Complex8(a, b) => (complex_item(a, b, true), false),
            ValueRef::Logical(b) => (String::from(if b { "T" } else { "F" }), false),
            ValueRef::Text(t) => (String::from(t), true),
        };
        let sep = usize::from(!(is_text && prev_text));
        let n = body.chars().count();
        if line_length > 0 && len > 0 && len + sep + n > line_length {
            records.push(core::mem::take(&mut cur));
            len = 0;
        }
        if len == 0 {
            cur.push(' ');
            len = 1;
        } else if sep == 1 {
            cur.push(' ');
            len += 1;
        }
        cur.push_str(&body);
        len += n;
        prev_text = is_text;
    }
    if len > 0 {
        records.push(cur);
    }
    records
}
