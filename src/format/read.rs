//! Reading records with a FORMAT. Rules are in `spec/format.md`.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(
    clippy::too_many_lines,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "long match over the format codes; checked range before the cast"
)]

use super::parse::{Format, Item, Node};
use super::write::has_data;
use crate::number::{
    Blanks, parse_int_field, parse_logical_field, parse_radix_field, parse_real_field,
    parse_real_field_f32,
};
use crate::value::{Error, ErrorKind, Kind, Value};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// The most items that one call may process. More is an error of kind `Limit`.
pub const MAX_WORK: usize = 5_000_000;

/// The widest field that is padded with blanks when a record is short.
pub const MAX_FIELD: usize = 4096;

/// Options of [`read_formatted_with`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadOptions {
    /// `PAD='YES'` (the default): a field that is longer than the rest of the record is filled with blanks.
    /// With `false` it is an error.
    pub pad: bool,
}

impl Default for ReadOptions {
    fn default() -> Self {
        ReadOptions { pad: true }
    }
}

struct St<'a> {
    recs: Vec<Vec<char>>,
    ri: usize,
    pos: usize,
    scale: i32,
    blanks: Blanks,
    comma: bool,
    kinds: &'a [Kind],
    ki: usize,
    half: Option<f64>,
    half4: Option<f32>,
    out: &'a mut Vec<Value>,
    pad: bool,
    budget: usize,
}

fn describe(item: &Item) -> String {
    let n = Node {
        repeat: 1,
        item: item.clone(),
    };
    format!("{n}")
}

impl St<'_> {
    fn fail(&self, item: &Item, col: usize, kind: ErrorKind, why: &str) -> Error {
        Error::new(
            kind,
            col,
            &format!(
                "record {}, column {}, descriptor {}: {}",
                self.ri + 1,
                col + 1,
                describe(item),
                why
            ),
        )
    }

    /// Takes the field of width `w` at the current position and moves on.
    fn field(&mut self, item: &Item, w: usize) -> Result<String, Error> {
        if self.ri >= self.recs.len() {
            return Err(self.fail(item, 0, ErrorKind::EndOfInput, "no more records"));
        }
        if w == 0 {
            return Err(self.fail(
                item,
                self.pos,
                ErrorKind::Unsupported,
                "a width of 0 on input",
            ));
        }
        let rec = &self.recs[self.ri];
        let start = self.pos.min(rec.len());
        let end = self.pos.saturating_add(w).min(rec.len());
        if end - start < w && !self.pad && self.pos + w > rec.len() {
            return Err(self.fail(
                item,
                self.pos,
                ErrorKind::EndOfInput,
                "the record is too short",
            ));
        }
        let mut f: String = rec[start..end].iter().collect();
        if w <= MAX_FIELD {
            while f.chars().count() < w {
                f.push(' ');
            }
        } else if end - start < w {
            return Err(self.fail(
                item,
                self.pos,
                ErrorKind::Limit,
                "a field wider than 4096 in a short record",
            ));
        }
        self.pos = self.pos.saturating_add(w);
        Ok(f)
    }

    fn real(&mut self, item: &Item, w: usize, d: usize, wide: bool) -> Result<(f64, f32), Error> {
        let col = self.pos;
        let mut f = self.field(item, w)?;
        if self.comma {
            f = f.replace(',', ".");
        }
        let at = |e: Error| self.fail(item, col + e.position, e.kind, &e.reason);
        if wide {
            parse_real_field(&f, f.len(), d, self.scale, self.blanks)
                .map(|x| (x, 0.0))
                .map_err(at)
        } else {
            parse_real_field_f32(&f, f.len(), d, self.scale, self.blanks)
                .map(|x| (0.0, x))
                .map_err(at)
        }
    }

    fn data(&mut self, item: &Item) -> Result<(), Error> {
        let kind = self.kinds[self.ki];
        let col = self.pos;
        let mismatch = |s: &Self| {
            s.fail(
                item,
                col,
                ErrorKind::Mismatch,
                "the descriptor does not agree with the kind of the value",
            )
        };
        match (item, kind) {
            (Item::Int { letter, w, .. }, Kind::Int4 | Kind::Int8) => {
                let w = *w as usize;
                let f = self.field(item, w)?;
                let at = |s: &Self, e: Error| s.fail(item, col + e.position, e.kind, &e.reason);
                let v: i64 = if *letter == 'I' {
                    parse_int_field(&f, f.len(), self.blanks).map_err(|e| at(self, e))?
                } else {
                    let radix = match letter {
                        'B' => 2,
                        'O' => 8,
                        _ => 16,
                    };
                    let u = parse_radix_field(&f, f.len(), radix, self.blanks)
                        .map_err(|e| at(self, e))?;
                    if kind == Kind::Int4 {
                        i64::from(u as u32 as i32)
                    } else {
                        u as i64
                    }
                };
                if kind == Kind::Int8 {
                    self.out.push(Value::Int(v));
                } else {
                    let v4 = i32::try_from(v).map_err(|_| {
                        self.fail(
                            item,
                            col,
                            ErrorKind::Overflow,
                            "value too large for 4 bytes",
                        )
                    })?;
                    self.out.push(Value::Int4(v4));
                }
                self.ki += 1;
            }
            (Item::Real { w, d, letter, .. }, Kind::Real4 | Kind::Real8) if *letter != 'X' => {
                let (a, b) = self.real(item, *w as usize, *d as usize, kind == Kind::Real8)?;
                self.out.push(if kind == Kind::Real8 {
                    Value::Real8(a)
                } else {
                    Value::Real4(b)
                });
                self.ki += 1;
            }
            (Item::Real { w, d, .. }, Kind::Complex4 | Kind::Complex8) => {
                let wide = kind == Kind::Complex8;
                let (a, b) = self.real(item, *w as usize, *d as usize, wide)?;
                if wide {
                    if let Some(re) = self.half.take() {
                        self.out.push(Value::Complex8(re, a));
                        self.ki += 1;
                    } else {
                        self.half = Some(a);
                    }
                } else if let Some(re) = self.half4.take() {
                    self.out.push(Value::Complex4(re, b));
                    self.ki += 1;
                } else {
                    self.half4 = Some(b);
                }
            }
            (Item::Logical { w }, Kind::Logical) => {
                let f = self.field(item, *w as usize)?;
                let v = parse_logical_field(&f, f.len())
                    .map_err(|e| self.fail(item, col + e.position, e.kind, &e.reason))?;
                self.out.push(Value::Logical(v));
                self.ki += 1;
            }
            (Item::Char { w }, Kind::Text(n)) => {
                let w = w.map_or(n, |w| w as usize);
                let f = if w == 0 {
                    String::new()
                } else {
                    self.field(item, w)?
                };
                let chars: Vec<char> = f.chars().collect();
                let mut s: String = if w >= n {
                    chars[w - n..].iter().collect()
                } else {
                    chars.iter().collect()
                };
                while s.chars().count() < n {
                    s.push(' ');
                }
                self.out.push(Value::Text(s));
                self.ki += 1;
            }
            (Item::G0 { .. }, _) => {
                return Err(self.fail(
                    item,
                    col,
                    ErrorKind::Unsupported,
                    "G0 is not read by this function",
                ));
            }
            _ => return Err(mismatch(self)),
        }
        Ok(())
    }

    fn done(&self) -> bool {
        self.ki >= self.kinds.len()
    }

    fn run(&mut self, nodes: &[Node]) -> Result<bool, Error> {
        for node in nodes {
            for _ in 0..node.repeat {
                if self.budget == 0 {
                    return Err(Error::new(
                        ErrorKind::Limit,
                        0,
                        "too much work for one call",
                    ));
                }
                self.budget -= 1;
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
                if self.done() {
                    return Ok(true);
                }
                self.data(item)?;
            }
            Item::Text(_) => {
                return Err(self.fail(
                    item,
                    self.pos,
                    ErrorKind::Unsupported,
                    "text in a format for input",
                ));
            }
            Item::X(n) | Item::TR(n) => self.pos = self.pos.saturating_add(*n as usize),
            Item::T(n) => self.pos = (*n as usize).saturating_sub(1),
            Item::TL(n) => self.pos = self.pos.saturating_sub(*n as usize),
            Item::Slash => {
                self.ri += 1;
                self.pos = 0;
            }
            Item::Colon => return Ok(self.done()),
            Item::Sign(_) | Item::Round(_) => {}
            Item::Scale(k) => self.scale = *k,
            Item::Blank(b) => {
                self.blanks = if *b == "BZ" {
                    Blanks::Zero
                } else {
                    Blanks::Null
                }
            }
            Item::Decimal(s) => self.comma = *s == "DC",
            Item::Group(nodes) => return self.run(nodes),
            Item::Unlimited(nodes) => {
                if !has_data(nodes) {
                    return Err(Error::new(
                        ErrorKind::NoData,
                        0,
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

/// Reads values from records with a FORMAT, with `PAD='YES'`. `kinds` gives the type of each wanted value; the
/// values are appended to `out` in order.
///
/// A short record is filled with blanks. `T`, `TL`, `TR`, `X`, `/`, `BN`, `BZ`, `DC`, `DP`, `kP`, `:` and
/// reversion (a new record, and the format goes back to its last group of the first level) work as for output.
/// `S`, `SP`, `SS` and the rounding modes have no effect on input. A complex value takes two real descriptors.
///
/// # Errors
/// The error text names the record, the column and the descriptor; `position` is the 0-based column.
/// `BadNumber`, `BadLogical`, `Overflow` for a wrong field; `EndOfInput` when the records end; `Mismatch` when a
/// descriptor does not agree with the kind; `NoData` when values are left and the format has no data descriptor;
/// `Unsupported` for text in the format and for `G0`; `Limit` above [`MAX_WORK`] items.
///
/// # Limits
/// A field wider than [`MAX_FIELD`] must lie inside the record. Columns are counted in characters.
///
/// # Examples
/// ```
/// use ricemath_fortranio::format::{read::read_formatted, Format};
/// use ricemath_fortranio::value::{Kind, Value};
/// let f = Format::parse("(F6.2/F5.0)").unwrap();
/// let mut out = Vec::new();
/// read_formatted(&f, &["1234", "12+3"], &[Kind::Real8, Kind::Real8], &mut out).unwrap();
/// assert_eq!(out, [Value::Real8(12.34), Value::Real8(12000.0)]);
/// ```
pub fn read_formatted(
    format: &Format,
    records: &[&str],
    kinds: &[Kind],
    out: &mut Vec<Value>,
) -> Result<(), Error> {
    read_formatted_with(format, records, kinds, out, &ReadOptions::default())
}

/// Like [`read_formatted`], with options (`PAD='NO'` makes a short record an error).
///
/// # Errors
/// As [`read_formatted`]; with `pad` false also `EndOfInput` for a field that runs past the end of the record.
///
/// # Examples
/// ```
/// use ricemath_fortranio::format::{read::{read_formatted_with, ReadOptions}, Format};
/// use ricemath_fortranio::value::{Kind, Value};
/// let f = Format::parse("(I5)").unwrap();
/// let mut out = Vec::new();
/// let strict = ReadOptions { pad: false };
/// assert!(read_formatted_with(&f, &["12"], &[Kind::Int4], &mut out, &strict).is_err());
/// ```
pub fn read_formatted_with(
    format: &Format,
    records: &[&str],
    kinds: &[Kind],
    out: &mut Vec<Value>,
    options: &ReadOptions,
) -> Result<(), Error> {
    let mut st = St {
        recs: records.iter().map(|r| r.chars().collect()).collect(),
        ri: 0,
        pos: 0,
        scale: 0,
        blanks: Blanks::Null,
        comma: false,
        kinds,
        ki: 0,
        half: None,
        half4: None,
        out,
        pad: options.pad,
        budget: MAX_WORK,
    };
    if kinds.is_empty() {
        return Ok(());
    }
    let items = &format.items;
    let restart = items
        .iter()
        .rposition(|n| matches!(n.item, Item::Group(_) | Item::Unlimited(_)))
        .unwrap_or(0);
    let mut start = 0;
    loop {
        if st.run(&items[start..])? || st.done() {
            break;
        }
        if !has_data(&items[restart..]) {
            return Err(Error::new(
                ErrorKind::NoData,
                0,
                "values are left and the format has no data descriptor",
            ));
        }
        st.ri += 1;
        st.pos = 0;
        start = restart;
    }
    Ok(())
}
