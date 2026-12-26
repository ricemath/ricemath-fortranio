//! NAMELIST groups: parse, typed get, write and check against a schema.
//!
//! The parser has no type information. It keeps for each assignment the name, the subscripts and the raw values with
//! their positions; the `get_*` functions give typed values. Line and column numbers start at 1; a column counts bytes.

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
            Raw::Word(w) => parse_real_free(w).map_err(|e| Error::new(e.kind, v.offset + e.position, &e.reason)),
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
            Raw::Word(w) => parse_int(w).ok_or_else(|| bad(v, ErrorKind::BadNumber, "an integer is needed")),
            _ => Err(bad(v, ErrorKind::BadNumber, "an integer is needed")),
        }
    }
    fn number(&self) -> Option<f64> {
        #[allow(clippy::cast_precision_loss)]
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
            Raw::Word(w) => parse_logical(w).ok_or_else(|| bad(v, ErrorKind::BadLogical, "a logical is needed")),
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
        Scan { b: t.as_bytes(), t, i: 0, starts, dialect }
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
        let v = self.t[s..self.i].parse::<i64>().map_err(|_| Error::new(ErrorKind::Overflow, s, "bad subscript number"))?;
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
            let subs = if self.at(self.i) == b'(' { self.subs()? } else { Vec::new() };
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
                if w.len() >= 3 && w[..3].eq_ignore_ascii_case(b"end") && !is_ident(w.get(3).copied().unwrap_or(0)) {
                    Some(4)
                } else if self.at(self.i) == b'$' && !is_ident_start(self.at(self.i + 1)) {
                    Some(1)
                } else if self.at(self.i) == b'$' && self.dialect == Dialect::Standard {
                    None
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
                return Err(Error::new(ErrorKind::EndOfInput, start, "a text in quotes is not closed"));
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
        let close = self.b[start..].iter().position(|&c| c == b')').ok_or_else(|| self.err("a complex value is not closed"))?;
        let inner = &self.t[start + 1..start + close];
        let (a, b) = inner.split_once(',').ok_or_else(|| self.err("a complex value needs two parts"))?;
        self.i = start + close + 1;
        Ok(Raw::Complex(a.trim().to_string(), b.trim().to_string()))
    }
    fn value(&mut self) -> Result<RawValue, Error> {
        let start = self.i;
        let (line, column) = self.loc(start);
        let mk = |repeat: usize, raw: Raw| RawValue { repeat, raw, offset: start, line, column };
        let c = self.at(self.i);
        if c == b'\'' || c == b'"' {
            let t = self.quoted()?;
            return Ok(mk(1, Raw::Text(t)));
        }
        if c == b'(' {
            let r = self.complex()?;
            return Ok(mk(1, r));
        }
        while self.i < self.b.len() && !matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n' | b',' | b'/' | b'!' | b'=' | b'(' | b'\'' | b'"') {
            self.i += 1;
        }
        let word = &self.t[start..self.i];
        if word.is_empty() {
            return Err(self.err("a value is needed"));
        }
        if let Some((r, rest)) = word.split_once('*') {
            if !r.is_empty() && r.bytes().all(|c| c.is_ascii_digit()) {
                let n: usize = r.parse().ok().filter(|&n| (1..=1_000_000_000).contains(&n)).ok_or_else(|| Error::new(ErrorKind::Limit, start, "bad repeat count"))?;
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
            if self.i >= self.b.len() || self.is_end().is_some() || (self.at(self.i) == b'&' && self.dialect == Dialect::Standard) {
                break;
            }
            if self.at(self.i) == b',' {
                let (line, column) = self.loc(self.i);
                values.push(RawValue { repeat: 1, raw: Raw::Null, offset: self.i, line, column });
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
        Ok(Assignment { parts, values, offset, line, column })
    }
    fn group(&mut self) -> Result<Option<Group>, Error> {
        // Find the start.
        loop {
            if self.dialect == Dialect::Datcom {
                let at_line_start = self.i == 0 || self.b[self.i - 1] == b'\n';
                if at_line_start && !matches!(self.at(self.i), b' ' | b'$' | b'\n' | b'\r' | b'\t') {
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
        let name = self.ident().ok_or_else(|| self.err("a group name is needed"))?;
        let mut assignments = Vec::new();
        loop {
            self.skip();
            while self.at(self.i) == b',' {
                self.i += 1;
                self.skip();
            }
            if self.i >= self.b.len() {
                return Err(Error::new(ErrorKind::EndOfInput, self.i, "the group is not closed"));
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
        Ok(Some(Group { name, assignments, line }))
    }
}
