//! NAMELIST groups: parse, typed get, write and check against a schema.
//!
//! The parser has no type information. It keeps for each assignment the name, the subscripts and the raw values with
//! their positions; the `get_*` functions give typed values. Line and column numbers start at 1; a column counts bytes.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    clippy::format_push_string,
    reason = "numeric code with the names of the formulas; long match over the format codes; text is built by push; no extra allocation matters"
)]

use crate::number::parse_real_free;
use crate::value::{Error, ErrorKind};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

/// The form of the input and output text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dialect {
    /// `&name ... /`, and also `$name ... $end` and `&name ... &end`.
    #[default]
    Standard,
    /// DATCOM cards: `$NAME` starts a group, `$` ends it, a group can start on the line where another one ends,
    /// and a line that starts in column 1 with another character than `$` is a title card and is skipped.
    Datcom,
}

/// Options of [`Namelist::parse_with`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ParseOptions {
    /// The dialect.
    pub dialect: Dialect,
}

/// One subscript of a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub {
    /// One index: `a(3)`.
    Index(i64),
    /// A section `lower:upper:step`; each part can be missing.
    Range(Option<i64>, Option<i64>, Option<i64>),
}

/// A name with its subscripts: `s(2)` of `s(2)%y`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// The name in lower case.
    pub name: String,
    /// The subscripts; empty when there are none.
    pub subs: Vec<Sub>,
}

/// What a value looks like in the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Raw {
    /// A null value: nothing between two separators, or `n*`.
    Null,
    /// A word that is not in quotes: a number, a logical or a name.
    Word(String),
    /// A text in quotes, with the quotes removed and doubled quotes made single.
    Text(String),
    /// A complex value `(re,im)`; the two parts are the words.
    Complex(String, String),
}

/// One value of the right side, with its repeat count and its position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawValue {
    /// The repeat count (1 when there is none).
    pub repeat: usize,
    /// The value.
    pub raw: Raw,
    /// The byte offset in the text.
    pub offset: usize,
    /// The line.
    pub line: usize,
    /// The column.
    pub column: usize,
}

/// An assignment `name(subs)%part = values`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    /// The parts of the left side; one part when there is no component.
    pub parts: Vec<Part>,
    /// The values in the order of the text.
    pub values: Vec<RawValue>,
    /// The byte offset of the name.
    pub offset: usize,
    /// The line of the name.
    pub line: usize,
    /// The column of the name.
    pub column: usize,
}

/// A group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The name in lower case.
    pub name: String,
    /// The assignments in the order of the text.
    pub assignments: Vec<Assignment>,
    /// The line of the group start.
    pub line: usize,
}

/// The groups of a text, in order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Namelist {
    /// The groups; the same name can occur more than once.
    pub groups: Vec<Group>,
}

/// A type that a raw value can be read as.
pub trait NamelistValue: Clone {
    /// Reads the value; the error has the position of the value.
    ///
    /// # Errors
    /// The raw value does not have this type.
    fn from_raw(v: &RawValue) -> Result<Self, Error>;
    /// The number for the limits of a schema, when the type has one.
    fn number(&self) -> Option<f64> {
        None
    }
}

fn bad(v: &RawValue, kind: ErrorKind, reason: &str) -> Error {
    Error::new(kind, v.offset, reason)
}

impl NamelistValue for f64 {
    fn from_raw(v: &RawValue) -> Result<Self, Error> {
        match &v.raw {
            Raw::Word(w) => {
                parse_real_free(w).map_err(|e| Error::new(e.kind, v.offset + e.position, &e.reason))
            }
            _ => Err(bad(v, ErrorKind::BadNumber, "a real number is needed")),
        }
    }
    fn number(&self) -> Option<f64> {
        Some(*self)
    }
}

fn parse_int(w: &str) -> Option<i64> {
    let digits = w.strip_prefix(['+', '-']).unwrap_or(w);
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    w.parse::<i64>().ok()
}

impl NamelistValue for i64 {
    fn from_raw(v: &RawValue) -> Result<Self, Error> {
        match &v.raw {
            Raw::Word(w) => {
                parse_int(w).ok_or_else(|| bad(v, ErrorKind::BadNumber, "an integer is needed"))
            }
            _ => Err(bad(v, ErrorKind::BadNumber, "an integer is needed")),
        }
    }
    fn number(&self) -> Option<f64> {
        #[expect(
            clippy::cast_precision_loss,
            reason = "count or small value is exact in f64"
        )]
        Some(*self as f64)
    }
}

fn parse_logical(w: &str) -> Option<bool> {
    let lower = w.to_ascii_lowercase();
    match lower.trim_matches('.') {
        "t" | "true" => Some(true),
        "f" | "false" => Some(false),
        _ => None,
    }
}

impl NamelistValue for bool {
    fn from_raw(v: &RawValue) -> Result<Self, Error> {
        match &v.raw {
            Raw::Word(w) => {
                parse_logical(w).ok_or_else(|| bad(v, ErrorKind::BadLogical, "a logical is needed"))
            }
            _ => Err(bad(v, ErrorKind::BadLogical, "a logical is needed")),
        }
    }
}

impl NamelistValue for String {
    fn from_raw(v: &RawValue) -> Result<Self, Error> {
        match &v.raw {
            Raw::Word(w) | Raw::Text(w) => Ok(w.clone()),
            _ => Err(bad(v, ErrorKind::Mismatch, "a text is needed")),
        }
    }
}

impl NamelistValue for (f64, f64) {
    fn from_raw(v: &RawValue) -> Result<Self, Error> {
        match &v.raw {
            Raw::Complex(a, b) => {
                let re = parse_real_free(a).map_err(|e| Error::new(e.kind, v.offset, &e.reason))?;
                let im = parse_real_free(b).map_err(|e| Error::new(e.kind, v.offset, &e.reason))?;
                Ok((re, im))
            }
            _ => Err(bad(v, ErrorKind::BadNumber, "a complex value is needed")),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Parser

struct Scan<'a> {
    b: &'a [u8],
    t: &'a str,
    i: usize,
    starts: Vec<usize>,
    dialect: Dialect,
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}
fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

impl<'a> Scan<'a> {
    fn new(t: &'a str, dialect: Dialect) -> Self {
        let mut starts = vec![0];
        for (k, c) in t.bytes().enumerate() {
            if c == b'\n' {
                starts.push(k + 1);
            }
        }
        Scan {
            b: t.as_bytes(),
            t,
            i: 0,
            starts,
            dialect,
        }
    }
    fn at(&self, k: usize) -> u8 {
        self.b.get(k).copied().unwrap_or(0)
    }
    fn loc(&self, offset: usize) -> (usize, usize) {
        let line = self.starts.partition_point(|&s| s <= offset);
        (line, offset - self.starts[line - 1] + 1)
    }
    fn err(&self, reason: &str) -> Error {
        Error::new(ErrorKind::BadFormat, self.i, reason)
    }
    /// Skips blanks, line ends and comments.
    fn skip(&mut self) {
        while self.i < self.b.len() {
            match self.b[self.i] {
                b' ' | b'\t' | b'\r' | b'\n' => self.i += 1,
                b'!' => {
                    while self.i < self.b.len() && self.b[self.i] != b'\n' {
                        self.i += 1;
                    }
                }
                _ => break,
            }
        }
    }
    fn ident(&mut self) -> Option<String> {
        if !is_ident_start(self.at(self.i)) {
            return None;
        }
        let s = self.i;
        while is_ident(self.at(self.i)) {
            self.i += 1;
        }
        Some(self.t[s..self.i].to_ascii_lowercase())
    }
    fn int(&mut self) -> Result<Option<i64>, Error> {
        while matches!(self.at(self.i), b' ' | b'\t') {
            self.i += 1;
        }
        let s = self.i;
        if matches!(self.at(self.i), b'+' | b'-') {
            self.i += 1;
        }
        while self.at(self.i).is_ascii_digit() {
            self.i += 1;
        }
        if self.i == s {
            return Ok(None);
        }
        let v = self.t[s..self.i]
            .parse::<i64>()
            .map_err(|_| Error::new(ErrorKind::Overflow, s, "bad subscript number"))?;
        while matches!(self.at(self.i), b' ' | b'\t') {
            self.i += 1;
        }
        Ok(Some(v))
    }
    fn subs(&mut self) -> Result<Vec<Sub>, Error> {
        let mut out = Vec::new();
        self.i += 1; // (
        loop {
            let a = self.int()?;
            if self.at(self.i) == b':' {
                self.i += 1;
                let b = self.int()?;
                let mut c = None;
                if self.at(self.i) == b':' {
                    self.i += 1;
                    c = self.int()?;
                }
                out.push(Sub::Range(a, b, c));
            } else if let Some(v) = a {
                out.push(Sub::Index(v));
            } else {
                return Err(self.err("a subscript is needed"));
            }
            match self.at(self.i) {
                b',' => self.i += 1,
                b')' => {
                    self.i += 1;
                    return Ok(out);
                }
                _ => return Err(self.err("`,` or `)` is needed in the subscripts")),
            }
            if out.len() > 7 {
                return Err(self.err("more than 7 subscripts"));
            }
        }
    }
    fn target(&mut self) -> Result<Vec<Part>, Error> {
        let mut parts = Vec::new();
        loop {
            let name = self.ident().ok_or_else(|| self.err("a name is needed"))?;
            let subs = if self.at(self.i) == b'(' {
                self.subs()?
            } else {
                Vec::new()
            };
            parts.push(Part { name, subs });
            if self.at(self.i) == b'%' {
                self.i += 1;
            } else {
                return Ok(parts);
            }
            if parts.len() > 16 {
                return Err(self.err("too many components"));
            }
        }
    }
    /// True when the text at the position is a name followed by `=` (a new assignment).
    fn is_new_name(&self) -> bool {
        let mut k = self.i;
        if !is_ident_start(self.at(k)) {
            return false;
        }
        loop {
            while is_ident(self.at(k)) {
                k += 1;
            }
            while self.at(k).is_ascii_whitespace() {
                k += 1;
            }
            if self.at(k) == b'(' {
                while k < self.b.len() && self.b[k] != b')' {
                    k += 1;
                }
                k += 1;
                while self.at(k).is_ascii_whitespace() {
                    k += 1;
                }
            }
            match self.at(k) {
                b'=' => return true,
                b'%' => {
                    k += 1;
                    while self.at(k).is_ascii_whitespace() {
                        k += 1;
                    }
                    if !is_ident_start(self.at(k)) {
                        return false;
                    }
                }
                _ => return false,
            }
        }
    }
    fn is_end(&self) -> Option<usize> {
        match self.at(self.i) {
            b'/' => Some(1),
            b'$' | b'&' => {
                let w = &self.b[(self.i + 1).min(self.b.len())..];
                if w.len() >= 3
                    && w[..3].eq_ignore_ascii_case(b"end")
                    && !is_ident(w.get(3).copied().unwrap_or(0))
                {
                    Some(4)
                } else if self.at(self.i) == b'$' && !is_ident_start(self.at(self.i + 1)) {
                    Some(1)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
    fn quoted(&mut self) -> Result<String, Error> {
        let q = self.b[self.i];
        let start = self.i;
        self.i += 1;
        let mut out = Vec::new();
        loop {
            if self.i >= self.b.len() {
                return Err(Error::new(
                    ErrorKind::EndOfInput,
                    start,
                    "a text in quotes is not closed",
                ));
            }
            let c = self.b[self.i];
            self.i += 1;
            if c == q {
                if self.at(self.i) == q {
                    out.push(q);
                    self.i += 1;
                } else {
                    return Ok(String::from_utf8_lossy(&out).into_owned());
                }
            } else {
                out.push(c);
            }
        }
    }
    fn complex(&mut self) -> Result<Raw, Error> {
        let start = self.i;
        let close = self.b[start..]
            .iter()
            .position(|&c| c == b')')
            .ok_or_else(|| self.err("a complex value is not closed"))?;
        let inner = &self.t[start + 1..start + close];
        let (a, b) = inner
            .split_once(',')
            .ok_or_else(|| self.err("a complex value needs two parts"))?;
        self.i = start + close + 1;
        Ok(Raw::Complex(a.trim().to_string(), b.trim().to_string()))
    }
    fn value(&mut self) -> Result<RawValue, Error> {
        let start = self.i;
        let (line, column) = self.loc(start);
        let mk = |repeat: usize, raw: Raw| RawValue {
            repeat,
            raw,
            offset: start,
            line,
            column,
        };
        let c = self.at(self.i);
        if c == b'\'' || c == b'"' {
            let t = self.quoted()?;
            return Ok(mk(1, Raw::Text(t)));
        }
        if c == b'(' {
            let r = self.complex()?;
            return Ok(mk(1, r));
        }
        while self.i < self.b.len()
            && !matches!(
                self.b[self.i],
                b' ' | b'\t'
                    | b'\r'
                    | b'\n'
                    | b','
                    | b'/'
                    | b'!'
                    | b'='
                    | b'('
                    | b'$'
                    | b'\''
                    | b'"'
            )
        {
            self.i += 1;
        }
        let word = &self.t[start..self.i];
        if word.is_empty() {
            return Err(self.err("a value is needed"));
        }
        if let Some((r, rest)) = word.split_once('*') {
            if !r.is_empty() && r.bytes().all(|c| c.is_ascii_digit()) {
                let n: usize = r
                    .parse()
                    .ok()
                    .filter(|&n| (1..=1_000_000_000).contains(&n))
                    .ok_or_else(|| Error::new(ErrorKind::Limit, start, "bad repeat count"))?;
                if !rest.is_empty() {
                    return Ok(mk(n, Raw::Word(rest.to_string())));
                }
                let d = self.at(self.i);
                if d == b'\'' || d == b'"' {
                    let t = self.quoted()?;
                    return Ok(mk(n, Raw::Text(t)));
                }
                if d == b'(' {
                    let r = self.complex()?;
                    return Ok(mk(n, r));
                }
                return Ok(mk(n, Raw::Null));
            }
        }
        Ok(mk(1, Raw::Word(word.to_string())))
    }
    fn assignment(&mut self) -> Result<Assignment, Error> {
        let offset = self.i;
        let (line, column) = self.loc(offset);
        let parts = self.target()?;
        self.skip();
        if self.at(self.i) != b'=' {
            return Err(self.err("`=` is needed after the name"));
        }
        self.i += 1;
        let mut values = Vec::new();
        loop {
            self.skip();
            if self.i >= self.b.len()
                || self.is_end().is_some()
                || (self.at(self.i) == b'&' && self.dialect == Dialect::Standard)
            {
                break;
            }
            if self.at(self.i) == b',' {
                let (line, column) = self.loc(self.i);
                values.push(RawValue {
                    repeat: 1,
                    raw: Raw::Null,
                    offset: self.i,
                    line,
                    column,
                });
                self.i += 1;
                continue;
            }
            if self.is_new_name() {
                break;
            }
            let v = self.value()?;
            values.push(v);
            self.skip();
            if self.at(self.i) == b',' {
                self.i += 1;
            }
        }
        Ok(Assignment {
            parts,
            values,
            offset,
            line,
            column,
        })
    }
    fn group(&mut self) -> Result<Option<Group>, Error> {
        // Find the start.
        loop {
            if self.i >= self.b.len() {
                return Ok(None);
            }
            if self.dialect == Dialect::Datcom {
                let at_line_start = self.i == 0 || self.b[self.i - 1] == b'\n';
                if at_line_start && !matches!(self.at(self.i), b' ' | b'$' | b'\n' | b'\r' | b'\t')
                {
                    while self.i < self.b.len() && self.b[self.i] != b'\n' {
                        self.i += 1;
                    }
                    continue;
                }
            }
            if self.i >= self.b.len() {
                return Ok(None);
            }
            let c = self.b[self.i];
            if (c == b'&' || c == b'$') && is_ident_start(self.at(self.i + 1)) {
                break;
            }
            self.i += 1;
        }
        let (line, _) = self.loc(self.i);
        self.i += 1;
        let name = self
            .ident()
            .ok_or_else(|| self.err("a group name is needed"))?;
        let mut assignments = Vec::new();
        loop {
            self.skip();
            while self.at(self.i) == b',' {
                self.i += 1;
                self.skip();
            }
            if self.i >= self.b.len() {
                return Err(Error::new(
                    ErrorKind::EndOfInput,
                    self.i,
                    "the group is not closed",
                ));
            }
            if let Some(n) = self.is_end() {
                self.i += n;
                break;
            }
            if self.dialect == Dialect::Datcom && self.at(self.i) == b'$' {
                break; // the next group starts here: the group is closed
            }
            assignments.push(self.assignment()?);
        }
        Ok(Some(Group {
            name,
            assignments,
            line,
        }))
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Getting typed values

fn key(parts: &[Part]) -> String {
    let names: Vec<&str> = parts.iter().map(|p| p.name.as_str()).collect();
    names.join("%")
}

fn parse_name(name: &str) -> Result<Vec<Part>, Error> {
    let mut s = Scan::new(name, Dialect::Standard);
    let parts = s.target()?;
    if s.i != name.len() {
        return Err(s.err("the name has extra text"));
    }
    Ok(parts)
}

/// The flat positions (column-major) that an assignment writes, in order.
fn targets(subs: &[Sub], shape: &[usize], lower: &[i64]) -> Result<Vec<usize>, &'static str> {
    let rank = shape.len();
    let mut total: usize = 1;
    for &n in shape {
        total = total
            .checked_mul(n)
            .filter(|&t| t <= 1 << 24)
            .ok_or("the array is too large")?;
    }
    if !lower.is_empty() && lower.len() != rank {
        return Err("the lower bounds do not fit the shape");
    }
    if subs.is_empty() {
        return Ok((0..total).collect());
    }
    if subs.len() != rank {
        return Err("the number of subscripts is not the rank of the array");
    }
    let lo = |k: usize| if lower.is_empty() { 1 } else { lower[k] };
    let mut stride = vec![1usize; rank];
    for k in 1..rank {
        stride[k] = stride[k - 1] * shape[k - 1];
    }
    let off = |k: usize, i: i64| -> Result<usize, &'static str> {
        let o = i.checked_sub(lo(k)).ok_or("subscript out of range")?;
        usize::try_from(o)
            .ok()
            .filter(|&o| o < shape[k])
            .ok_or("subscript out of range")
    };
    if subs.iter().all(|s| matches!(s, Sub::Index(_))) {
        let mut start = 0;
        for (k, s) in subs.iter().enumerate() {
            if let Sub::Index(i) = s {
                start += off(k, *i)? * stride[k];
            }
        }
        return Ok((start..total).collect());
    }
    let mut lists: Vec<Vec<usize>> = Vec::new();
    for (k, s) in subs.iter().enumerate() {
        let mut l = Vec::new();
        match *s {
            Sub::Index(i) => l.push(off(k, i)?),
            Sub::Range(a, b, c) => {
                let step = c.unwrap_or(1);
                if step == 0 {
                    return Err("the step of a section is 0");
                }
                let a = a.unwrap_or_else(|| lo(k));
                let n = i64::try_from(shape[k]).map_err(|_| "the array is too large")?;
                let b = b.unwrap_or_else(|| lo(k) + n - 1);
                let mut i = a;
                while (step > 0 && i <= b) || (step < 0 && i >= b) {
                    l.push(off(k, i)?);
                    i = i.checked_add(step).ok_or("subscript out of range")?;
                }
            }
        }
        lists.push(l);
    }
    let mut out = Vec::new();
    let mut idx = vec![0usize; rank];
    if lists.iter().any(Vec::is_empty) {
        return Ok(out);
    }
    loop {
        out.push((0..rank).map(|k| lists[k][idx[k]] * stride[k]).sum());
        let mut k = 0;
        while k < rank {
            idx[k] += 1;
            if idx[k] < lists[k].len() {
                break;
            }
            idx[k] = 0;
            k += 1;
        }
        if k == rank {
            return Ok(out);
        }
    }
}

impl Namelist {
    /// Reads the groups of a text in the standard dialect.
    ///
    /// Text outside the groups is ignored. Names have no case. `! comments` run to the end of the line. Values
    /// follow the rules of list-directed input: repeat counts `3*1`, null values, text in quotes, logicals, complex.
    /// A later assignment goes over an earlier one when values are read with the `get_*` functions.
    ///
    /// # Errors
    /// `BadFormat`, `Overflow`, `Limit` or `EndOfInput` with the byte offset of the problem.
    ///
    /// # Limits
    /// At most 7 subscripts and 16 components for a name; a repeat count up to 1e9 (it is not expanded).
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::Namelist;
    /// let n = Namelist::parse("&Run a = 1, 2*3 /").unwrap();
    /// assert_eq!(n.get_array::<i64>("a", &[3], 0).unwrap(), [1, 3, 3]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn parse(text: &str) -> Result<Namelist, Error> {
        Namelist::parse_with(text, &ParseOptions::default())
    }

    /// Reads the groups of a text with options (the dialect).
    ///
    /// # Errors
    /// As [`Namelist::parse`].
    ///
    /// # Limits
    /// As [`Namelist::parse`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::{Dialect, Namelist, ParseOptions};
    /// let o = ParseOptions { dialect: Dialect::Datcom };
    /// let n = Namelist::parse_with(" $A X=1. $ $B Y=2. $\n", &o).unwrap();
    /// assert_eq!(n.groups.len(), 2);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn parse_with(text: &str, options: &ParseOptions) -> Result<Namelist, Error> {
        let mut s = Scan::new(text, options.dialect);
        let mut groups = Vec::new();
        while let Some(g) = s.group()? {
            groups.push(g);
        }
        Ok(Namelist { groups })
    }

    /// A copy that has only the groups with this name (no case).
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::Namelist;
    /// let n = Namelist::parse("&a x=1 / &b x=2 /").unwrap();
    /// assert_eq!(n.select("B").get_int("x", 0).unwrap(), 2);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn select(&self, group: &str) -> Namelist {
        let g = group.to_ascii_lowercase();
        Namelist {
            groups: self
                .groups
                .iter()
                .filter(|x| x.name == g)
                .cloned()
                .collect(),
        }
    }

    fn all(&self) -> impl Iterator<Item = &Assignment> {
        self.groups.iter().flat_map(|g| g.assignments.iter())
    }

    fn scalar<T: NamelistValue>(&self, name: &str, default: T) -> Result<T, Error> {
        let want = parse_name(name)?;
        let mut out = default;
        for a in self.all().filter(|a| a.parts == want) {
            if let Some(v) = a.values.first() {
                if v.raw != Raw::Null {
                    out = T::from_raw(v)?;
                }
            }
        }
        Ok(out)
    }

    /// The last value assigned to `name` as a real, or `default` when there is none. The name can have subscripts
    /// and components: `"a(3)"`, `"s(2)%y"`; it must be the same as in the text.
    ///
    /// # Errors
    /// `BadFormat` for a bad name; `BadNumber` with the offset of the value when it is not a real.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::Namelist;
    /// let n = Namelist::parse("&g x=1.5d0 /").unwrap();
    /// assert_eq!(n.get_real("X", 0.0).unwrap(), 1.5);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn get_real(&self, name: &str, default: f64) -> Result<f64, Error> {
        self.scalar(name, default)
    }

    /// As [`Namelist::get_real`], for an integer.
    ///
    /// # Errors
    /// `BadNumber` when the value is not an integer.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::Namelist;
    /// assert_eq!(Namelist::parse("&g n=7 /").unwrap().get_int("n", 0).unwrap(), 7);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn get_int(&self, name: &str, default: i64) -> Result<i64, Error> {
        self.scalar(name, default)
    }

    /// As [`Namelist::get_real`], for a logical (`T`, `.true.`, `f`, `.F.`).
    ///
    /// # Errors
    /// `BadLogical` when the value is not a logical.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::Namelist;
    /// assert!(Namelist::parse("&g l=.true. /").unwrap().get_logical("l", false).unwrap());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn get_logical(&self, name: &str, default: bool) -> Result<bool, Error> {
        self.scalar(name, default)
    }

    /// As [`Namelist::get_real`], for a text (a word with no quotes is a text too).
    ///
    /// # Errors
    /// `Mismatch` when the value is complex.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::Namelist;
    /// assert_eq!(Namelist::parse("&g c='it''s' /").unwrap().get_text("c", "").unwrap(), "it's");
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn get_text(&self, name: &str, default: &str) -> Result<String, Error> {
        self.scalar(name, default.to_string())
    }

    /// As [`Namelist::get_real`], for a complex value.
    ///
    /// # Errors
    /// `BadNumber` when the value is not complex.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::Namelist;
    /// assert_eq!(Namelist::parse("&g z=(1,2) /").unwrap().get_complex("z", (0.0, 0.0)).unwrap(), (1.0, 2.0));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn get_complex(&self, name: &str, default: (f64, f64)) -> Result<(f64, f64), Error> {
        self.scalar(name, default)
    }

    /// An array in column-major order, with all lower bounds 1. Every element starts as `default`; the
    /// assignments to the name are applied in the order of the text, so a later one goes over an earlier one.
    /// Null values leave the element as it is.
    ///
    /// # Errors
    /// `Limit` with the offset of the value for a subscript out of range or too many values; the errors of the
    /// type for a value of another type.
    ///
    /// # Limits
    /// At most 2^24 elements. Component names such as `"s%x"` are allowed when only the last part has subscripts.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::Namelist;
    /// let n = Namelist::parse("&g m(:,2)=1,2 m(1,1)=9 /").unwrap();
    /// assert_eq!(n.get_array::<i64>("m", &[2, 2], 0).unwrap(), [9, 0, 1, 2]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn get_array<T: NamelistValue>(
        &self,
        name: &str,
        shape: &[usize],
        default: T,
    ) -> Result<Vec<T>, Error> {
        self.get_array_from(name, shape, &[], default)
    }

    /// As [`Namelist::get_array`], with the lower bound of each dimension (an empty slice means 1).
    ///
    /// # Errors
    /// As [`Namelist::get_array`]; `Limit` when `lower` has another length than `shape`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::Namelist;
    /// let n = Namelist::parse("&g a(0)=5 /").unwrap();
    /// assert_eq!(n.get_array_from::<f64>("a", &[3], &[0], 0.0).unwrap(), [5.0, 0.0, 0.0]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn get_array_from<T: NamelistValue>(
        &self,
        name: &str,
        shape: &[usize],
        lower: &[i64],
        default: T,
    ) -> Result<Vec<T>, Error> {
        let want = key(&parse_name(name)?);
        let total = shape
            .iter()
            .try_fold(1usize, |t, &n| t.checked_mul(n))
            .filter(|&t| t <= 1 << 24);
        let mut out =
            vec![
                default;
                total.ok_or_else(|| Error::new(ErrorKind::Limit, 0, "the array is too large"))?
            ];
        for a in self.all().filter(|a| key(&a.parts) == want) {
            let Some((last, front)) = a.parts.split_last() else {
                continue;
            };
            if front.iter().any(|p| !p.subs.is_empty()) {
                continue;
            }
            let pos = targets(&last.subs, shape, lower)
                .map_err(|r| Error::new(ErrorKind::Limit, a.offset, r))?;
            let mut p: usize = 0;
            for v in &a.values {
                if p.saturating_add(v.repeat) > pos.len() {
                    return Err(Error::new(
                        ErrorKind::Limit,
                        v.offset,
                        "too many values for the array",
                    ));
                }
                if v.raw == Raw::Null {
                    p += v.repeat;
                    continue;
                }
                let x = T::from_raw(v)?;
                for _ in 0..v.repeat {
                    out[pos[p]] = x.clone();
                    p += 1;
                }
            }
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Writing

/// The form of the output of [`Namelist::write`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Form {
    /// As gfortran writes a NAMELIST: `&G`, ` X=  1.5000000000000000     ,`, `3*1          ,`, upper case.
    Gfortran,
    /// For people: `&name`, `  x = 1.5, 2*3`, the values as they were read. It reads back to the same values.
    #[default]
    Plain,
}

/// Options of [`Namelist::write`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WriteOptions {
    /// The form of the values.
    pub form: Form,
    /// The dialect of the group start and end: `&name ... /` or ` $NAME ... $`.
    pub dialect: Dialect,
}

#[derive(Debug, Clone, PartialEq)]
enum Item {
    Null,
    Int(i64),
    Real(f64),
    Logical(bool),
    Text(String),
    Complex(f64, f64),
}

fn real_text(x: f64) -> String {
    use crate::list::write_list;
    use crate::value::ValueRef;
    write_list(&[ValueRef::Real8(x)], 0)
        .first()
        .map_or_else(String::new, |s| s.trim().to_string())
}

fn classify(raw: &Raw) -> Item {
    match raw {
        Raw::Null => Item::Null,
        Raw::Text(t) => Item::Text(t.clone()),
        Raw::Complex(a, b) => match (parse_real_free(a), parse_real_free(b)) {
            (Ok(x), Ok(y)) => Item::Complex(x, y),
            _ => Item::Text(format!("({a},{b})")),
        },
        Raw::Word(w) => {
            if let Some(i) = parse_int(w) {
                Item::Int(i)
            } else if let Some(l) = parse_logical(w) {
                Item::Logical(l)
            } else if let Ok(x) = parse_real_free(w) {
                Item::Real(x)
            } else {
                Item::Text(w.clone())
            }
        }
    }
}

fn gfortran_item(it: &Item, count: usize) -> String {
    let (body, wide) = match it {
        Item::Null => (String::new(), 0),
        Item::Int(i) => (i.to_string(), 11),
        Item::Real(x) => (real_text(*x), 25),
        Item::Logical(l) => (String::from(if *l { "T" } else { "F" }), 0),
        Item::Text(t) => (format!("\"{}\"", t.replace('"', "\"\"")), 0),
        Item::Complex(a, b) => (format!("({},{})", real_text(*a), real_text(*b)), 0),
    };
    if count > 1 {
        return format!(" {count}*{body:<wide$}");
    }
    match it {
        Item::Real(x) => {
            use crate::list::write_list;
            use crate::value::ValueRef;
            let line = write_list(&[ValueRef::Real8(*x)], 0)
                .into_iter()
                .next()
                .unwrap_or_default();
            line.get(1..).unwrap_or("").to_string()
        }
        _ => format!("{body:<wide$}"),
    }
}

fn name_text(parts: &[Part], upper: bool) -> String {
    let mut s = String::new();
    for (k, p) in parts.iter().enumerate() {
        if k > 0 {
            s.push('%');
        }
        s.push_str(&p.name);
        if !p.subs.is_empty() {
            s.push('(');
            for (j, sub) in p.subs.iter().enumerate() {
                if j > 0 {
                    s.push(',');
                }
                let num = |o: Option<i64>| o.map_or_else(String::new, |v| v.to_string());
                match *sub {
                    Sub::Index(i) => s.push_str(&i.to_string()),
                    Sub::Range(a, b, None) => s.push_str(&format!("{}:{}", num(a), num(b))),
                    Sub::Range(a, b, c) => s.push_str(&format!("{}:{}:{}", num(a), num(b), num(c))),
                }
            }
            s.push(')');
        }
    }
    if upper { s.to_ascii_uppercase() } else { s }
}

fn plain_value(v: &RawValue) -> String {
    let body = match &v.raw {
        Raw::Null => String::from(if v.repeat == 1 { "1*" } else { "*" }),
        Raw::Word(w) => w.clone(),
        Raw::Text(t) => format!("'{}'", t.replace('\'', "''")),
        Raw::Complex(a, b) => format!("({a},{b})"),
    };
    match (&v.raw, v.repeat) {
        (Raw::Null, 1) => body,
        (Raw::Null, n) => format!("{n}*"),
        (_, 1) => body,
        (_, n) => format!("{n}*{body}"),
    }
}

impl Namelist {
    /// Writes the groups.
    ///
    /// In the gfortran form each assignment is one line (long arrays are not broken into lines), the names are
    /// in upper case, equal values that follow each other are written as `n*value`, and the type of a value is taken
    /// from its text: only digits is an integer, `T` or `.false.` is a logical, other numbers are reals of 8 bytes.
    /// In the plain form the values stay as they were read, so reading the output gives the same values.
    ///
    /// # Errors
    /// None.
    ///
    /// # Limits
    /// The work is linear in the size of the groups; repeat counts are not expanded.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::{Form, Namelist, WriteOptions};
    /// let n = Namelist::parse("&g n=3 j=1,1,1 /").unwrap();
    /// let o = WriteOptions { form: Form::Gfortran, ..WriteOptions::default() };
    /// assert_eq!(n.write(&o), "&G\n N=3          ,\n J= 3*1          ,\n /\n");
    /// assert_eq!(n.write(&WriteOptions::default()), "&g\n  n = 3\n  j = 1, 1, 1\n/\n");
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn write(&self, options: &WriteOptions) -> String {
        let gf = options.form == Form::Gfortran;
        let datcom = options.dialect == Dialect::Datcom;
        let mut out = String::new();
        for g in &self.groups {
            let gname = if gf || datcom {
                g.name.to_ascii_uppercase()
            } else {
                g.name.clone()
            };
            out.push_str(if datcom { " $" } else { "&" });
            out.push_str(&gname);
            out.push('\n');
            for a in &g.assignments {
                let name = name_text(&a.parts, gf || datcom);
                if gf || datcom {
                    out.push_str(&format!(" {name}="));
                } else {
                    out.push_str(&format!("  {name} = "));
                }
                if gf {
                    let mut runs: Vec<(Item, usize)> = Vec::new();
                    for v in &a.values {
                        let it = classify(&v.raw);
                        match runs.last_mut() {
                            Some((last, n)) if *last == it => *n = n.saturating_add(v.repeat),
                            _ => runs.push((it, v.repeat)),
                        }
                    }
                    for (it, n) in &runs {
                        out.push_str(&gfortran_item(it, *n));
                        out.push(',');
                    }
                } else {
                    let parts: Vec<String> = a.values.iter().map(plain_value).collect();
                    out.push_str(&parts.join(", "));
                    if datcom {
                        out.push(',');
                    }
                }
                out.push('\n');
            }
            out.push_str(if datcom {
                " $\n"
            } else if gf {
                " /\n"
            } else {
                "/\n"
            });
        }
        out
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Checking

/// The type of a variable in a [`Schema`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    /// A real.
    Real,
    /// An integer.
    Int,
    /// A logical.
    Logical,
    /// A text.
    Text,
    /// A complex value.
    Complex,
}

/// One known variable.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The name in lower case; a component is `s%x`. A subscript is not part of it.
    pub name: String,
    /// The type.
    pub ty: Type,
    /// The extent of each dimension; empty for a scalar.
    pub shape: Vec<usize>,
    /// The smallest allowed value.
    pub min: Option<f64>,
    /// The largest allowed value.
    pub max: Option<f64>,
    /// The unit, for the messages.
    pub unit: String,
}

/// The list of known names.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Schema {
    /// The entries.
    pub entries: Vec<Entry>,
}

/// What a finding of [`Namelist::check`] says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingKind {
    /// The name is not in the schema.
    UnknownName,
    /// A value has another type.
    WrongType,
    /// More values than the variable holds, or a bad subscript.
    TooManyValues,
    /// A value is outside of the limits.
    OutOfRange,
}

/// One problem found by [`Namelist::check`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The kind.
    pub kind: FindingKind,
    /// The line.
    pub line: usize,
    /// The column.
    pub column: usize,
    /// The byte offset.
    pub offset: usize,
    /// The message.
    pub message: String,
    /// For an unknown name: the nearest known name.
    pub nearest: Option<String>,
}

fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != cb)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

impl Namelist {
    /// Checks the assignments against a schema and reports all problems in one list, in the order of the text:
    /// unknown names (with the nearest known name), wrong types, too many values and values outside of the limits.
    ///
    /// # Errors
    /// None: problems are the result.
    ///
    /// # Limits
    /// The distance to the nearest name is the edit distance; a name is compared with every entry. At most
    /// 2^24 elements for each entry.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::namelist::{Entry, Namelist, Schema, Type};
    /// let s = Schema { entries: vec![Entry { name: "mach".into(), ty: Type::Real, shape: vec![], min: None, max: None, unit: String::new() }] };
    /// let f = Namelist::parse("&g\n  mahc = 1 /").unwrap().check(&s);
    /// assert_eq!((f[0].line, f[0].column, f[0].nearest.as_deref()), (2, 3, Some("mach")));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/namelist.md#namelist-functions
    /// Note: The rules are read from the output of tests/oracle/namelist.f90 and tests/oracle/namelist_write.f90 (gfortran 15.2); no library source was read.
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn check(&self, schema: &Schema) -> Vec<Finding> {
        let mut out = Vec::new();
        for a in self.all() {
            let k = key(&a.parts);
            let at = |kind, offset, line, column, message: String, nearest| Finding {
                kind,
                line,
                column,
                offset,
                message,
                nearest,
            };
            let Some(e) = schema.entries.iter().find(|e| e.name == k) else {
                let near = schema
                    .entries
                    .iter()
                    .min_by_key(|e| distance(&e.name, &k))
                    .map(|e| e.name.clone());
                let msg = match &near {
                    Some(n) => format!("unknown name `{k}`; nearest known name is `{n}`"),
                    None => format!("unknown name `{k}`"),
                };
                out.push(at(
                    FindingKind::UnknownName,
                    a.offset,
                    a.line,
                    a.column,
                    msg,
                    near,
                ));
                continue;
            };
            let subs = a.parts.last().map_or(&[][..], |p| &p.subs[..]);
            let room = match targets(subs, &e.shape, &[]) {
                Ok(p) => p.len(),
                Err(r) => {
                    out.push(at(
                        FindingKind::TooManyValues,
                        a.offset,
                        a.line,
                        a.column,
                        format!("`{k}`: {r}"),
                        None,
                    ));
                    continue;
                }
            };
            let mut used = 0usize;
            for v in &a.values {
                used = used.saturating_add(v.repeat);
                if used > room {
                    let m = format!("too many values for `{k}`: it holds {room}");
                    out.push(at(
                        FindingKind::TooManyValues,
                        v.offset,
                        v.line,
                        v.column,
                        m,
                        None,
                    ));
                    break;
                }
                if v.raw == Raw::Null {
                    continue;
                }
                let (ok, number) = match e.ty {
                    Type::Real => f64::from_raw(v).map_or((false, None), |x| (true, x.number())),
                    Type::Int => i64::from_raw(v).map_or((false, None), |x| (true, x.number())),
                    Type::Logical => (bool::from_raw(v).is_ok(), None),
                    Type::Text => (String::from_raw(v).is_ok(), None),
                    Type::Complex => (<(f64, f64)>::from_raw(v).is_ok(), None),
                };
                if !ok {
                    let m = format!("wrong type for `{k}`: {:?} needed", e.ty);
                    out.push(at(
                        FindingKind::WrongType,
                        v.offset,
                        v.line,
                        v.column,
                        m,
                        None,
                    ));
                } else if let Some(x) = number {
                    if e.min.is_some_and(|m| x < m) || e.max.is_some_and(|m| x > m) {
                        let m = format!(
                            "`{k}` = {x} is outside of the limits {:?} to {:?} {}",
                            e.min, e.max, e.unit
                        );
                        out.push(at(
                            FindingKind::OutOfRange,
                            v.offset,
                            v.line,
                            v.column,
                            m,
                            None,
                        ));
                    }
                }
            }
        }
        out.sort_by_key(|f| f.offset);
        out
    }
}
