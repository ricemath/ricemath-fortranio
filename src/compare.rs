//! Compare two outputs by their numbers, with tolerances. The rules are in spec/compare.md.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]

use crate::number::parse_real_free;
use crate::value::{Error, ErrorKind};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

/// How many differences a report keeps.
pub const MAX_KEPT_DIFFERENCES: usize = 20;
/// The most values that one repeat count such as `3*1.5` may give.
const MAX_REPEAT: usize = 4096;
const MARK: char = '\u{1}';

/// A rule that sets the tolerance of a part of a file. A `None` keeps the value of the options.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tolerance {
    /// Absolute tolerance.
    pub abs: Option<f64>,
    /// Relative tolerance.
    pub rel: Option<f64>,
}

/// Rules for parts of a file. Make them with [`Rules::parse`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rules {
    /// `ignore line <pattern>`: lines that contain the pattern.
    pub ignore_lines: Vec<String>,
    /// `ignore from <pattern> to <pattern>`: the lines between two marks, both included.
    pub ignore_ranges: Vec<(String, String)>,
    /// `column <n> ...`: a tolerance for the n-th number of each line (n from 1).
    pub columns: Vec<(usize, Tolerance)>,
    /// `after <pattern> ...`: a tolerance for the lines after a heading.
    pub after: Vec<(String, Tolerance)>,
}

/// Options of a comparison. `Options::default()` asks for exact numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// Two numbers agree when they differ by at most this.
    pub abs_tol: f64,
    /// Two numbers agree when they differ by at most this times the larger magnitude.
    pub rel_tol: f64,
    /// Two numbers agree when they differ by at most one unit of the last printed place of the shorter one.
    pub printed_digits: bool,
    /// NaN agrees with NaN.
    pub nan_equal: bool,
    /// Do not join blanks of the text parts.
    pub exact_blanks: bool,
    /// Rules for parts of a file.
    pub rules: Rules,
    /// The largest table (lines of A times lines of B) that the line alignment may fill.
    pub work_limit: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            abs_tol: 0.0,
            rel_tol: 0.0,
            printed_digits: false,
            nan_equal: false,
            exact_blanks: false,
            rules: Rules::default(),
            work_limit: 4_000_000,
        }
    }
}

/// The kind of a difference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffKind {
    /// Two numbers that do not agree.
    Number,
    /// Two lines whose text parts or count of numbers differ.
    Text,
    /// A line that only file A has.
    OnlyA,
    /// A line that only file B has.
    OnlyB,
}

/// A place. A value of 0 means that the field does not apply.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Place {
    /// Line in A (from 1).
    pub line_a: usize,
    /// Line in B (from 1).
    pub line_b: usize,
    /// Byte column in A (from 1).
    pub column_a: usize,
    /// Byte column in B (from 1).
    pub column_b: usize,
    /// Index of the number in the line (from 1), or the linear index in an array.
    pub index: usize,
    /// Subscripts from 1 in column-major order (arrays only).
    pub subscripts: Vec<usize>,
}

/// One difference.
#[derive(Debug, Clone, PartialEq)]
pub struct Difference {
    /// The kind.
    pub kind: DiffKind,
    /// Where.
    pub place: Place,
    /// The text of the number or line in A.
    pub a: String,
    /// The text of the number or line in B.
    pub b: String,
    /// The difference in units in the last place (arrays only).
    pub ulps: Option<u64>,
}

/// The largest difference of one measure.
#[derive(Debug, Clone, PartialEq)]
pub struct Largest {
    /// The size of the difference.
    pub value: f64,
    /// Where.
    pub place: Place,
    /// The value in A.
    pub a: f64,
    /// The value in B.
    pub b: f64,
}

/// The result of a comparison.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Report {
    /// True when nothing differs.
    pub equal: bool,
    /// Pairs of numbers that were compared.
    pub compared: usize,
    /// Pairs with the same bits (or the same text).
    pub equal_bits: usize,
    /// Pairs that agree with different bits.
    pub within_tolerance: usize,
    /// Pairs that do not agree.
    pub outside: usize,
    /// Pairs of lines whose text parts differ.
    pub text_differences: usize,
    /// Lines that only A has.
    pub only_a: usize,
    /// Lines that only B has.
    pub only_b: usize,
    /// The largest absolute difference, if any pair differs.
    pub max_abs: Option<Largest>,
    /// The largest relative difference, if any pair differs.
    pub max_rel: Option<Largest>,
    /// The largest difference in units in the last place (arrays only).
    pub max_ulps: u64,
    /// The first differences, at most [`MAX_KEPT_DIFFERENCES`].
    pub differences: Vec<Difference>,
    /// A note, for example that the line alignment was too large.
    pub note: Option<String>,
}

// ---------------------------------------------------------------------------------------------------------
// Patterns and rules

/// True when the line contains the pattern. `*` stands for any text; there is no other special sign.
fn contains_pattern(line: &str, pattern: &str) -> bool {
    let mut rest = line;
    for piece in pattern.split('*') {
        if piece.is_empty() {
            continue;
        }
        match rest.find(piece) {
            Some(at) => rest = &rest[at + piece.len()..],
            None => return false,
        }
    }
    true
}

fn parse_tolerance(words: &[&str], pos: usize, line: usize) -> Result<Tolerance, Error> {
    let mut tol = Tolerance::default();
    let mut i = 0;
    while i < words.len() {
        let slot = match words[i] {
            "abs" => &mut tol.abs,
            "rel" => &mut tol.rel,
            _ => {
                return Err(Error::new(
                    ErrorKind::Mismatch,
                    pos,
                    &format!("rules line {line}: expected abs or rel"),
                ));
            }
        };
        let v = words
            .get(i + 1)
            .and_then(|w| parse_real_free(w).ok())
            .filter(|v| v.is_finite() && *v >= 0.0);
        match v {
            Some(v) => *slot = Some(v),
            None => {
                return Err(Error::new(
                    ErrorKind::BadNumber,
                    pos,
                    &format!("rules line {line}: bad tolerance"),
                ));
            }
        }
        i += 2;
    }
    Ok(tol)
}

impl Rules {
    /// Reads the rules from text (see spec/compare.md). Blank lines and lines that start with `#` are skipped.
    ///
    /// # Errors
    /// `Mismatch` or `BadNumber` with the byte position of the bad line.
    ///
    /// # Examples
    /// ```
    /// let rules = ricemath_fortranio::compare::Rules::parse("ignore line Date:*\ncolumn 2 abs 1e-6\n").unwrap();
    /// assert_eq!(rules.ignore_lines.len(), 1);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/compare.md#rules-parse
    /// ```
    /// <!-- bibliography:end -->
    pub fn parse(text: &str) -> Result<Rules, Error> {
        let mut rules = Rules::default();
        let mut pos = 0usize;
        for (n, raw) in text.split('\n').enumerate() {
            let at = pos;
            pos += raw.len() + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let bad = |why: &str| {
                Error::new(
                    ErrorKind::Mismatch,
                    at,
                    &format!("rules line {}: {why}", n + 1),
                )
            };
            let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let rest = rest.trim();
            match word {
                "ignore" => {
                    let (what, arg) = rest
                        .split_once(char::is_whitespace)
                        .ok_or_else(|| bad("missing pattern"))?;
                    let arg = arg.trim();
                    match what {
                        "line" if !arg.is_empty() => rules.ignore_lines.push(arg.to_string()),
                        "from" => {
                            let (from, to) = arg.split_once(" to ").ok_or_else(|| {
                                bad("expected: ignore from <pattern> to <pattern>")
                            })?;
                            if from.trim().is_empty() || to.trim().is_empty() {
                                return Err(bad("empty pattern"));
                            }
                            rules
                                .ignore_ranges
                                .push((from.trim().to_string(), to.trim().to_string()));
                        }
                        _ => {
                            return Err(bad(
                                "expected: ignore line <pattern> or ignore from <pattern> to <pattern>",
                            ));
                        }
                    }
                }
                "column" => {
                    let words: Vec<&str> = rest.split_whitespace().collect();
                    let n_col = words
                        .first()
                        .and_then(|w| w.parse::<usize>().ok())
                        .filter(|c| *c >= 1);
                    let n_col = n_col.ok_or_else(|| bad("expected a column number from 1"))?;
                    rules
                        .columns
                        .push((n_col, parse_tolerance(&words[1..], at, n + 1)?));
                }
                "after" => {
                    // The pattern is the text up to the word abs or rel.
                    let words: Vec<&str> = rest.split_whitespace().collect();
                    let cut = words
                        .iter()
                        .position(|w| *w == "abs" || *w == "rel")
                        .unwrap_or(words.len());
                    if cut == 0 {
                        return Err(bad("missing pattern"));
                    }
                    let pattern = words[..cut].join(" ");
                    rules
                        .after
                        .push((pattern, parse_tolerance(&words[cut..], at, n + 1)?));
                }
                _ => return Err(bad("unknown rule")),
            }
        }
        Ok(rules)
    }
}

// ---------------------------------------------------------------------------------------------------------
// Scanning of a line

#[derive(Clone, Copy)]
struct Tok {
    /// Column (from 1) of the start of the whole token, with its repeat count.
    col: usize,
    /// The text of the value.
    s: usize,
    e: usize,
    star: bool,
}

fn word_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Length of a Fortran real or integer starting at `i` (sign allowed), or 0.
fn number_len(b: &[u8], i: usize) -> usize {
    let n = b.len();
    let mut j = i;
    if j < n && (b[j] == b'+' || b[j] == b'-') {
        j += 1;
    }
    let d0 = j;
    while j < n && b[j].is_ascii_digit() {
        j += 1;
    }
    let mut digits = j - d0;
    let mut point = false;
    if j < n && b[j] == b'.' {
        point = true;
        j += 1;
        let f0 = j;
        while j < n && b[j].is_ascii_digit() {
            j += 1;
        }
        digits += j - f0;
    }
    if digits == 0 {
        return 0;
    }
    if j < n {
        let mut k = j;
        let letter = matches!(b[k], b'e' | b'E' | b'd' | b'D' | b'q' | b'Q');
        if letter {
            k += 1;
        }
        if k < n && (b[k] == b'+' || b[k] == b'-') && (letter || point) {
            k += 1;
        } else if !letter {
            k = j;
        }
        if k > j {
            let e0 = k;
            while k < n && b[k].is_ascii_digit() {
                k += 1;
            }
            if k > e0 {
                j = k;
            }
        }
    }
    j - i
}

/// Length of `inf`, `infinity` or `nan` (with sign) at `i`, or 0.
fn special_len(b: &[u8], i: usize) -> usize {
    let mut j = i;
    if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
        j += 1;
    }
    let rest = &b[j..];
    let starts = |w: &[u8]| rest.len() >= w.len() && rest[..w.len()].eq_ignore_ascii_case(w);
    let l = if starts(b"infinity") {
        8
    } else if starts(b"inf") || starts(b"nan") {
        3
    } else {
        return 0;
    };
    j - i + l
}

/// Scans a line. Fills the tokens and the skeleton (text parts with one mark for each number).
fn scan(line: &str, exact: bool, toks: &mut Vec<Tok>, skel: &mut String, raw: &mut String) {
    toks.clear();
    skel.clear();
    raw.clear();
    let b = line.as_bytes();
    let n = b.len();
    let mut i = 0usize;
    let mut text_from = 0usize;
    while i < n {
        let c = b[i];
        let prev_ok = i == 0 || !word_byte(b[i - 1]);
        let start_like = c.is_ascii_digit()
            || c == b'.'
            || c == b'+'
            || c == b'-'
            || c == b'*'
            || c.is_ascii_alphabetic();
        if !start_like || !prev_ok {
            i += 1;
            continue;
        }
        let mut len;
        let mut star = false;
        let mut repeat = 1usize;
        let mut vs = i;
        if c == b'*' {
            let mut j = i;
            while j < n && b[j] == b'*' {
                j += 1;
            }
            len = j - i;
            star = true;
        } else if c.is_ascii_alphabetic()
            || ((c == b'+' || c == b'-') && i + 1 < n && b[i + 1].is_ascii_alphabetic())
        {
            len = special_len(b, i);
        } else {
            len = number_len(b, i);
            // Repeat count: digits only, then `*`, then a value.
            if len > 0
                && i + len < n
                && b[i + len] == b'*'
                && b[i..i + len].iter().all(u8::is_ascii_digit)
            {
                let v = i + len + 1;
                let vl = if v < n {
                    number_len(b, v).max(special_len(b, v))
                } else {
                    0
                };
                let r = line[i..i + len].parse::<usize>().unwrap_or(usize::MAX);
                if vl > 0 && (1..=MAX_REPEAT).contains(&r) {
                    repeat = r;
                    vs = v;
                    len = (v - i) + vl;
                }
            }
        }
        let end_ok = i + len >= n || !word_byte(b[i + len]);
        if len == 0 || !end_ok {
            // Not a number: skip this byte and the word that follows.
            i += 1;
            while i < n && word_byte(b[i]) {
                i += 1;
            }
            continue;
        }
        let (s, e) = if repeat > 1 {
            (vs, i + len)
        } else {
            (i, i + len)
        };
        // Text before the token.
        raw.push_str(&line[text_from..i]);
        for _ in 0..repeat {
            raw.push(MARK);
            toks.push(Tok {
                col: i + 1,
                s,
                e,
                star,
            });
        }
        i += len;
        text_from = i;
    }
    raw.push_str(&line[text_from..]);
    if exact {
        skel.push_str(raw);
        return;
    }
    let mut pending = false;
    for ch in raw.chars() {
        if ch == ' ' || ch == '\t' {
            pending = true;
            continue;
        }
        if pending && !skel.is_empty() && !skel.ends_with(MARK) && ch != MARK {
            skel.push(' ');
        }
        pending = false;
        skel.push(ch);
    }
}

// ---------------------------------------------------------------------------------------------------------
// Numbers

fn pow10(k: i32) -> f64 {
    let k = k.clamp(-340, 340);
    let mut r = 1.0f64;
    for _ in 0..k.unsigned_abs() {
        r *= 10.0;
    }
    if k < 0 { 1.0 / r } else { r }
}

/// Exponent of 10 of the last printed place of a number text.
fn last_place(t: &str) -> i32 {
    let b = t.as_bytes();
    let mut frac = 0i32;
    let mut in_frac = false;
    let mut exp = 0i32;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'.' => in_frac = true,
            b'0'..=b'9' if in_frac => frac += 1,
            b'e' | b'E' | b'd' | b'D' | b'q' | b'Q' | b'+' | b'-' if i > 0 => {
                let mut j = i;
                if b[j].is_ascii_alphabetic() {
                    j += 1;
                }
                let neg = j < b.len() && b[j] == b'-';
                if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
                    j += 1;
                }
                let mut v = 0i32;
                while j < b.len() && b[j].is_ascii_digit() {
                    v = v.saturating_mul(10).saturating_add(i32::from(b[j] - b'0'));
                    j += 1;
                }
                exp = if neg { -v } else { v };
                break;
            }
            _ => {}
        }
        i += 1;
    }
    exp.saturating_sub(frac)
}

fn parse_value(t: &str) -> f64 {
    let (neg, body) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let lower = body.as_bytes();
    let v = if lower.len() >= 3 && lower[..3].eq_ignore_ascii_case(b"nan") {
        f64::NAN
    } else if lower.len() >= 3 && lower[..3].eq_ignore_ascii_case(b"inf") {
        f64::INFINITY
    } else {
        parse_real_free(body).unwrap_or(f64::NAN)
    };
    if neg { -v } else { v }
}

fn is_nan_text(t: &str) -> bool {
    t.trim_start_matches(['+', '-'])
        .get(..3)
        .is_some_and(|p| p.eq_ignore_ascii_case("nan"))
}

/// Do two values agree? `unit` is the unit of the last printed place, when it is used.
fn agree(a: f64, b: f64, abs: f64, rel: f64, unit: Option<f64>, nan_equal: bool) -> bool {
    if a.is_nan() || b.is_nan() {
        return nan_equal && a.is_nan() && b.is_nan();
    }
    if a == b {
        return true;
    }
    if a.is_infinite() || b.is_infinite() {
        return false;
    }
    let d = (a - b).abs();
    if d <= abs || d <= rel * a.abs().max(b.abs()) {
        return true;
    }
    match unit {
        Some(u) => d <= u * (1.0 + 1e-9),
        None => false,
    }
}

fn ulps64(a: f64, b: f64) -> Option<u64> {
    if a.is_nan() || b.is_nan() {
        return None;
    }
    let k = |x: f64| {
        let bits = x.to_bits();
        if bits >> 63 == 1 {
            !bits
        } else {
            bits | (1 << 63)
        }
    };
    Some(k(a).abs_diff(k(b)))
}

fn ulps32(a: f32, b: f32) -> Option<u64> {
    if a.is_nan() || b.is_nan() {
        return None;
    }
    let k = |x: f32| {
        let bits = x.to_bits();
        u64::from(if bits >> 31 == 1 {
            !bits
        } else {
            bits | (1 << 31)
        })
    };
    Some(k(a).abs_diff(k(b)))
}

fn clip(s: &str) -> String {
    let mut end = s.len().min(200);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

impl Report {
    fn push(&mut self, d: Difference) {
        if self.differences.len() < MAX_KEPT_DIFFERENCES {
            self.differences.push(d);
        }
    }

    /// Records the sizes of a pair that was compared.
    fn measure(&mut self, a: f64, b: f64, place: &Place) {
        if !(a.is_finite() && b.is_finite()) {
            return;
        }
        let d = (a - b).abs();
        if d == 0.0 {
            return;
        }
        let r = d / a.abs().max(b.abs());
        let mk = |value| Largest {
            value,
            place: place.clone(),
            a,
            b,
        };
        if self.max_abs.as_ref().is_none_or(|m| d > m.value) {
            self.max_abs = Some(mk(d));
        }
        if self.max_rel.as_ref().is_none_or(|m| r > m.value) {
            self.max_rel = Some(mk(r));
        }
    }

    fn finish(mut self) -> Report {
        self.equal =
            self.outside == 0 && self.text_differences == 0 && self.only_a == 0 && self.only_b == 0;
        self
    }

    /// Number of differences of all kinds.
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/compare.md#report-difference_count
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn difference_count(&self) -> usize {
        self.outside + self.text_differences + self.only_a + self.only_b
    }

    /// The report as text for people.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::compare::{compare_text, Options};
    /// let r = compare_text("1.0\n", "1.00\n", &Options::default());
    /// assert!(r.to_text().starts_with("EQUAL"));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/compare.md#report-to_text
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        s.push_str(if self.equal { "EQUAL\n" } else { "DIFFERENT\n" });
        s.push_str(&format!(
            "numbers compared: {}; equal bits: {}; within tolerance: {}; outside tolerance: {}\n",
            self.compared, self.equal_bits, self.within_tolerance, self.outside
        ));
        s.push_str(&format!(
            "text differences: {}; lines only in A: {}; lines only in B: {}\n",
            self.text_differences, self.only_a, self.only_b
        ));
        for (name, l) in [("absolute", &self.max_abs), ("relative", &self.max_rel)] {
            if let Some(l) = l {
                s.push_str(&format!(
                    "largest {name} difference: {:e} ({:?} vs {:?}) at {}\n",
                    l.value,
                    l.a,
                    l.b,
                    place_text(&l.place)
                ));
            }
        }
        if self.max_ulps > 0 {
            s.push_str(&format!(
                "largest difference in units in the last place: {}\n",
                self.max_ulps
            ));
        }
        if let Some(n) = &self.note {
            s.push_str(&format!("note: {n}\n"));
        }
        if !self.differences.is_empty() {
            s.push_str(&format!(
                "first {} of {} differences:\n",
                self.differences.len(),
                self.difference_count()
            ));
            for d in &self.differences {
                let what = match d.kind {
                    DiffKind::Number => format!("number {} vs {}", d.a, d.b),
                    DiffKind::Text => format!("text {:?} vs {:?}", d.a, d.b),
                    DiffKind::OnlyA => format!("only in A {:?}", d.a),
                    DiffKind::OnlyB => format!("only in B {:?}", d.b),
                };
                let ulps = d.ulps.map_or(String::new(), |u| format!(" ({u} ulp)"));
                s.push_str(&format!("  {}: {what}{ulps}\n", place_text(&d.place)));
            }
        }
        s
    }

    /// The report as JSON, written by hand. A number that is not finite is written as `null`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::compare::{compare_text, Options};
    /// let r = compare_text("1\n", "1\n", &Options::default());
    /// assert!(r.to_json().starts_with("{\"equal\":true"));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/compare.md#report-to_json
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!(
            "{{\"equal\":{},\"compared\":{},\"equal_bits\":{},\"within_tolerance\":{},\"outside\":{},\"text_differences\":{},\"only_a\":{},\"only_b\":{},\"max_ulps\":{}",
            self.equal, self.compared, self.equal_bits, self.within_tolerance, self.outside, self.text_differences, self.only_a, self.only_b, self.max_ulps
        ));
        for (name, l) in [("max_abs", &self.max_abs), ("max_rel", &self.max_rel)] {
            s.push_str(&format!(",\"{name}\":"));
            match l {
                None => s.push_str("null"),
                Some(l) => {
                    s.push_str(&format!(
                        "{{\"value\":{},\"a\":{},\"b\":{},\"place\":{}}}",
                        jnum(l.value),
                        jnum(l.a),
                        jnum(l.b),
                        jplace(&l.place)
                    ));
                }
            }
        }
        s.push_str(",\"note\":");
        match &self.note {
            None => s.push_str("null"),
            Some(n) => s.push_str(&jstr(n)),
        }
        s.push_str(",\"differences\":[");
        for (i, d) in self.differences.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            let kind = match d.kind {
                DiffKind::Number => "number",
                DiffKind::Text => "text",
                DiffKind::OnlyA => "only_a",
                DiffKind::OnlyB => "only_b",
            };
            let ulps = d.ulps.map_or(String::from("null"), |u| u.to_string());
            s.push_str(&format!(
                "{{\"kind\":\"{kind}\",\"place\":{},\"a\":{},\"b\":{},\"ulps\":{ulps}}}",
                jplace(&d.place),
                jstr(&d.a),
                jstr(&d.b)
            ));
        }
        s.push_str("]}");
        s
    }
}

fn place_text(p: &Place) -> String {
    let mut s = String::new();
    if !p.subscripts.is_empty() {
        let subs: Vec<String> = p.subscripts.iter().map(ToString::to_string).collect();
        s.push_str(&format!("element ({}) index {}", subs.join(","), p.index));
        return s;
    }
    if p.line_a > 0 {
        s.push_str(&format!("A line {}", p.line_a));
        if p.column_a > 0 {
            s.push_str(&format!(" column {}", p.column_a));
        }
    }
    if p.line_b > 0 {
        if !s.is_empty() {
            s.push_str(", ");
        }
        s.push_str(&format!("B line {}", p.line_b));
        if p.column_b > 0 {
            s.push_str(&format!(" column {}", p.column_b));
        }
    }
    if p.index > 0 {
        s.push_str(&format!(", number {}", p.index));
    }
    s
}

fn jnum(x: f64) -> String {
    if x.is_finite() {
        format!("{x:e}")
    } else {
        String::from("null")
    }
}

fn jstr(t: &str) -> String {
    let mut s = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

fn jplace(p: &Place) -> String {
    let subs: Vec<String> = p.subscripts.iter().map(ToString::to_string).collect();
    format!(
        "{{\"line_a\":{},\"line_b\":{},\"column_a\":{},\"column_b\":{},\"index\":{},\"subscripts\":[{}]}}",
        p.line_a,
        p.line_b,
        p.column_a,
        p.column_b,
        p.index,
        subs.join(",")
    )
}

// ---------------------------------------------------------------------------------------------------------
// Text comparison

struct Ln<'a> {
    no: usize,
    text: &'a str,
    /// 0, or the number of the `after` rule in force plus 1.
    after: usize,
}

/// Lines of a text that the rules do not ignore.
fn select_lines<'a>(text: &'a str, rules: &Rules) -> Vec<Ln<'a>> {
    let mut out = Vec::new();
    let mut after = 0usize;
    let mut in_range: Option<usize> = None;
    for (i, line) in text.lines().enumerate() {
        for (k, (pat, _)) in rules.after.iter().enumerate() {
            if contains_pattern(line, pat) {
                after = k + 1;
                break;
            }
        }
        let mut ignored = rules.ignore_lines.iter().any(|p| contains_pattern(line, p));
        if let Some(r) = in_range {
            ignored = true;
            if contains_pattern(line, &rules.ignore_ranges[r].1) {
                in_range = None;
            }
        } else if let Some(r) = rules
            .ignore_ranges
            .iter()
            .position(|(from, _)| contains_pattern(line, from))
        {
            ignored = true;
            if !contains_pattern(line, &rules.ignore_ranges[r].1) {
                in_range = Some(r);
            }
        }
        if !ignored {
            out.push(Ln {
                no: i + 1,
                text: line,
                after,
            });
        }
    }
    out
}

struct Work {
    ta: Vec<Tok>,
    tb: Vec<Tok>,
    sa: String,
    sb: String,
    raw: String,
}

fn tolerance_for(opts: &Options, after: usize, index: usize) -> (f64, f64) {
    let (mut abs, mut rel) = (opts.abs_tol, opts.rel_tol);
    if after > 0 {
        let t = opts.rules.after[after - 1].1;
        abs = t.abs.unwrap_or(abs);
        rel = t.rel.unwrap_or(rel);
    }
    for (c, t) in &opts.rules.columns {
        if *c == index {
            abs = t.abs.unwrap_or(abs);
            rel = t.rel.unwrap_or(rel);
        }
    }
    (abs, rel)
}

fn compare_pair(la: &Ln<'_>, lb: &Ln<'_>, opts: &Options, w: &mut Work, rep: &mut Report) {
    scan(la.text, opts.exact_blanks, &mut w.ta, &mut w.sa, &mut w.raw);
    scan(lb.text, opts.exact_blanks, &mut w.tb, &mut w.sb, &mut w.raw);
    if w.sa != w.sb || w.ta.len() != w.tb.len() {
        rep.text_differences += 1;
        rep.push(Difference {
            kind: DiffKind::Text,
            place: Place {
                line_a: la.no,
                line_b: lb.no,
                ..Place::default()
            },
            a: clip(la.text),
            b: clip(lb.text),
            ulps: None,
        });
        return;
    }
    for k in 0..w.ta.len() {
        let (x, y) = (w.ta[k], w.tb[k]);
        let (ta, tb) = (&la.text[x.s..x.e], &lb.text[y.s..y.e]);
        rep.compared += 1;
        let place = Place {
            line_a: la.no,
            line_b: lb.no,
            column_a: x.col,
            column_b: y.col,
            index: k + 1,
            subscripts: Vec::new(),
        };
        let ok;
        if x.star || y.star {
            ok = x.star && y.star;
            if ok {
                rep.equal_bits += 1;
            }
        } else if ta == tb && !is_nan_text(ta) {
            rep.equal_bits += 1;
            continue;
        } else {
            let (a, b) = (parse_value(ta), parse_value(tb));
            let (abs, rel) = tolerance_for(opts, la.after, k + 1);
            let unit = if opts.printed_digits {
                Some(pow10(last_place(ta).max(last_place(tb))))
            } else {
                None
            };
            ok = agree(a, b, abs, rel, unit, opts.nan_equal);
            rep.measure(a, b, &place);
            if ok {
                if a.to_bits() == b.to_bits() {
                    rep.equal_bits += 1;
                } else {
                    rep.within_tolerance += 1;
                }
            }
        }
        if !ok {
            rep.outside += 1;
            rep.push(Difference {
                kind: DiffKind::Number,
                place,
                a: ta.to_string(),
                b: tb.to_string(),
                ulps: None,
            });
        }
    }
}

fn only(line: &Ln<'_>, a_side: bool, rep: &mut Report) {
    let mut place = Place::default();
    if a_side {
        place.line_a = line.no;
        rep.only_a += 1;
    } else {
        place.line_b = line.no;
        rep.only_b += 1;
    }
    let t = clip(line.text);
    rep.push(Difference {
        kind: if a_side {
            DiffKind::OnlyA
        } else {
            DiffKind::OnlyB
        },
        place,
        a: if a_side { t.clone() } else { String::new() },
        b: if a_side { String::new() } else { t },
        ulps: None,
    });
}

/// Compares two texts by their numbers.
///
/// Each line is cut into numbers (Fortran forms, `3*1.5`, `***`, `Inf`, `NaN`) and other text. The other
/// text must be equal after blanks are joined. Lines that only one text has are found with a longest common
/// subsequence of the lines (see spec/compare.md).
///
/// # Examples
/// ```
/// use ricemath_fortranio::compare::{compare_text, Options};
/// let r = compare_text("x = 0.1000E+01\n", "x = 1.00000\n", &Options::default());
/// assert!(r.equal);
/// ```
///
/// # Errors
/// None: any input gives a report.
///
/// # Limits
/// The table of the line alignment has at most `work_limit` cells; above it the lines are compared one by
/// one and the report has a note. A repeat count above 4096 is text.
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: definition.
/// Method: docs/methods/compare.md#compare_text
/// ```
/// <!-- bibliography:end -->
#[must_use]
pub fn compare_text(a: &str, b: &str, opts: &Options) -> Report {
    let la = select_lines(a, &opts.rules);
    let lb = select_lines(b, &opts.rules);
    let mut rep = Report::default();
    let mut w = Work {
        ta: Vec::new(),
        tb: Vec::new(),
        sa: String::new(),
        sb: String::new(),
        raw: String::new(),
    };
    let (n, m) = (la.len(), lb.len());
    if n == m {
        for i in 0..n {
            compare_pair(&la[i], &lb[i], opts, &mut w, &mut rep);
        }
        return rep.finish();
    }
    // Common start and end.
    let same = |x: &Ln<'_>, y: &Ln<'_>, w: &mut Work| {
        scan(x.text, opts.exact_blanks, &mut w.ta, &mut w.sa, &mut w.raw);
        scan(y.text, opts.exact_blanks, &mut w.tb, &mut w.sb, &mut w.raw);
        w.sa == w.sb
    };
    let mut p = 0;
    while p < n && p < m && same(&la[p], &lb[p], &mut w) {
        compare_pair(&la[p], &lb[p], opts, &mut w, &mut rep);
        p += 1;
    }
    let mut s = 0;
    while s < n - p && s < m - p && same(&la[n - 1 - s], &lb[m - 1 - s], &mut w) {
        s += 1;
    }
    let (ma, mb) = (&la[p..n - s], &lb[p..m - s]);
    let (x, y) = (ma.len(), mb.len());
    let ops = align(ma, mb, opts, &mut rep, x, y);
    for op in ops {
        match op {
            (Some(i), Some(j)) => compare_pair(&ma[i], &mb[j], opts, &mut w, &mut rep),
            (Some(i), None) => only(&ma[i], true, &mut rep),
            (None, Some(j)) => only(&mb[j], false, &mut rep),
            (None, None) => {}
        }
    }
    for k in (0..s).rev() {
        compare_pair(&la[n - 1 - k], &lb[m - 1 - k], opts, &mut w, &mut rep);
    }
    rep.finish()
}

/// The pairs of the longest common subsequence, with the lines of one side only as `(Some, None)`.
fn align(
    ma: &[Ln<'_>],
    mb: &[Ln<'_>],
    opts: &Options,
    rep: &mut Report,
    x: usize,
    y: usize,
) -> Vec<(Option<usize>, Option<usize>)> {
    let mut ops = Vec::new();
    if x == 0 || y == 0 || x.checked_mul(y).is_none_or(|c| c > opts.work_limit) {
        if x != 0 && y != 0 {
            rep.note = Some(String::from(
                "the line alignment is too large; lines were compared one by one",
            ));
        }
        for i in 0..x.max(y) {
            ops.push((
                if i < x { Some(i) } else { None },
                if i < y { Some(i) } else { None },
            ));
        }
        return ops;
    }
    let keys = |side: &[Ln<'_>]| -> Vec<String> {
        let (mut t, mut s, mut r) = (Vec::new(), String::new(), String::new());
        side.iter()
            .map(|l| {
                scan(l.text, opts.exact_blanks, &mut t, &mut s, &mut r);
                s.clone()
            })
            .collect()
    };
    let (ka, kb) = (keys(ma), keys(mb));
    let width = y + 1;
    let mut t = vec![0u32; (x + 1) * width];
    for i in (0..x).rev() {
        for j in (0..y).rev() {
            t[i * width + j] = if ka[i] == kb[j] {
                t[(i + 1) * width + j + 1] + 1
            } else {
                t[(i + 1) * width + j].max(t[i * width + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < x && j < y {
        if ka[i] == kb[j] {
            ops.push((Some(i), Some(j)));
            i += 1;
            j += 1;
        } else if t[(i + 1) * width + j] >= t[i * width + j + 1] {
            ops.push((Some(i), None));
            i += 1;
        } else {
            ops.push((None, Some(j)));
            j += 1;
        }
    }
    while i < x {
        ops.push((Some(i), None));
        i += 1;
    }
    while j < y {
        ops.push((None, Some(j)));
        j += 1;
    }
    ops
}

// ---------------------------------------------------------------------------------------------------------
// Arrays

fn subscripts(mut k: usize, shape: &[usize]) -> Vec<usize> {
    let mut out = Vec::with_capacity(shape.len());
    for &d in shape {
        out.push(k % d + 1);
        k /= d;
    }
    out
}

fn check_shape(la: usize, lb: usize, shape: &[usize]) -> Result<(), Error> {
    let mut total = 1usize;
    for &d in shape {
        total = total
            .checked_mul(d)
            .ok_or_else(|| Error::new(ErrorKind::Limit, 0, "the shape is too large"))?;
    }
    if la != total || lb != total {
        return Err(Error::new(
            ErrorKind::Mismatch,
            0,
            "the length of an array does not match the shape",
        ));
    }
    Ok(())
}

fn compare_arrays_with(
    a: &[f64],
    b: &[f64],
    shape: &[usize],
    opts: &Options,
    ulps: &dyn Fn(usize) -> Option<u64>,
) -> Result<Report, Error> {
    if opts.abs_tol.is_nan() || opts.rel_tol.is_nan() {
        return Err(Error::new(ErrorKind::BadNumber, 0, "a tolerance is NaN"));
    }
    check_shape(a.len(), b.len(), shape)?;
    let mut rep = Report::default();
    for k in 0..a.len() {
        let (x, y) = (a[k], b[k]);
        rep.compared += 1;
        let u = ulps(k);
        if let Some(u) = u {
            rep.max_ulps = rep.max_ulps.max(u);
        }
        let place = Place {
            index: k + 1,
            subscripts: subscripts(k, shape),
            ..Place::default()
        };
        rep.measure(x, y, &place);
        if agree(x, y, opts.abs_tol, opts.rel_tol, None, opts.nan_equal) {
            if x.to_bits() == y.to_bits() {
                rep.equal_bits += 1;
            } else {
                rep.within_tolerance += 1;
            }
        } else {
            rep.outside += 1;
            rep.push(Difference {
                kind: DiffKind::Number,
                place,
                a: format!("{x:?}"),
                b: format!("{y:?}"),
                ulps: u,
            });
        }
    }
    Ok(rep.finish())
}

/// Compares two arrays of `f64` with the same shape, in column-major order. Subscripts start at 1.
///
/// # Errors
/// `Mismatch` when a length differs from the product of the shape; `Limit` when that product overflows.
///
/// # Examples
/// ```
/// use ricemath_fortranio::compare::{compare_arrays, Options};
/// let r = compare_arrays(&[1.0, 2.0, 3.0, 4.0], &[1.0, 2.0, 3.0, 4.5], &[2, 2], &Options::default()).unwrap();
/// assert_eq!(r.differences[0].place.subscripts, vec![2, 2]);
/// ```
///
/// # Limits
/// `printed_digits` and the rules do not apply. Any length.
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: definition.
/// Method: docs/methods/compare.md#compare_arrays
/// ```
/// <!-- bibliography:end -->
pub fn compare_arrays(
    a: &[f64],
    b: &[f64],
    shape: &[usize],
    opts: &Options,
) -> Result<Report, Error> {
    compare_arrays_with(a, b, shape, opts, &|k| ulps64(a[k], b[k]))
}

/// Like [`compare_arrays`] for `f32`; the units in the last place are those of `f32`.
///
/// # Errors
/// As [`compare_arrays`].
///
/// # Examples
/// ```
/// use ricemath_fortranio::compare::{compare_arrays_f32, Options};
/// let r = compare_arrays_f32(&[1.0], &[1.0], &[1], &Options::default()).unwrap();
/// assert!(r.equal);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: same-as.
/// Same method as `compare_arrays`.
/// ```
/// <!-- bibliography:end -->
pub fn compare_arrays_f32(
    a: &[f32],
    b: &[f32],
    shape: &[usize],
    opts: &Options,
) -> Result<Report, Error> {
    let wa: Vec<f64> = a.iter().map(|&x| f64::from(x)).collect();
    let wb: Vec<f64> = b.iter().map(|&x| f64::from(x)).collect();
    compare_arrays_with(&wa, &wb, shape, opts, &|k| ulps32(a[k], b[k]))
}

#[rustfmt::skip]
#[path = "generated/compare.rs"]
mod forms;
pub use forms::*;
