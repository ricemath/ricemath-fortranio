//! Numbers in Fortran text: reading with the rules of `F`, `E`, `D`, `G`, `I`, `B`, `O`, `Z` and `L` input, free
//! form reading, and exact decimal digits for output.
//!
//! The rules are in `spec/number.md`. All reading functions return a value or an [`Error`] with a position. None of
//! them panics. The digits of the output functions come from exact integer arithmetic, with ties to the even digit.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(
    clippy::many_single_char_names,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::too_many_lines,
    clippy::format_push_string,
    reason = "numeric code with the names of the formulas; checked range before the cast; checked sign before the cast; long match over the format codes; text is built by push; no extra allocation matters"
)]

use crate::value::{Error, ErrorKind};
// The generated forms in generated/number.rs call these helpers through `number::`.
use crate::exact_number::real;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// How blanks inside a numeric input field are read (`BN` and `BZ`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Blanks {
    /// `BN`: a blank is not there. This is the default.
    #[default]
    Null,
    /// `BZ`: a blank after the first non-blank is a zero.
    Zero,
}

const BIG: i64 = 1_000_000_000_000;

enum Kind {
    Finite { digits: Vec<u8>, exp10: i64 },
    Inf,
    Nan,
}

struct Scanned {
    neg: bool,
    kind: Kind,
}

fn err(kind: ErrorKind, map: &[usize], end: usize, i: usize, reason: &str) -> Error {
    Error::new(kind, map.get(i).copied().unwrap_or(end), reason)
}

/// Scans cleaned bytes. `d` is the digit count of the `F w.d` rule (used when the text has no point).
fn scan(
    b: &[u8],
    map: &[usize],
    end: usize,
    d: Option<usize>,
    scale: i64,
) -> Result<Scanned, Error> {
    let bad = |i: usize, r: &str| err(ErrorKind::BadNumber, map, end, i, r);
    let mut i = 0;
    let mut neg = false;
    if let Some(&c) = b.first() {
        if c == b'+' || c == b'-' {
            neg = c == b'-';
            i = 1;
        }
    }
    if b.get(i).is_some_and(u8::is_ascii_alphabetic)
        && !matches!(b[i], b'e' | b'E' | b'd' | b'D' | b'q' | b'Q')
    {
        let mut j = i;
        while j < b.len() && b[j].is_ascii_alphabetic() {
            j += 1;
        }
        let word: Vec<u8> = b[i..j].iter().map(u8::to_ascii_lowercase).collect();
        if word == b"inf" || word == b"infinity" {
            return if j == b.len() {
                Ok(Scanned {
                    neg,
                    kind: Kind::Inf,
                })
            } else {
                Err(bad(j, "text after infinity"))
            };
        }
        if word == b"nan" {
            if j == b.len() {
                return Ok(Scanned {
                    neg,
                    kind: Kind::Nan,
                });
            }
            if b[j] == b'(' && b[b.len() - 1] == b')' && !b[j + 1..b.len() - 1].contains(&b')') {
                return Ok(Scanned {
                    neg,
                    kind: Kind::Nan,
                });
            }
            return Err(bad(j, "bad text after nan"));
        }
        return Err(bad(i, "unknown word, expected inf, infinity or nan"));
    }
    let mut digits: Vec<u8> = Vec::new();
    while i < b.len() && b[i].is_ascii_digit() {
        digits.push(b[i]);
        i += 1;
    }
    let mut frac_len = 0usize;
    let mut has_point = false;
    if i < b.len() && b[i] == b'.' {
        has_point = true;
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            digits.push(b[i]);
            frac_len += 1;
            i += 1;
        }
    }
    if digits.is_empty() {
        if d.is_some() && i == b.len() {
            // gfortran reads a field of only "." or a sign as 0
            return Ok(Scanned {
                neg,
                kind: Kind::Finite {
                    digits: alloc::vec![b'0'],
                    exp10: 0,
                },
            });
        }
        return Err(bad(i, "no digits"));
    }
    let mut has_exp = false;
    let mut ev: i64 = 0;
    if i < b.len() {
        let c = b[i];
        let mut eneg = false;
        let mut signed = false;
        if matches!(c, b'e' | b'E' | b'd' | b'D' | b'q' | b'Q') {
            i += 1;
        } else if c != b'+' && c != b'-' {
            return Err(bad(i, "unexpected character in number"));
        }
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            eneg = b[i] == b'-';
            signed = true;
            i += 1;
        }
        let _ = signed;
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            ev = (ev * 10 + i64::from(b[i] - b'0')).min(BIG);
            i += 1;
        }
        if i == start {
            return Err(bad(i, "missing digits of the exponent"));
        }
        if i != b.len() {
            return Err(bad(i, "unexpected character after the exponent"));
        }
        has_exp = true;
        if eneg {
            ev = -ev;
        }
    }
    let frac_eff = if has_point { frac_len } else { d.unwrap_or(0) };
    let frac_eff = i64::try_from(frac_eff).unwrap_or(BIG).min(BIG);
    let mut exp10 = ev - frac_eff;
    if !has_exp {
        exp10 -= scale;
    }
    let first = digits
        .iter()
        .position(|&c| c != b'0')
        .unwrap_or(digits.len() - 1);
    let digits = digits.split_off(first);
    Ok(Scanned {
        neg,
        kind: Kind::Finite { digits, exp10 },
    })
}

fn decimal_text(neg: bool, digits: &[u8], exp10: i64) -> String {
    let d = core::str::from_utf8(digits).unwrap_or("0");
    format!("{}{d}e{exp10}", if neg { "-" } else { "" })
}

fn to_f64(s: &Scanned) -> f64 {
    match &s.kind {
        Kind::Inf => {
            if s.neg {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            }
        }
        Kind::Nan => f64::NAN,
        Kind::Finite { digits, exp10 } => decimal_text(s.neg, digits, *exp10)
            .parse::<f64>()
            .unwrap_or(f64::NAN),
    }
}

fn to_f32(s: &Scanned) -> f32 {
    match &s.kind {
        Kind::Inf => {
            if s.neg {
                f32::NEG_INFINITY
            } else {
                f32::INFINITY
            }
        }
        Kind::Nan => f32::NAN,
        Kind::Finite { digits, exp10 } => decimal_text(s.neg, digits, *exp10)
            .parse::<f32>()
            .unwrap_or(f32::NAN),
    }
}

/// Trims blanks and tabs at both ends; returns the bytes and their offsets.
fn free_bytes(text: &str) -> (Vec<u8>, Vec<usize>) {
    let bytes = text.as_bytes();
    let blank = |c: u8| c == b' ' || c == b'\t';
    let start = bytes.iter().position(|&c| !blank(c)).unwrap_or(bytes.len());
    let stop = bytes
        .iter()
        .rposition(|&c| !blank(c))
        .map_or(start, |p| p + 1);
    (bytes[start..stop].to_vec(), (start..stop).collect())
}

fn scan_free(text: &str) -> Result<Scanned, Error> {
    let (b, map) = free_bytes(text);
    if b.is_empty() {
        return Err(Error::new(
            ErrorKind::BadNumber,
            text.len(),
            "empty text, a number is missing",
        ));
    }
    scan(&b, &map, text.len(), None, 0)
}

/// Reads a real number in the free form of Fortran text, rounded once to the nearest `f64`.
///
/// Accepted: `1.5`, `.5`, `5.`, `1E3`, `1D3`, `1.5Q2`, `1.5+3`, `1.5-3` (an exponent without letter), `inf`,
/// `infinity`, `nan`, `nan(...)`, each with an optional sign, in any case. Blanks at both ends are ignored.
///
/// # Errors
/// An [`Error`] of kind `BadNumber` with the byte position of the first wrong character.
///
/// # Limits
/// A value too large for `f64` gives infinity; a very small one gives 0. The text can be of any length.
///
/// # Examples
/// ```
/// use ricemath_fortranio::number::parse_real_free;
/// assert_eq!(parse_real_free("1.5-3").unwrap(), 1.5e-3);
/// assert_eq!(parse_real_free(" 1D3").unwrap(), 1000.0);
/// assert!(parse_real_free("1.5x").is_err());
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: algorithm.
/// Method: docs/methods/number.md#parse_real_free
/// ricemath-fortranio repository (2026), Output of tests/oracle/numread.f90 compiled with gfortran 15.2 (tests/data/numread.out): number text read and digits written; tests/data/numread.out, lines of kind FREE; read directly; role: algorithm.
/// ```
/// <!-- bibliography:end -->
pub fn parse_real_free(text: &str) -> Result<f64, Error> {
    scan_free(text).map(|s| to_f64(&s))
}

/// Like [`parse_real_free`], but rounded once to the nearest `f32`.
///
/// # Errors
/// As [`parse_real_free`].
///
/// # Examples
/// ```
/// assert_eq!(ricemath_fortranio::number::parse_real_free_f32("0.1").unwrap(), 0.1f32);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: same-as.
/// Same method as `parse_real_free`.
/// ```
/// <!-- bibliography:end -->
pub fn parse_real_free_f32(text: &str) -> Result<f32, Error> {
    scan_free(text).map(|s| to_f32(&s))
}

/// Cuts the field of width `w` and applies the rule for blanks. Blanks before the first character are dropped.
fn clean_field(text: &str, w: usize, blanks: Blanks) -> (Vec<u8>, Vec<usize>) {
    let bytes = text.as_bytes();
    let field = &bytes[..bytes.len().min(w)];
    let mut b = Vec::new();
    let mut map = Vec::new();
    for (i, &c) in field.iter().enumerate() {
        if c == b' ' {
            if blanks == Blanks::Zero && !b.is_empty() {
                b.push(b'0');
                map.push(i);
            }
        } else {
            b.push(c);
            map.push(i);
        }
    }
    (b, map)
}

fn scan_field(
    text: &str,
    w: usize,
    d: usize,
    scale: i32,
    blanks: Blanks,
) -> Result<Option<Scanned>, Error> {
    let (b, map) = clean_field(text, w, blanks);
    if b.is_empty() {
        return Ok(None);
    }
    let end = text.len().min(w);
    scan(&b, &map, end, Some(d), i64::from(scale)).map(Some)
}

/// Reads a real number from a field of width `w`, with the rules of `F w.d`, `E w.d`, `D w.d` and `G w.d` input.
///
/// With no point in the field, the last `d` digits are the fraction: `"  1234"` with `w = 6`, `d = 2` gives 12.34.
/// With `Blanks::Zero` a blank after the first non-blank character is a 0; else blanks are not there. An all-blank
/// field is 0. The scale factor `scale` (`kP`) divides by 10^k only when the field has no exponent. `inf` and `nan`
/// forms are accepted. Only the first `w` bytes of `text` are read.
///
/// # Errors
/// An [`Error`] of kind `BadNumber`; its position is the byte in `text`.
///
/// # Limits
/// No limit on `w`. A too large value gives infinity.
///
/// # Examples
/// ```
/// use ricemath_fortranio::number::{parse_real_field, Blanks};
/// assert_eq!(parse_real_field("  1234", 6, 2, 0, Blanks::Null).unwrap(), 12.34);
/// assert_eq!(parse_real_field("1 5", 3, 0, 0, Blanks::Zero).unwrap(), 105.0);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: algorithm.
/// Method: docs/methods/number.md#parse_real_field
/// ricemath-fortranio repository (2026), Output of tests/oracle/numread.f90 compiled with gfortran 15.2 (tests/data/numread.out): number text read and digits written; tests/data/numread.out, lines of kind FIELD; read directly; role: algorithm.
/// ```
/// <!-- bibliography:end -->
pub fn parse_real_field(
    text: &str,
    w: usize,
    d: usize,
    scale: i32,
    blanks: Blanks,
) -> Result<f64, Error> {
    Ok(scan_field(text, w, d, scale, blanks)?.map_or(0.0, |s| to_f64(&s)))
}

/// Like [`parse_real_field`], but rounded once to the nearest `f32`.
///
/// # Errors
/// As [`parse_real_field`].
///
/// # Examples
/// ```
/// use ricemath_fortranio::number::{parse_real_field_f32, Blanks};
/// assert_eq!(parse_real_field_f32("0.1", 3, 0, 0, Blanks::Null).unwrap(), 0.1f32);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: same-as.
/// Same method as `parse_real_field`.
/// ```
/// <!-- bibliography:end -->
pub fn parse_real_field_f32(
    text: &str,
    w: usize,
    d: usize,
    scale: i32,
    blanks: Blanks,
) -> Result<f32, Error> {
    Ok(scan_field(text, w, d, scale, blanks)?.map_or(0.0, |s| to_f32(&s)))
}

fn parse_digits_field(
    text: &str,
    w: usize,
    radix: u32,
    signed: bool,
    blanks: Blanks,
) -> Result<(bool, u64), Error> {
    let (b, map) = clean_field(text, w, blanks);
    let end = text.len().min(w);
    let mut i = 0;
    let mut neg = false;
    if signed && !b.is_empty() && (b[0] == b'+' || b[0] == b'-') {
        neg = b[0] == b'-';
        i = 1;
    }
    if b.is_empty() {
        return Ok((false, 0));
    }
    if i == b.len() {
        return Err(err(ErrorKind::BadNumber, &map, end, i, "no digits"));
    }
    let mut v: u64 = 0;
    while i < b.len() {
        let Some(dig) = char::from(b[i]).to_digit(radix) else {
            return Err(err(
                ErrorKind::BadNumber,
                &map,
                end,
                i,
                "not a digit of this base",
            ));
        };
        v = v
            .checked_mul(u64::from(radix))
            .and_then(|x| x.checked_add(u64::from(dig)))
            .ok_or_else(|| {
                err(
                    ErrorKind::Overflow,
                    &map,
                    end,
                    i,
                    "value too large for 64 bits",
                )
            })?;
        i += 1;
    }
    Ok((neg, v))
}

/// Reads an integer from a field of width `w` (`I w` input): optional sign and digits. An all-blank field is 0.
///
/// # Errors
/// `BadNumber` for a wrong character, `Overflow` when the value does not fit in `i64`.
///
/// # Examples
/// ```
/// use ricemath_fortranio::number::{parse_int_field, Blanks};
/// assert_eq!(parse_int_field(" -12", 4, Blanks::Null).unwrap(), -12);
/// assert_eq!(parse_int_field("1 2", 3, Blanks::Zero).unwrap(), 102);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: algorithm.
/// Method: docs/methods/number.md#parse_int_field
/// ricemath-fortranio repository (2026), Output of tests/oracle/numread.f90 compiled with gfortran 15.2 (tests/data/numread.out): number text read and digits written; tests/data/numread.out, lines of kind INT; read directly; role: algorithm.
/// ```
/// <!-- bibliography:end -->
pub fn parse_int_field(text: &str, w: usize, blanks: Blanks) -> Result<i64, Error> {
    let (neg, v) = parse_digits_field(text, w, 10, true, blanks)?;
    let over = || Error::new(ErrorKind::Overflow, 0, "value too large for i64");
    if neg {
        if v > 1 << 63 {
            return Err(over());
        }
        Ok(0i64.wrapping_sub_unsigned(v))
    } else {
        i64::try_from(v).map_err(|_| over())
    }
}

/// Reads an unsigned integer in base 2, 8 or 16 (`B`, `O`, `Z` input) from a field of width `w`.
/// Letters of base 16 are read in either case.
///
/// # Errors
/// `BadNumber` for a character that is not a digit of the base (a sign is allowed; a minus gives the two's complement), `Overflow` above 64 bits.
/// A `radix` other than 2, 8 or 16 is a `BadNumber` error.
///
/// # Examples
/// ```
/// use ricemath_fortranio::number::{parse_radix_field, Blanks};
/// assert_eq!(parse_radix_field("ff", 2, 16, Blanks::Null).unwrap(), 255);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: algorithm.
/// Method: docs/methods/number.md#parse_radix_field
/// ricemath-fortranio repository (2026), Output of tests/oracle/numread.f90 compiled with gfortran 15.2 (tests/data/numread.out): number text read and digits written; tests/data/numread.out, lines of kind RADIX; read directly; role: algorithm.
/// ```
/// <!-- bibliography:end -->
pub fn parse_radix_field(text: &str, w: usize, radix: u32, blanks: Blanks) -> Result<u64, Error> {
    if !matches!(radix, 2 | 8 | 16) {
        return Err(Error::new(
            ErrorKind::BadNumber,
            0,
            "base must be 2, 8 or 16",
        ));
    }
    parse_digits_field(text, w, radix, true, blanks)
        .map(|(neg, v)| if neg { v.wrapping_neg() } else { v })
}

/// Reads a logical from a field of width `w` (`L w` input): blanks, an optional point, then `T` or `F` in any
/// case; any text after the letter is ignored (`.TRUE.`, `.false.`, `Tx`).
///
/// # Errors
/// `BadLogical` when the field is blank or has another letter.
///
/// # Examples
/// ```
/// use ricemath_fortranio::number::parse_logical_field;
/// assert_eq!(parse_logical_field(".false.", 7), Ok(false));
/// assert_eq!(parse_logical_field("T", 1), Ok(true));
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: algorithm.
/// Method: docs/methods/number.md#parse_logical_field
/// ricemath-fortranio repository (2026), Output of tests/oracle/numread.f90 compiled with gfortran 15.2 (tests/data/numread.out): number text read and digits written; tests/data/numread.out, lines of kind LOGICAL; read directly; role: algorithm.
/// ```
/// <!-- bibliography:end -->
pub fn parse_logical_field(text: &str, w: usize) -> Result<bool, Error> {
    let bytes = &text.as_bytes()[..text.len().min(w)];
    let mut i = bytes.iter().position(|&c| c != b' ').unwrap_or(bytes.len());
    if bytes.get(i) == Some(&b'.') {
        i += 1;
    }
    match bytes.get(i) {
        Some(b'T' | b't') => Ok(true),
        Some(b'F' | b'f') => Ok(false),
        Some(_) => Err(Error::new(ErrorKind::BadLogical, i, "expected T or F")),
        None => Err(Error::new(
            ErrorKind::BadLogical,
            i,
            "the field has no T or F",
        )),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Exact decimal digits.

/// A non-negative integer of any size, little endian 32-bit limbs, no zero limb at the top.
#[derive(Clone)]
struct Big(Vec<u32>);

impl Big {
    fn from_u64(v: u64) -> Big {
        let mut b = Big(alloc::vec![(v & 0xFFFF_FFFF) as u32, (v >> 32) as u32]);
        b.trim();
        b
    }
    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }
    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    fn bitlen(&self) -> usize {
        self.0
            .last()
            .map_or(0, |&t| self.0.len() * 32 - t.leading_zeros() as usize)
    }
    fn bit(&self, i: usize) -> bool {
        self.0.get(i / 32).is_some_and(|l| (l >> (i % 32)) & 1 == 1)
    }
    fn shl(&mut self, n: usize) {
        if self.is_zero() {
            return;
        }
        let (limbs, bits) = (n / 32, n % 32);
        if bits > 0 {
            let mut carry = 0u32;
            for l in &mut self.0 {
                let next = *l >> (32 - bits);
                *l = (*l << bits) | carry;
                carry = next;
            }
            if carry > 0 {
                self.0.push(carry);
            }
        }
        if limbs > 0 {
            let mut v = alloc::vec![0u32; limbs];
            v.extend_from_slice(&self.0);
            self.0 = v;
        }
    }
    fn shr1(&mut self) {
        let mut carry = 0u32;
        for l in self.0.iter_mut().rev() {
            let next = *l & 1;
            *l = (*l >> 1) | (carry << 31);
            carry = next;
        }
        self.trim();
    }
    fn mul_small(&mut self, m: u32) {
        let mut carry = 0u64;
        for l in &mut self.0 {
            let p = u64::from(*l) * u64::from(m) + carry;
            *l = (p & 0xFFFF_FFFF) as u32;
            carry = p >> 32;
        }
        if carry > 0 {
            self.0.push(carry as u32);
        }
    }
    fn mul_pow10(&mut self, mut n: usize) {
        while n >= 9 {
            self.mul_small(1_000_000_000);
            n -= 9;
        }
        if n > 0 {
            self.mul_small(10u32.pow(n as u32));
        }
    }
    fn add_one(&mut self) {
        for l in &mut self.0 {
            let (v, c) = l.overflowing_add(1);
            *l = v;
            if !c {
                return;
            }
        }
        self.0.push(1);
    }
    fn cmp(&self, o: &Big) -> Ordering {
        self.0
            .len()
            .cmp(&o.0.len())
            .then_with(|| self.0.iter().rev().cmp(o.0.iter().rev()))
    }
    /// self -= o; requires self >= o.
    fn sub(&mut self, o: &Big) {
        let mut borrow = false;
        for (i, l) in self.0.iter_mut().enumerate() {
            let (a, b1) = l.overflowing_sub(o.0.get(i).copied().unwrap_or(0));
            let (a, b2) = a.overflowing_sub(u32::from(borrow));
            *l = a;
            borrow = b1 || b2;
        }
        self.trim();
    }
    fn divmod_small(&mut self, m: u32) -> u32 {
        let mut rem = 0u64;
        for l in self.0.iter_mut().rev() {
            let cur = (rem << 32) | u64::from(*l);
            *l = (cur / u64::from(m)) as u32;
            rem = cur % u64::from(m);
        }
        self.trim();
        rem as u32
    }
    fn to_decimal(&self) -> String {
        if self.is_zero() {
            return String::from("0");
        }
        let mut t = self.clone();
        let mut chunks: Vec<u32> = Vec::new();
        while !t.is_zero() {
            chunks.push(t.divmod_small(1_000_000_000));
        }
        let mut s = format!("{}", chunks[chunks.len() - 1]);
        for c in chunks.iter().rev().skip(1) {
            s.push_str(&format!("{c:09}"));
        }
        s
    }
}

/// Rounds n/d to an integer; a tie goes to the even integer.
fn round_ratio(n: &Big, d: &Big) -> Big {
    let mut q = Big(Vec::new());
    let mut r = n.clone();
    if n.bitlen() >= d.bitlen() {
        let shift = n.bitlen() - d.bitlen();
        let mut ds = d.clone();
        ds.shl(shift);
        let mut bits = alloc::vec![0u32; shift / 32 + 1];
        for i in (0..=shift).rev() {
            if r.cmp(&ds) != Ordering::Less {
                r.sub(&ds);
                bits[i / 32] |= 1 << (i % 32);
            }
            ds.shr1();
        }
        q = Big(bits);
        q.trim();
    }
    let mut twice = r;
    twice.shl(1);
    match twice.cmp(d) {
        Ordering::Greater => q.add_one(),
        Ordering::Equal if q.bit(0) => q.add_one(),
        _ => {}
    }
    q
}

/// The parts (m, e) with |x| = m * 2^e, for a finite x.
fn decompose(x: f64) -> (u64, i32) {
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7FF) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    if exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1u64 << 52), exp - 1075)
    }
}

/// Rounds |x| * 10^p to an integer, ties to even, for the parts (m, e).
fn scaled_round(m: u64, e: i32, p: i64) -> Big {
    let mut n = Big::from_u64(m);
    let mut d = Big::from_u64(1);
    if e > 0 {
        n.shl(e as usize);
    } else {
        d.shl(e.unsigned_abs() as usize);
    }
    if p > 0 {
        n.mul_pow10(p as usize);
    } else {
        d.mul_pow10(p.unsigned_abs() as usize);
    }
    round_ratio(&n, &d)
}

/// The exact decimal digits of |x| with `d` digits after the point, correctly rounded from the binary value, a tie
/// to the even digit (0.25 with `d = 1` gives `0.2`; 0.35 gives `0.3`, as the binary value is below 0.35).
/// The result has no sign; it has a point only when `d > 0`, and at least one digit before it.
///
/// # Limits
/// For NaN and infinity the result is empty. The work and the result grow with `d` and with the size of `x`.
///
/// # Examples
/// ```
/// use ricemath_fortranio::number::digits_fixed;
/// assert_eq!(digits_fixed(0.25, 1), "0.2");
/// assert_eq!(digits_fixed(-2.5, 0), "2");
/// assert_eq!(digits_fixed(1234.5678, 2), "1234.57");
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: derived.
/// Method: docs/methods/number.md#digits_fixed
/// Note: Derived here from the exact binary value; the oracle data only check the result.
/// ```
/// <!-- bibliography:end -->
#[must_use]
pub fn digits_fixed(x: f64, d: usize) -> String {
    if !x.is_finite() {
        return String::new();
    }
    let (m, e) = decompose(x);
    let p = i64::try_from(d).unwrap_or(i64::MAX);
    let mut s = scaled_round(m, e, p).to_decimal();
    while s.len() < d + 1 {
        s.insert(0, '0');
    }
    if d > 0 {
        s.insert(s.len() - d, '.');
    }
    s
}

/// The `n` significant decimal digits of |x| and the decimal exponent `k`, so that |x| is about
/// d.ddd... × 10^k. Correctly rounded from the exact binary value, a tie to the even digit. For zero the digits
/// are `n` zeros and `k` is 0.
///
/// # Limits
/// For NaN and infinity, or `n = 0`, the digits are empty and `k` is 0.
///
/// # Examples
/// ```
/// use ricemath_fortranio::number::digits_exp;
/// assert_eq!(digits_exp(12345.0, 3), ("123".into(), 4));
/// assert_eq!(digits_exp(9.99, 2), ("10".into(), 1));
/// assert_eq!(digits_exp(0.125, 2), ("12".into(), -1));
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: derived.
/// Method: docs/methods/number.md#digits_exp
/// Note: Derived here from the exact binary value; the oracle data only check the result.
/// ```
/// <!-- bibliography:end -->
#[must_use]
pub fn digits_exp(x: f64, n: usize) -> (String, i32) {
    if !x.is_finite() || n == 0 {
        return (String::new(), 0);
    }
    if x == 0.0 {
        return (String::from("0").repeat(n), 0);
    }
    let (m, e) = decompose(x);
    let e2 = i64::from(e) + (64 - i64::from(m.leading_zeros())) - 1;
    let mut k = (e2 * 78913) >> 18;
    let n_i = i64::try_from(n).unwrap_or(i64::MAX / 2);
    let mut last = (String::new(), 0);
    for _ in 0..8 {
        let s = scaled_round(m, e, n_i - 1 - k).to_decimal();
        let ord = s.len().cmp(&n);
        last = (s, i32::try_from(k).unwrap_or(0));
        match ord {
            Ordering::Equal => return last,
            Ordering::Greater => k += 1,
            Ordering::Less => k -= 1,
        }
    }
    last
}

#[rustfmt::skip]
#[path = "generated/number.rs"]
mod forms;
pub use forms::*;
// The generated tests of generated/number.rs call these two helpers through `number::`.
#[cfg(test)]
use crate::exact_number::{refused, rounded};
