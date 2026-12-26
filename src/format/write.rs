//! Writing records with a FORMAT, as gfortran does. Rules are in `spec/format.md`.
//!
//! The digits come from the exact decimal value of the binary number ([`crate::number::digits_fixed`]), rounded
//! here by the rounding mode of the format.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    clippy::unused_self,
    clippy::match_same_arms,
    reason = "numeric code with the names of the formulas; long match over the format codes; method keeps the shape of its siblings; arms keep the order of the format codes"
)]

use super::parse::{Format, Item, Node};
use crate::number::digits_fixed;
use crate::value::{Error, ErrorKind, ValueRef};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

/// The most characters (and items) that one call may produce or process. More is an error of kind `Limit`.
pub const MAX_WORK: usize = 20_000_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Even,
    Up,
    Down,
    Zero,
    Away,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sign {
    Auto,
    Plus,
}

#[derive(Clone, Copy)]
enum Sc<'a> {
    I4(i32),
    I8(i64),
    R4(f32),
    R8(f64),
    L(bool),
    T(&'a str),
}

fn err(kind: ErrorKind, reason: &str) -> Error {
    Error::new(kind, 0, reason)
}

/// Value = 0.ds * 10^pt, `ds` without leading and trailing zeros (empty for zero).
fn expand(x: f64) -> (Vec<u8>, i32) {
    let a = x.abs();
    if a == 0.0 || !a.is_finite() {
        return (Vec::new(), 0);
    }
    let bits = a.to_bits();
    let ex = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    let frac = bits & ((1u64 << 52) - 1);
    let (m, e) = if ex == 0 {
        (frac, -1074)
    } else {
        (frac | (1u64 << 52), ex - 1075)
    };
    let e = e + i32::try_from(m.trailing_zeros()).unwrap_or(0);
    let nf = usize::try_from(-e.min(0)).unwrap_or(0);
    let s = digits_fixed(a, nf);
    let int_len = s.find('.').unwrap_or(s.len());
    let mut all: Vec<u8> = s.bytes().filter(|b| *b != b'.').map(|b| b - b'0').collect();
    let lz = all.iter().take_while(|d| **d == 0).count();
    all.drain(..lz);
    while all.last() == Some(&0) {
        all.pop();
    }
    let pt = i32::try_from(int_len).unwrap_or(0) - i32::try_from(lz).unwrap_or(0);
    (all, pt)
}

/// The integer made of the first `keep` digits of `ds` (zero padded), rounded by the rest. The result has
/// `keep` digits, or `keep + 1` when the rounding carries out.
fn round_int(ds: &[u8], keep: i64, neg: bool, mode: Mode) -> Vec<u8> {
    let kp = usize::try_from(keep.max(0)).unwrap_or(0);
    let mut n: Vec<u8> = (0..kp).map(|i| ds.get(i).copied().unwrap_or(0)).collect();
    // 0 exact, 1 below half, 2 half, 3 above half
    let rem = if ds.is_empty() {
        0
    } else if keep < 0 {
        1
    } else if ds.len() <= kp {
        0
    } else if ds[kp] < 5 {
        1
    } else if ds[kp] == 5 {
        if ds.len() > kp + 1 { 3 } else { 2 }
    } else {
        3
    };
    let up = match (rem, mode) {
        (0, _) | (_, Mode::Zero) => false,
        (_, Mode::Up) => !neg,
        (_, Mode::Down) => neg,
        (1, _) => false,
        (3, _) => true,
        (_, Mode::Away) => true,
        _ => n.last().is_some_and(|d| d % 2 == 1),
    };
    if up {
        let mut i = n.len();
        loop {
            if i == 0 {
                n.insert(0, 1);
                break;
            }
            i -= 1;
            if n[i] == 9 {
                n[i] = 0;
            } else {
                n[i] += 1;
                break;
            }
        }
    }
    n
}

/// gfortran first rounds to nearest at 20 digits below the last written digit, then applies the directed
/// rounding to the digits that are left. Returns the digits and the point of the changed value.
fn limit_digits(ds: &[u8], pt: i32, keep: i64) -> (Vec<u8>, i32) {
    let ext = keep + 20;
    if ext >= i64::try_from(ds.len()).unwrap_or(i64::MAX) {
        return (ds.to_vec(), pt);
    }
    if ext < 0 {
        return (Vec::new(), pt);
    }
    let mut n = round_int(ds, ext, false, Mode::Even);
    let mut pt = pt;
    if n.len() > usize::try_from(ext).unwrap_or(0) {
        n = vec![1];
        pt += 1;
    }
    while n.last() == Some(&0) {
        n.pop();
    }
    (n, pt)
}

fn digits_str(d: &[u8]) -> String {
    d.iter().map(|x| char::from(b'0' + x)).collect()
}

fn stars(w: usize) -> String {
    "*".repeat(w)
}

fn right(s: &str, w: usize) -> String {
    let n = s.chars().count();
    if n >= w {
        String::from(s)
    } else {
        let mut r = " ".repeat(w - n);
        r.push_str(s);
        r
    }
}

fn nonfinite(x: f64, plus: bool, w: usize) -> String {
    if x.is_nan() {
        return if w == 0 {
            String::from("NaN")
        } else if w >= 3 {
            right("NaN", w)
        } else {
            stars(w)
        };
    }
    let sign = if x < 0.0 {
        "-"
    } else if plus {
        "+"
    } else {
        ""
    };
    let body = if w != 0 && sign.len() + 8 <= w {
        "Infinity"
    } else if w == 0 || sign.len() + 3 <= w {
        "Inf"
    } else {
        return stars(w);
    };
    let mut s = String::from(sign);
    s.push_str(body);
    right(&s, w)
}

struct State<'a> {
    vals: Vec<Sc<'a>>,
    vi: usize,
    rec: Vec<char>,
    pos: usize,
    records: Vec<String>,
    scale: i32,
    sign: Sign,
    mode: Mode,
    comma: bool,
    budget: usize,
    kind4: bool,
}

impl<'a> State<'a> {
    fn spend(&mut self, n: usize) -> Result<(), Error> {
        if n > self.budget {
            return Err(err(ErrorKind::Limit, "the work of one call is limited"));
        }
        self.budget -= n;
        Ok(())
    }

    fn put(&mut self, s: &str) -> Result<(), Error> {
        self.spend(s.len() + 1)?;
        for c in s.chars() {
            if self.pos < self.rec.len() {
                self.rec[self.pos] = c;
            } else {
                while self.rec.len() < self.pos {
                    self.rec.push(' ');
                }
                self.rec.push(c);
            }
            self.pos += 1;
        }
        Ok(())
    }

    fn end_record(&mut self) -> Result<(), Error> {
        self.spend(self.rec.len() + 1)?;
        let s: String = self.rec.iter().collect();
        self.records.push(s);
        self.rec.clear();
        self.pos = 0;
        Ok(())
    }

    fn plus(&self) -> bool {
        self.sign == Sign::Plus
    }

    fn sign_str(&self, neg: bool) -> &'static str {
        if neg {
            "-"
        } else if self.plus() {
            "+"
        } else {
            ""
        }
    }

    fn fit(&self, s: String, w: usize) -> String {
        if w == 0 {
            s
        } else if s.chars().count() > w {
            stars(w)
        } else {
            right(&s, w)
        }
    }

    fn point(&self) -> char {
        if self.comma { ',' } else { '.' }
    }

    fn fmt_int(&self, v: i128, w: usize, m: Option<usize>) -> Result<String, Error> {
        if m.is_some_and(|m| w > 0 && m > w) {
            return Err(err(
                ErrorKind::BadFormat,
                "minimum digits larger than the width",
            ));
        }
        let mut digits = if v == 0 && m == Some(0) {
            String::new()
        } else {
            format_u(v.unsigned_abs(), 10)
        };
        pad_min(&mut digits, m);
        if digits.is_empty() {
            return Ok(" ".repeat(w.max(1)));
        }
        let mut s = String::from(self.sign_str(v < 0));
        s.push_str(&digits);
        Ok(self.fit(s, w))
    }

    fn fmt_radix(&self, v: u128, radix: u32, w: usize, m: Option<usize>) -> Result<String, Error> {
        if m.is_some_and(|m| w > 0 && m > w) {
            return Err(err(
                ErrorKind::BadFormat,
                "minimum digits larger than the width",
            ));
        }
        let mut digits = if v == 0 && m == Some(0) {
            String::new()
        } else {
            format_u(v, radix)
        };
        pad_min(&mut digits, m);
        Ok(self.fit(digits, w))
    }

    fn fmt_f(&self, x: f64, w: usize, d: usize, scale: i32, lead0: bool) -> String {
        if !x.is_finite() {
            return nonfinite(x, self.plus(), w);
        }
        let neg = x.is_sign_negative();
        let (ds, pt) = expand(x);
        let mut keep = i64::from(pt)
            + i64::from(scale) * i64::from(!ds.is_empty())
            + i64::try_from(d).unwrap_or(0);
        let ds = if matches!(self.mode, Mode::Up | Mode::Down) {
            let (ds2, pt2) = limit_digits(&ds, pt, keep);
            keep += i64::from(pt2 - pt);
            ds2
        } else {
            ds
        };
        let mut n = round_int(&ds, keep, neg, self.mode);
        while n.len() < d {
            n.insert(0, 0);
        }
        let split = n.len() - d;
        let zero_lead = n[..split].iter().take_while(|c| **c == 0).count();
        let int_s = digits_str(&n[zero_lead.min(split)..split]);
        let frac = digits_str(&n[split..]);
        let sign = self.sign_str(neg);
        let build = |zero: bool| {
            let mut s = String::from(sign);
            if int_s.is_empty() && zero {
                s.push('0');
            }
            s.push_str(&int_s);
            s.push(self.point());
            s.push_str(&frac);
            s
        };
        if int_s.is_empty() {
            if w == 0 {
                return build(d == 0 || lead0);
            }
            let a = build(true);
            if a.chars().count() <= w {
                return right(&a, w);
            }
            if d == 0 {
                return stars(w);
            }
            let b = build(false);
            return if b.chars().count() <= w {
                right(&b, w)
            } else {
                stars(w)
            };
        }
        self.fit(build(false), w)
    }

    #[expect(
        clippy::cognitive_complexity,
        reason = "one pass over the form letters of the E, D, EN and ES editing"
    )]
    fn fmt_exp(
        &self,
        x: f64,
        form: char,
        letter: char,
        w: usize,
        d: usize,
        e: Option<usize>,
    ) -> Result<String, Error> {
        let neg = x.is_sign_negative();
        let (ds, pt) = expand(x);
        let zero = ds.is_empty();
        let k = i64::from(self.scale);
        let di = i64::try_from(d).unwrap_or(0);
        let e10 = if zero { 0 } else { i64::from(pt) };
        let (nd, mut intd) = match form {
            'S' => (di + 1, 1),
            'N' => {
                let sci = if zero { 0 } else { e10 - 1 };
                let q = sci.div_euclid(3) * 3;
                (di + sci - q + 1, sci - q + 1)
            }
            _ if k > 0 => (di + 1, k),
            _ => (di + k, k),
        };
        if nd <= 0 || (form == 'E' && k > di + 1) {
            return Err(err(
                ErrorKind::BadFormat,
                "scale factor out of range for the digits",
            ));
        }
        let ndu = usize::try_from(nd).unwrap_or(0);
        let mut n = if zero {
            vec![0; ndu]
        } else {
            round_int(&ds, nd, neg, self.mode)
        };
        let mut e10 = e10;
        if n.len() > ndu {
            n.truncate(ndu);
            e10 += 1;
            if form == 'N' {
                let sci = e10 - 1;
                let q = sci.div_euclid(3) * 3;
                intd = sci - q + 1;
                n = vec![0; usize::try_from(di + intd).unwrap_or(0)];
                n[0] = 1;
            }
        }
        let exp = if zero {
            0
        } else {
            match form {
                'S' => e10 - 1,
                'N' => (e10 - 1).div_euclid(3) * 3,
                _ => e10 - k,
            }
        };
        let a = exp.unsigned_abs();
        let overflow = usize::from(neg || self.plus()) + 1 + d;
        let e = if w == 0 {
            e.or(Some(if self.kind4 { 2 } else { 3 }))
        } else {
            e
        };
        let es = match e {
            Some(ee) => {
                let ee = u32::try_from(ee).unwrap_or(u32::MAX);
                if ee < 20 && a >= 10u64.pow(ee) {
                    return Ok(stars(if w == 0 { overflow } else { w }));
                }
                let mut s = String::new();
                s.push(letter);
                s.push(if exp < 0 { '-' } else { '+' });
                let t = format_u(u128::from(a), 10);
                for _ in t.len()..ee as usize {
                    s.push('0');
                }
                s.push_str(&t);
                s
            }
            None if a <= 99 => {
                let mut s = String::new();
                s.push(letter);
                s.push(if exp < 0 { '-' } else { '+' });
                if a < 10 {
                    s.push('0');
                }
                s.push_str(&format_u(u128::from(a), 10));
                s
            }
            None if a <= 999 => {
                let mut s = String::new();
                s.push(if exp < 0 { '-' } else { '+' });
                s.push_str(&format_u(u128::from(a), 10));
                s
            }
            None => return Ok(stars(w)),
        };
        let sign = self.sign_str(neg);
        let point = self.point();
        let build = |lead: bool| {
            let mut s = String::from(sign);
            if intd > 0 {
                let i = usize::try_from(intd).unwrap_or(0);
                s.push_str(&digits_str(&n[..i]));
                s.push(point);
                s.push_str(&digits_str(&n[i..]));
            } else {
                if lead {
                    s.push('0');
                }
                s.push(point);
                for _ in 0..(-intd) {
                    s.push('0');
                }
                s.push_str(&digits_str(&n));
            }
            s.push_str(&es);
            s
        };
        if w == 0 {
            return Ok(build(true));
        }
        let a = build(true);
        if a.chars().count() <= w {
            return Ok(right(&a, w));
        }
        if intd <= 0 {
            let b = build(false);
            if b.chars().count() <= w {
                return Ok(right(&b, w));
            }
        }
        Ok(stars(w))
    }

    fn fmt_g(
        &self,
        x: f64,
        w: usize,
        d: usize,
        e: Option<usize>,
        letter: char,
    ) -> Result<String, Error> {
        if !x.is_finite() {
            return Ok(nonfinite(x, self.plus(), w));
        }
        if d == 0 && self.scale <= 0 {
            return Err(err(ErrorKind::BadFormat, "G needs d above 0 for a real"));
        }
        let (ds, pt) = expand(x);
        let di = i64::try_from(d).unwrap_or(0);
        let mut e10 = if ds.is_empty() { 1 } else { i64::from(pt) };
        if !ds.is_empty() {
            // the choice looks at the value rounded to 16 digits, then a tie goes away from zero
            let (d16, pt16) = limit_digits(&ds, pt, -4);
            let dmode = if self.mode == Mode::Even {
                Mode::Away
            } else {
                self.mode
            };
            let n = round_int(&d16, di, x.is_sign_negative(), dmode);
            e10 = i64::from(pt16);
            if n.len() > d {
                e10 += 1;
            }
        }
        if (0..=di).contains(&e10) {
            let dd = usize::try_from(di - e10).unwrap_or(0);
            let tail = e.map_or(4, |e| e + 2);
            if w == 0 {
                return Ok(self.fmt_f(x, 0, dd, 0, true));
            }
            if w <= tail {
                return Ok(stars(w));
            }
            let mut s = self.fmt_f(x, w - tail, dd, 0, false);
            if s.starts_with('*') {
                return Ok(stars(w));
            }
            s.push_str(&" ".repeat(tail));
            return Ok(s);
        }
        self.fmt_exp(x, 'E', letter, w, d, e)
    }

    fn next_scalar(&mut self) -> Sc<'a> {
        let v = self.vals[self.vi];
        self.vi += 1;
        v
    }

    fn data(&mut self, item: &Item) -> Result<(), Error> {
        let v = self.next_scalar();
        self.kind4 = matches!(v, Sc::R4(_));
        let bad = || {
            err(
                ErrorKind::Mismatch,
                "the value does not agree with the edit descriptor",
            )
        };
        let text = match (item, v) {
            (Item::Int { letter: 'I', w, m }, Sc::I4(_) | Sc::I8(_)) => {
                let i = match v {
                    Sc::I4(i) => i128::from(i),
                    Sc::I8(i) => i128::from(i),
                    _ => 0,
                };
                self.fmt_int(i, *w as usize, m.map(|m| m as usize))?
            }
            (Item::Int { letter, w, m }, _) if *letter != 'I' => {
                let (bits, width) = match v {
                    Sc::I4(i) => (u128::from(u32::from_ne_bytes(i.to_ne_bytes())), 32),
                    Sc::I8(i) => (u128::from(u64::from_ne_bytes(i.to_ne_bytes())), 64),
                    Sc::R4(f) => (u128::from(f.to_bits()), 32),
                    Sc::R8(f) => (u128::from(f.to_bits()), 64),
                    _ => return Err(bad()),
                };
                let _ = width;
                let radix = match letter {
                    'B' => 2,
                    'O' => 8,
                    _ => 16,
                };
                self.fmt_radix(bits, radix, *w as usize, m.map(|m| m as usize))?
            }
            (
                Item::Real {
                    letter,
                    mode,
                    w,
                    d,
                    e,
                },
                Sc::R4(_) | Sc::R8(_),
            ) => {
                let x = match v {
                    Sc::R4(f) => f64::from(f),
                    Sc::R8(f) => f,
                    _ => 0.0,
                };
                let (w, d, e) = (*w as usize, *d as usize, e.map(|e| e as usize));
                match (*letter, *mode) {
                    ('F', _) => self.fmt_f(x, w, d, self.scale, false),
                    ('G', _) => self.fmt_g(x, w, d, e, 'E')?,
                    ('E' | 'D', None) => self.exp_or_special(x, 'E', *letter, w, d, e)?,
                    ('E', Some(m @ ('N' | 'S'))) => self.exp_or_special(x, m, 'E', w, d, e)?,
                    _ => {
                        return Err(err(
                            ErrorKind::Unsupported,
                            "this edit descriptor is not written",
                        ));
                    }
                }
            }
            (Item::G0 { d }, Sc::R4(_) | Sc::R8(_)) => {
                let (x, dflt) = match v {
                    Sc::R4(f) => (f64::from(f), 9),
                    Sc::R8(f) => (f, 17),
                    _ => (0.0, 17),
                };
                self.fmt_g(x, 0, d.map_or(dflt, |d| d as usize), None, 'E')?
            }
            (Item::Logical { w }, Sc::L(b)) => self.fmt_l(b, *w as usize),
            (Item::Logical { w }, Sc::I4(_) | Sc::I8(_) | Sc::R4(_) | Sc::R8(_)) => {
                let nz = match v {
                    Sc::I4(i) => i != 0,
                    Sc::I8(i) => i != 0,
                    Sc::R4(f) => f.to_bits() << 1 != 0,
                    Sc::R8(f) => f.to_bits() << 1 != 0,
                    _ => false,
                };
                self.fmt_l(nz, *w as usize)
            }
            (Item::Char { w }, Sc::T(t)) => fmt_a(t, w.map(|w| w as usize)),
            // G for the other types: I, L, A
            (Item::Real { letter: 'G', w, .. }, Sc::I4(_) | Sc::I8(_)) => {
                let i = match v {
                    Sc::I4(i) => i128::from(i),
                    Sc::I8(i) => i128::from(i),
                    _ => 0,
                };
                self.fmt_int(i, *w as usize, None)?
            }
            (Item::Real { letter: 'G', w, .. }, Sc::L(b)) => self.fmt_l(b, *w as usize),
            (Item::Real { letter: 'G', w, .. }, Sc::T(t)) => {
                fmt_a(t, if *w == 0 { None } else { Some(*w as usize) })
            }
            (Item::G0 { .. }, Sc::I4(_) | Sc::I8(_)) => {
                let i = match v {
                    Sc::I4(i) => i128::from(i),
                    Sc::I8(i) => i128::from(i),
                    _ => 0,
                };
                self.fmt_int(i, 0, None)?
            }
            (Item::G0 { .. }, Sc::L(b)) => self.fmt_l(b, 1),
            (Item::G0 { .. }, Sc::T(t)) => String::from(t),
            _ => return Err(bad()),
        };
        self.put(&text)
    }

    fn exp_or_special(
        &self,
        x: f64,
        form: char,
        letter: char,
        w: usize,
        d: usize,
        e: Option<usize>,
    ) -> Result<String, Error> {
        if !x.is_finite() {
            return Ok(nonfinite(x, self.plus(), w));
        }
        self.fmt_exp(x, form, letter, w, d, e)
    }

    fn fmt_l(&self, b: bool, w: usize) -> String {
        let c = if b { "T" } else { "F" };
        if w == 0 { String::from(c) } else { right(c, w) }
    }

    /// Runs the nodes; returns true when the output ends (no value for a data descriptor, or `:`).
    fn run(&mut self, nodes: &[Node]) -> Result<bool, Error> {
        for node in nodes {
            for _ in 0..node.repeat {
                self.spend(1)?;
                if self.item(&node.item)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn item(&mut self, item: &Item) -> Result<bool, Error> {
        match item {
            Item::Int { .. }
            | Item::Real { .. }
            | Item::G0 { .. }
            | Item::Logical { .. }
            | Item::Char { .. } => {
                if self.vi >= self.vals.len() {
                    return Ok(true);
                }
                self.data(item)?;
            }
            Item::Text(s) => self.put(s)?,
            Item::X(n) | Item::TR(n) => self.pos = self.pos.saturating_add(*n as usize),
            Item::T(n) => self.pos = (*n as usize).saturating_sub(1),
            Item::TL(n) => self.pos = self.pos.saturating_sub(*n as usize),
            Item::Slash => self.end_record()?,
            Item::Colon => return Ok(self.vi >= self.vals.len()),
            Item::Sign(s) => self.sign = if *s == "SP" { Sign::Plus } else { Sign::Auto },
            Item::Scale(k) => self.scale = *k,
            Item::Blank(_) => {}
            Item::Decimal(s) => self.comma = *s == "DC",
            Item::Round(r) => {
                self.mode = match *r {
                    "RU" => Mode::Up,
                    "RD" => Mode::Down,
                    "RZ" => Mode::Zero,
                    "RC" => Mode::Away,
                    _ => Mode::Even,
                }
            }
            Item::Group(nodes) => return self.run(nodes),
            Item::Unlimited(nodes) => {
                if !has_data(nodes) {
                    return Err(err(
                        ErrorKind::NoData,
                        "the unlimited group has no data descriptor",
                    ));
                }
                loop {
                    if self.run(nodes)? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }
}

pub(crate) fn has_data(nodes: &[Node]) -> bool {
    nodes.iter().any(|n| match &n.item {
        Item::Int { .. }
        | Item::Real { .. }
        | Item::G0 { .. }
        | Item::Logical { .. }
        | Item::Char { .. } => true,
        Item::Group(g) | Item::Unlimited(g) => has_data(g),
        _ => false,
    })
}

fn fmt_a(t: &str, w: Option<usize>) -> String {
    match w {
        None => String::from(t),
        Some(w) => {
            let n = t.chars().count();
            if n >= w {
                t.chars().take(w).collect()
            } else {
                right(t, w)
            }
        }
    }
}

fn format_u(mut v: u128, radix: u32) -> String {
    if v == 0 {
        return String::from("0");
    }
    let mut out: Vec<char> = Vec::new();
    while v > 0 {
        out.push(
            char::from_digit(u32::try_from(v % u128::from(radix)).unwrap_or(0), radix)
                .unwrap_or('0')
                .to_ascii_uppercase(),
        );
        v /= u128::from(radix);
    }
    out.iter().rev().collect()
}

fn pad_min(digits: &mut String, m: Option<usize>) {
    if let Some(m) = m {
        while digits.len() < m {
            digits.insert(0, '0');
        }
    }
}

fn flatten<'a>(values: &[ValueRef<'a>]) -> Vec<Sc<'a>> {
    let mut v = Vec::with_capacity(values.len());
    for x in values {
        match *x {
            ValueRef::Int(i) => v.push(Sc::I8(i)),
            ValueRef::Int4(i) => v.push(Sc::I4(i)),
            ValueRef::Real4(f) => v.push(Sc::R4(f)),
            ValueRef::Real8(f) => v.push(Sc::R8(f)),
            ValueRef::Complex4(a, b) => {
                v.push(Sc::R4(a));
                v.push(Sc::R4(b));
            }
            ValueRef::Complex8(a, b) => {
                v.push(Sc::R8(a));
                v.push(Sc::R8(b));
            }
            ValueRef::Logical(b) => v.push(Sc::L(b)),
            ValueRef::Text(t) => v.push(Sc::T(t)),
        }
    }
    v
}

/// Writes the values with the format and returns the records as text, without line ends.
///
/// A `/` ends a record. When the format ends and values are left, a new record starts and control goes back to
/// the last group of the first level with its repeat count (or to the start). A complex value takes two real
/// descriptors. `ValueRef::Int` is an integer of 8 bytes, `ValueRef::Int4` one of 4 bytes.
///
/// # Errors
/// `Mismatch` when a value does not agree with its descriptor (except `G`), `NoData` when values are left and
/// the format has no data descriptor, `BadFormat` for a width smaller than the minimum digits and for `E`, `D`,
/// `EN`, `ES` and `G` of a real with `d = 0`, `Unsupported` for `EX`, `Limit` when the work is above
/// [`MAX_WORK`].
///
/// # Limits
/// At most [`MAX_WORK`] characters and items per call; text is counted in `char`s.
///
/// # Examples
/// ```
/// use ricemath_fortranio::format::{write::write_formatted, Format};
/// use ricemath_fortranio::value::ValueRef;
/// let f = Format::parse("(I3,F7.2)").unwrap();
/// let r = write_formatted(&f, &[ValueRef::Int(5), ValueRef::Real8(0.5)]).unwrap();
/// assert_eq!(r, ["  5   0.50"]);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: algorithm.
/// Method: docs/methods/format.md#write_formatted
/// ricemath-fortranio repository (2026), Output of tests/oracle/fmtwrite.f90 compiled with gfortran 15.2 (tests/data/fmtwrite.out): records written with a FORMAT; tests/data/fmtwrite.out; read directly; role: algorithm.
/// Note: The meaning of the descriptors was also taken from the text of the Fortran standard (read none, see PROVENANCE.md); only the oracle output was read.
/// ```
/// <!-- bibliography:end -->
pub fn write_formatted(format: &Format, values: &[ValueRef<'_>]) -> Result<Vec<String>, Error> {
    let mut st = State {
        vals: flatten(values),
        vi: 0,
        rec: Vec::new(),
        pos: 0,
        records: Vec::new(),
        scale: 0,
        sign: Sign::Auto,
        mode: Mode::Even,
        comma: false,
        budget: MAX_WORK,
        kind4: false,
    };
    let items = &format.items;
    let restart = items
        .iter()
        .rposition(|n| matches!(n.item, Item::Group(_) | Item::Unlimited(_)))
        .unwrap_or(0);
    let mut start = 0;
    loop {
        if st.run(&items[start..])? || st.vi >= st.vals.len() {
            break;
        }
        if !has_data(&items[restart..]) {
            return Err(err(
                ErrorKind::NoData,
                "values are left and the format has no data descriptor",
            ));
        }
        st.end_record()?;
        start = restart;
    }
    st.end_record()?;
    Ok(st.records)
}

/// Like [`write_formatted`], but writes each record, then a line feed, to `out`.
///
/// # Errors
/// The errors of [`write_formatted`]; a failure of `out` is reported as kind `Limit`.
///
/// # Examples
/// ```
/// use ricemath_fortranio::format::{write::write_formatted_to, Format};
/// use ricemath_fortranio::value::ValueRef;
/// let mut s = String::new();
/// let f = Format::parse("(I2,/,I2)").unwrap();
/// write_formatted_to(&f, &[ValueRef::Int(1), ValueRef::Int(2)], &mut s).unwrap();
/// assert_eq!(s, " 1\n 2\n");
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: same-as.
/// Same method as `write_formatted`.
/// ```
/// <!-- bibliography:end -->
pub fn write_formatted_to(
    format: &Format,
    values: &[ValueRef<'_>],
    out: &mut impl fmt::Write,
) -> Result<(), Error> {
    for r in write_formatted(format, values)? {
        out.write_str(&r)
            .and_then(|()| out.write_char('\n'))
            .map_err(|_| err(ErrorKind::Limit, "the output could not be written"))?;
    }
    Ok(())
}
