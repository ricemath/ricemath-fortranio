//! The parser for FORMAT specifications, and their normal form.
//!
//! Rules are in `spec/format.md`. Limits: at most 8 nested groups, every number (repeat count, width, digits,
//! shift) at most 100000.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(
    clippy::too_many_lines,
    clippy::unused_self,
    missing_docs,
    reason = "long match over the format codes; method keeps the shape of its siblings; internal parser items"
)]

use crate::value::{Error, ErrorKind};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// The largest number that the parser accepts (repeat count, width, digit count, shift).
pub const MAX_NUMBER: u32 = 100_000;
/// The largest nesting of groups inside the outer list.
pub const MAX_DEPTH: usize = 8;

/// An edit descriptor or a control item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// `I`, `B`, `O` or `Z` (`letter`) with width and optional minimum digits.
    Int {
        letter: char,
        w: u32,
        m: Option<u32>,
    },
    /// `F`, `E`, `D`, `G`, with `mode` one of `""`, `"N"`, `"S"`, `"X"` for E (EN, ES, EX): `letter` is
    /// `F`, `E`, `D` or `G`; `mode` is empty except for `EN`, `ES`, `EX`. `e` is the exponent width of `Ew.dEe`.
    Real {
        letter: char,
        mode: Option<char>,
        w: u32,
        d: u32,
        e: Option<u32>,
    },
    /// `G0` or `G0.d`.
    G0 { d: Option<u32> },
    /// `L w`.
    Logical { w: u32 },
    /// `A` or `A w`.
    Char { w: Option<u32> },
    /// Text in quotes, or `nH` text.
    Text(String),
    /// `nX`.
    X(u32),
    /// `T n`.
    T(u32),
    /// `TL n`.
    TL(u32),
    /// `TR n`.
    TR(u32),
    /// `/`.
    Slash,
    /// `:`.
    Colon,
    /// `S`, `SP` or `SS`: the letters `'S'`, `'P'`, `'S'` of the second letter, as `"S"`, `"SP"`, `"SS"`.
    Sign(&'static str),
    /// `kP`.
    Scale(i32),
    /// `BN` or `BZ` (`"BN"`, `"BZ"`).
    Blank(&'static str),
    /// `DC` or `DP`.
    Decimal(&'static str),
    /// `RU`, `RD`, `RZ`, `RN`, `RC`, `RP`.
    Round(&'static str),
    /// A group `( ... )`.
    Group(Vec<Node>),
    /// The unlimited group `*( ... )`.
    Unlimited(Vec<Node>),
}

/// An item with its repeat count (1 when none is written).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// The repeat count, from 1 to 100000.
    pub repeat: u32,
    /// The item.
    pub item: Item,
}

/// A parsed FORMAT: the list of its items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Format {
    /// The items of the outer list.
    pub items: Vec<Node>,
}

struct P<'a> {
    b: &'a [u8],
    pos: usize,
}

fn upper(c: u8) -> u8 {
    c.to_ascii_uppercase()
}

impl P<'_> {
    fn error(&self, kind: ErrorKind, pos: usize, reason: &str) -> Error {
        Error::new(kind, pos, reason)
    }
    fn bad<T>(&self, reason: &str) -> Result<T, Error> {
        Err(self.error(ErrorKind::BadFormat, self.pos, reason))
    }
    fn skip(&mut self) {
        while self.pos < self.b.len() && matches!(self.b[self.pos], b' ' | b'\t') {
            self.pos += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.skip();
        self.b.get(self.pos).map(|&c| upper(c))
    }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn number(&mut self, what: &str) -> Result<u32, Error> {
        self.skip();
        let start = self.pos;
        let mut v: u32 = 0;
        while self.pos < self.b.len() {
            let c = self.b[self.pos];
            if c.is_ascii_digit() {
                v = v.saturating_mul(10).saturating_add(u32::from(c - b'0'));
                self.pos += 1;
            } else if c == b' ' || c == b'\t' {
                // blanks inside a number are not significant
                self.pos += 1;
            } else {
                break;
            }
        }
        // blanks after the digits are not part of the number
        if self.pos == start || !self.b[start..self.pos].iter().any(u8::is_ascii_digit) {
            return Err(self.error(
                ErrorKind::BadFormat,
                start,
                &alloc::format!("missing {what}"),
            ));
        }
        if v > MAX_NUMBER {
            return Err(self.error(
                ErrorKind::Limit,
                start,
                &alloc::format!("{what} is larger than {MAX_NUMBER}"),
            ));
        }
        Ok(v)
    }
    fn dot_number(&mut self, what: &str) -> Result<u32, Error> {
        if !self.eat(b'.') {
            return self.bad(&alloc::format!("missing '.' before {what}"));
        }
        self.number(what)
    }
    fn at_digit(&mut self) -> bool {
        self.peek().is_some_and(|c| c.is_ascii_digit())
    }

    fn text(&mut self, quote: u8) -> Result<Item, Error> {
        let start = self.pos;
        self.pos += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            match self.b.get(self.pos) {
                None => {
                    return Err(self.error(
                        ErrorKind::BadFormat,
                        start,
                        "the text has no closing quote",
                    ));
                }
                Some(&c) if c == quote => {
                    if self.b.get(self.pos + 1) == Some(&quote) {
                        out.push(quote);
                        self.pos += 2;
                    } else {
                        self.pos += 1;
                        break;
                    }
                }
                Some(&c) => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
        String::from_utf8(out)
            .map(Item::Text)
            .map_err(|_| self.error(ErrorKind::BadFormat, start, "bad text"))
    }

    fn hollerith(&mut self, n: u32) -> Result<Item, Error> {
        // self.pos is on the H
        let start = self.pos;
        self.pos += 1;
        let n = n as usize;
        let Some(raw) = self.b.get(self.pos..self.pos + n) else {
            return Err(self.error(
                ErrorKind::BadFormat,
                start,
                "the H text is shorter than its count",
            ));
        };
        let s = core::str::from_utf8(raw)
            .map_err(|_| self.error(ErrorKind::BadFormat, start, "the H count cuts a character"))?;
        self.pos += n;
        Ok(Item::Text(String::from(s)))
    }

    fn group(&mut self, depth: usize) -> Result<Vec<Node>, Error> {
        // self.pos is on '('
        if depth > MAX_DEPTH {
            return Err(self.error(ErrorKind::Limit, self.pos, "more than 8 nested groups"));
        }
        self.pos += 1;
        let items = self.list(depth)?;
        if !self.eat(b')') {
            return self.bad("missing ')' to close the group");
        }
        Ok(items)
    }

    /// Parses items up to a ')' or the end (not consumed).
    fn list(&mut self, depth: usize) -> Result<Vec<Node>, Error> {
        let mut items: Vec<Node> = Vec::new();
        loop {
            match self.peek() {
                None | Some(b')') => {
                    return Ok(items);
                }
                _ => {}
            }
            let node = self.node(depth)?;
            let separator_free = matches!(node.item, Item::Slash | Item::Colon | Item::Scale(_));
            let starts_free = matches!(self.peek(), Some(b'/' | b':'));
            items.push(node);
            if self.eat(b',') {
                if matches!(self.peek(), None | Some(b')')) {
                    return self.bad("missing item after ','");
                }
            } else if !matches!(self.peek(), None | Some(b')')) && !separator_free && !starts_free {
                return self.bad("missing ',' between items");
            }
        }
    }

    fn node(&mut self, depth: usize) -> Result<Node, Error> {
        self.skip();
        let start_item = self.pos;
        let c = self.peek().unwrap_or(0);
        if c == b',' {
            return self.bad("missing item before ','");
        }
        if c == b'*' {
            self.pos += 1;
            if self.peek() != Some(b'(') {
                return self.bad("missing '(' after '*'");
            }
            let items = self.group(depth + 1)?;
            if !matches!(self.peek(), None | Some(b')')) {
                return Err(self.error(
                    ErrorKind::BadFormat,
                    self.pos,
                    "the unlimited group must be the last item",
                ));
            }
            return Ok(Node {
                repeat: 1,
                item: Item::Unlimited(items),
            });
        }
        if c == b'+' || c == b'-' {
            let neg = c == b'-';
            self.pos += 1;
            let k = self.number("shift count before P")?;
            if !self.eat(b'P') {
                return self.bad("missing 'P' after the signed number");
            }
            let k = i32::try_from(k).unwrap_or(0);
            return Ok(Node {
                repeat: 1,
                item: Item::Scale(if neg { -k } else { k }),
            });
        }
        if c.is_ascii_digit() {
            let n = self.number("repeat count")?;
            let c2 = self.peek();
            match c2 {
                Some(b'X') => {
                    self.pos += 1;
                    return Ok(Node {
                        repeat: 1,
                        item: Item::X(n),
                    });
                }
                Some(b'P') => {
                    self.pos += 1;
                    return Ok(Node {
                        repeat: 1,
                        item: Item::Scale(i32::try_from(n).unwrap_or(0)),
                    });
                }
                Some(b'H') => {
                    self.skip();
                    let item = self.hollerith(n)?;
                    return Ok(Node { repeat: 1, item });
                }
                _ => {}
            }
            if n == 0 {
                return Err(self.error(
                    ErrorKind::BadFormat,
                    start_item,
                    "the repeat count must be at least 1",
                ));
            }
            return match c2 {
                Some(b'(') => {
                    let items = self.group(depth + 1)?;
                    Ok(Node {
                        repeat: n,
                        item: Item::Group(items),
                    })
                }
                Some(b'/') => {
                    self.pos += 1;
                    Ok(Node {
                        repeat: n,
                        item: Item::Slash,
                    })
                }
                Some(b'I' | b'B' | b'O' | b'Z' | b'F' | b'E' | b'D' | b'G' | b'L' | b'A') => {
                    let item = self.descriptor()?;
                    if !matches!(
                        item,
                        Item::Int { .. }
                            | Item::Real { .. }
                            | Item::G0 { .. }
                            | Item::Logical { .. }
                            | Item::Char { .. }
                    ) {
                        return Err(self.error(
                            ErrorKind::BadFormat,
                            start_item,
                            "this item has no repeat count",
                        ));
                    }
                    Ok(Node { repeat: n, item })
                }
                _ => self.bad("missing edit descriptor after the repeat count"),
            };
        }
        match c {
            b'(' => {
                let items = self.group(depth + 1)?;
                Ok(Node {
                    repeat: 1,
                    item: Item::Group(items),
                })
            }
            b'\'' | b'"' => {
                self.skip();
                let q = self.b[self.pos];
                Ok(Node {
                    repeat: 1,
                    item: self.text(q)?,
                })
            }
            b'/' => {
                self.pos += 1;
                Ok(Node {
                    repeat: 1,
                    item: Item::Slash,
                })
            }
            b':' => {
                self.pos += 1;
                Ok(Node {
                    repeat: 1,
                    item: Item::Colon,
                })
            }
            _ => Ok(Node {
                repeat: 1,
                item: self.descriptor()?,
            }),
        }
    }

    /// Letter after the current one, without skipping a blank before it being an error.
    fn letter(&mut self) -> Option<u8> {
        self.peek()
    }

    fn descriptor(&mut self) -> Result<Item, Error> {
        let start = self.pos;
        let c = self.peek().unwrap_or(0);
        self.pos += 1;
        match c {
            b'I' | b'B' | b'O' | b'Z' => {
                if c == b'B' {
                    match self.letter() {
                        Some(b'N') => {
                            self.pos += 1;
                            return Ok(Item::Blank("BN"));
                        }
                        Some(b'Z') => {
                            self.pos += 1;
                            return Ok(Item::Blank("BZ"));
                        }
                        _ => {}
                    }
                }
                let w = self.number("width")?;
                let m = if self.peek() == Some(b'.') {
                    Some(self.dot_number("minimum digits")?)
                } else {
                    None
                };
                Ok(Item::Int {
                    letter: c as char,
                    w,
                    m,
                })
            }
            b'F' => {
                let w = self.number("width")?;
                let d = self.dot_number("digits after the point")?;
                Ok(Item::Real {
                    letter: 'F',
                    mode: None,
                    w,
                    d,
                    e: None,
                })
            }
            b'D' if matches!(self.letter(), Some(b'C' | b'P')) => {
                let l = self.letter();
                self.pos += 1;
                Ok(Item::Decimal(if l == Some(b'C') { "DC" } else { "DP" }))
            }
            b'E' | b'D' | b'G' => {
                let mut mode = None;
                if c == b'E' {
                    if let Some(m @ (b'N' | b'S' | b'X')) = self.letter() {
                        self.pos += 1;
                        mode = Some(m as char);
                    }
                }
                let w = self.number("width")?;
                if c == b'G' && w == 0 {
                    let d = if self.peek() == Some(b'.') {
                        Some(self.dot_number("digits")?)
                    } else {
                        None
                    };
                    return Ok(Item::G0 { d });
                }
                let d = self.dot_number("digits after the point")?;
                let mut e = None;
                if c != b'D' && self.peek() == Some(b'E') {
                    self.pos += 1;
                    e = Some(self.number("exponent width")?);
                }
                Ok(Item::Real {
                    letter: c as char,
                    mode,
                    w,
                    d,
                    e,
                })
            }
            b'L' => Ok(Item::Logical {
                w: self.number("width")?,
            }),
            b'A' => {
                let w = if self.at_digit() {
                    Some(self.number("width")?)
                } else {
                    None
                };
                Ok(Item::Char { w })
            }
            b'X' => Ok(Item::X(1)),
            b'T' => match self.letter() {
                Some(b'L') => {
                    self.pos += 1;
                    Ok(Item::TL(self.number("position")?))
                }
                Some(b'R') => {
                    self.pos += 1;
                    Ok(Item::TR(self.number("position")?))
                }
                _ => {
                    let n = self.number("position")?;
                    if n == 0 {
                        return Err(self.error(
                            ErrorKind::BadFormat,
                            start,
                            "the position of T must be at least 1",
                        ));
                    }
                    Ok(Item::T(n))
                }
            },
            b'S' => match self.letter() {
                Some(b'P') => {
                    self.pos += 1;
                    Ok(Item::Sign("SP"))
                }
                Some(b'S') => {
                    self.pos += 1;
                    Ok(Item::Sign("SS"))
                }
                _ => Ok(Item::Sign("S")),
            },
            b'R' => {
                let names = [
                    ("U", "RU"),
                    ("D", "RD"),
                    ("Z", "RZ"),
                    ("N", "RN"),
                    ("C", "RC"),
                    ("P", "RP"),
                ];
                if let Some(l) = self.letter() {
                    for (s, full) in names {
                        if s.as_bytes()[0] == l {
                            self.pos += 1;
                            return Ok(Item::Round(full));
                        }
                    }
                }
                Err(self.error(
                    ErrorKind::BadFormat,
                    start,
                    "unknown rounding mode after 'R'",
                ))
            }
            _ => Err(self.error(ErrorKind::BadFormat, start, "unknown edit descriptor")),
        }
    }
}

impl Format {
    /// Parses a FORMAT text, with or without the outer parentheses. Blanks are free outside text; letters can be
    /// upper or lower case.
    ///
    /// Accepted: repeat counts, nested groups, the unlimited group `*( )`, `I w`, `I w.m`, `B`, `O`, `Z`, `F w.d`,
    /// `E w.d`, `E w.dEe`, `D w.d`, `EN`, `ES`, `EX` (parse only), `G w.d`, `G w.dEe`, `G0`, `G0.d`, `L w`, `A`,
    /// `A w`, `nX`, `X`, `T`, `TL`, `TR`, `/`, `:`, `S`, `SP`, `SS`, `kP`, `BN`, `BZ`, `DC`, `DP`, `RU`, `RD`,
    /// `RZ`, `RN`, `RC`, `RP`, text in `' '` and `" "` with doubled quotes, and `nH`. A comma can be missing next to
    /// `/` and `:`, and after `kP`.
    ///
    /// # Errors
    /// An [`Error`] of kind `BadFormat` with the byte position and a reason that names the missing part, or of kind
    /// `Limit` for more than 8 nested groups or a number above 100000.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::format::Format;
    /// let f = Format::parse("(i5, 2(f8.3, 1x), a)").unwrap();
    /// assert_eq!(f.to_string(), "(I5,2(F8.3,1X),A)");
    /// assert!(Format::parse("(F8)").is_err());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: algorithm.
    /// Method: docs/methods/format.md#format-parse
    /// no author named, The Fortran standard text (a paid standard; edition not recorded); missing; not read; role: see-also.
    /// Source gap: only a paid standard; closed by the owner's decision of 2026-12-25.
    /// Note: Syntax rules come only from the text of the Fortran standard (read none, PROVENANCE.md); gfortran was not used for this parser. It stays a gap.
    /// ```
    /// <!-- bibliography:end -->
    pub fn parse(text: &str) -> Result<Format, Error> {
        // Source gap: only a paid standard; closed by the owner's decision of 2026-12-25. Do not extend this function.
        let mut p = P {
            b: text.as_bytes(),
            pos: 0,
        };
        let items = if p.peek() == Some(b'(') {
            let items = p.group(0)?;
            if p.peek().is_some() {
                return p.bad("text after the closing ')'");
            }
            items
        } else {
            let items = p.list(0)?;
            if p.peek().is_some() {
                return p.bad("unmatched ')'");
            }
            items
        };
        Ok(Format { items })
    }
}

fn write_list(f: &mut fmt::Formatter<'_>, items: &[Node]) -> fmt::Result {
    for (i, n) in items.iter().enumerate() {
        if i > 0 {
            f.write_str(",")?;
        }
        fmt::Display::fmt(n, f)?;
    }
    Ok(())
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.repeat != 1 {
            write!(f, "{}", self.repeat)?;
        }
        match &self.item {
            Item::Int { letter, w, m } => {
                write!(f, "{letter}{w}")?;
                if let Some(m) = m {
                    write!(f, ".{m}")?;
                }
                Ok(())
            }
            Item::Real {
                letter,
                mode,
                w,
                d,
                e,
            } => {
                if let Some(m) = mode {
                    write!(f, "E{m}")?;
                } else {
                    write!(f, "{letter}")?;
                }
                write!(f, "{w}.{d}")?;
                if let Some(e) = e {
                    write!(f, "E{e}")?;
                }
                Ok(())
            }
            Item::G0 { d } => {
                f.write_str("G0")?;
                if let Some(d) = d {
                    write!(f, ".{d}")?;
                }
                Ok(())
            }
            Item::Logical { w } => write!(f, "L{w}"),
            Item::Char { w } => {
                f.write_str("A")?;
                if let Some(w) = w {
                    write!(f, "{w}")?;
                }
                Ok(())
            }
            Item::Text(t) => {
                f.write_str("'")?;
                f.write_str(&t.replace('\'', "''"))?;
                f.write_str("'")
            }
            Item::X(n) => write!(f, "{n}X"),
            Item::T(n) => write!(f, "T{n}"),
            Item::TL(n) => write!(f, "TL{n}"),
            Item::TR(n) => write!(f, "TR{n}"),
            Item::Slash => f.write_str("/"),
            Item::Colon => f.write_str(":"),
            Item::Sign(s) | Item::Blank(s) | Item::Decimal(s) | Item::Round(s) => f.write_str(s),
            Item::Scale(k) => write!(f, "{k}P"),
            Item::Group(items) => {
                f.write_str("(")?;
                write_list(f, items)?;
                f.write_str(")")
            }
            Item::Unlimited(items) => {
                f.write_str("*(")?;
                write_list(f, items)?;
                f.write_str(")")
            }
        }
    }
}

impl fmt::Display for Format {
    /// Prints the normal form: outer parentheses, upper case, no blanks, commas between items, single quotes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(")?;
        write_list(f, &self.items)?;
        f.write_str(")")
    }
}
