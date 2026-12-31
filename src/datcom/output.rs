//! The DATCOM output text: pages, flight conditions and tables.
//!
//! Column 1 of each line is the carriage control of the printer: `1` starts a page. A cell is placed in the column
//! whose heading is nearest to the middle of the text of the cell. See `spec/datcom.md`.

use crate::value::{Error, ErrorKind};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write;

/// One cell of a table.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// A number.
    Num(f64),
    /// `NDM`: no DATCOM method exists.
    Ndm,
    /// `NA`: not applicable.
    Na,
    /// Asterisks: the number does not fit in the field.
    Stars,
    /// Nothing is printed: there is no value.
    Blank,
    /// Nothing is printed in a derivative column after a printed value: the derivative is the one above. The
    /// derivative columns are `CLA`, `CMA`, `CYB`, `CNB`, `CLB`, and each name that starts with `CL`, `CM`, `CN`,
    /// `CY` and ends with `A`, `B`, `P`, `Q`, `R` or `D` and has 3 or 4 letters.
    Same,
    /// A word that is not a number (a table of labels, for example `TURB`).
    Text(String),
}

/// The flight condition and the reference dimensions of a page.
#[derive(Debug, Clone, PartialEq)]
pub struct Condition {
    /// Mach number, altitude, velocity, pressure, temperature, Reynolds number, reference area, longitudinal and
    /// lateral reference length, moment center horizontal and vertical (11 cells).
    pub cells: Vec<Cell>,
    /// The names of the 11 cells.
    pub names: Vec<String>,
    /// The units of the line below the heading (10 words: the Mach number has none).
    pub units: Vec<String>,
}

/// A table with column names.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    /// The column names, as they are printed (a name can repeat).
    pub names: Vec<String>,
    /// The rows; each has one cell for each name.
    pub rows: Vec<Vec<Cell>>,
    /// The line of the heading (1 for the first line of the text).
    pub line: usize,
    /// The last line of the table.
    pub last_line: usize,
    /// The line above a table of the hypersonic control methods (`--INCREMENT IN NORMAL FORCE ...`); else empty.
    pub caption: String,
}

/// A row with a label and values: `TIME (SEC)   1.0   2.0`.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    /// The label.
    pub label: String,
    /// The values.
    pub cells: Vec<Cell>,
    /// The line.
    pub line: usize,
}

/// A page of the output that has the program title.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    /// The first line of the page.
    pub line: usize,
    /// The line below the program title, for example `CHARACTERISTICS AT ANGLE OF ATTACK AND IN SIDESLIP`.
    pub kind: String,
    /// The configuration line.
    pub config: String,
    /// The case title; empty when the page has none.
    pub title: String,
    /// The flight condition; none for a page without one.
    pub condition: Option<Condition>,
    /// The tables.
    pub tables: Vec<Table>,
    /// The rows with labels.
    pub series: Vec<Series>,
}

/// A page that the reader does not know (a dump, the echo of the cards, the list of errors).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownPage {
    /// The first line.
    pub first_line: usize,
    /// The last line.
    pub last_line: usize,
    /// The first line with text, without blanks at the ends.
    pub head: String,
}

/// The tables of a DATCOM output text.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DatcomOutput {
    /// The known pages in order.
    pub pages: Vec<Page>,
    /// The other pages in order.
    pub unknown: Vec<UnknownPage>,
}

const TITLE: &str = "AUTOMATED STABILITY AND CONTROL METHODS";

fn is_numeric_text(t: &str) -> bool {
    let b = t.as_bytes();
    !b.is_empty()
        && b.iter().all(|c| {
            c.is_ascii_digit() || matches!(c, b'+' | b'-' | b'.' | b'E' | b'e' | b'D' | b'd')
        })
        && b.iter().any(u8::is_ascii_digit)
}

fn cell_of(t: &str) -> Option<Cell> {
    if t == "NDM" {
        return Some(Cell::Ndm);
    }
    if t == "NA" {
        return Some(Cell::Na);
    }
    if t.bytes().all(|c| c == b'*') && !t.is_empty() {
        return Some(Cell::Stars);
    }
    if is_numeric_text(t) {
        return t
            .replace(['D', 'd'], "E")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .map(Cell::Num);
    }
    None
}

/// Byte ranges of the words (separated by blanks) of a line from a byte offset.
fn words(line: &str, from: usize) -> Vec<(usize, usize)> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut i = from;
    while i < b.len() {
        if b.get(i).is_some_and(|c| matches!(c, b' ' | b'\t')) {
            i += 1;
            continue;
        }
        let s = i;
        while b.get(i).is_some_and(|c| !matches!(c, b' ' | b'\t')) {
            i += 1;
        }
        out.push((s, i));
    }
    out
}

/// Segments separated by two blanks or more, with their byte ranges.
fn segments(line: &str, from: usize) -> Vec<(usize, usize)> {
    let b = line.as_bytes();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (s, e) in words(line, from) {
        match out.last_mut() {
            Some(last)
                if s - last.1 < 2
                    && b.get(last.1..s)
                        .is_some_and(|gap| gap.iter().all(|&c| c == b' ')) =>
            {
                last.1 = e
            }
            _ => out.push((s, e)),
        }
    }
    out
}

fn center(r: (usize, usize)) -> usize {
    r.0 + r.1
}

fn nearest(centers: &[usize], c: usize) -> usize {
    let mut best = 0;
    let mut d = usize::MAX;
    for (i, &x) in centers.iter().enumerate() {
        let dd = x.abs_diff(c);
        if dd < d {
            d = dd;
            best = i;
        }
    }
    best
}

fn is_derivative(name: &str) -> bool {
    let b = name.as_bytes();
    (3..=4).contains(&b.len())
        && b.iter().all(u8::is_ascii_uppercase)
        && b.first() == Some(&b'C')
        && b.get(1)
            .is_some_and(|c| matches!(c, b'L' | b'M' | b'N' | b'Y'))
        && b.last()
            .is_some_and(|c| matches!(c, b'A' | b'B' | b'P' | b'Q' | b'R' | b'D'))
}

fn place(names: &[(usize, usize)], line: &str, from: usize) -> Option<Vec<Cell>> {
    let centers: Vec<usize> = names.iter().map(|&r| center(r)).collect();
    let mut cells = alloc::vec![Cell::Blank; names.len()];
    let mut used = alloc::vec![false; names.len()];
    for r in words(line, from) {
        let c = cell_of(line.get(r.0..r.1)?)?;
        let k = nearest(&centers, center(r));
        if *used.get(k)? {
            return None;
        }
        *used.get_mut(k)? = true;
        *cells.get_mut(k)? = c;
    }
    Some(cells)
}

fn is_row(line: &str) -> bool {
    line.as_bytes().first() == Some(&b' ') && {
        let w = words(line, 0);
        !w.is_empty()
            && w.iter()
                .all(|&(s, e)| line.get(s..e).and_then(cell_of).is_some())
    }
}

fn parse_condition(lines: &[&str], at: usize) -> Option<Condition> {
    // `at` is the index of the line with FLIGHT CONDITIONS
    let mach_head = lines.get(at + 1)?;
    let mach_pos = mach_head.find("MACH")?;
    let mach_c = 2 * mach_pos + 4;
    let units_i = (at + 1..(at + 6).min(lines.len())).find(|&i| {
        lines
            .get(i)
            .is_some_and(|line| line.contains("FT/SEC") || line.contains("M/SEC"))
    })?;
    let units: Vec<(usize, usize)> = segments(lines.get(units_i)?, 0);
    let value_line = lines.get(units_i + 1)?;
    if value_line.as_bytes().first() != Some(&b'0') {
        return None;
    }
    let mut centers = alloc::vec![mach_c];
    centers.extend(units.iter().map(|&r| center(r)));
    let mut cells = alloc::vec![Cell::Blank; centers.len()];
    for r in words(value_line, 1) {
        let c = cell_of(value_line.get(r.0..r.1)?)?;
        let k = nearest(&centers, center(r));
        if *cells.get(k)? != Cell::Blank {
            return None;
        }
        *cells.get_mut(k)? = c;
    }
    let names = [
        "MACH",
        "ALTITUDE",
        "VELOCITY",
        "PRESSURE",
        "TEMPERATURE",
        "REYNOLDS",
        "REF AREA",
        "REF LONG",
        "REF LAT",
        "XCG",
        "ZCG",
    ];
    Some(Condition {
        names: names
            .iter()
            .take(cells.len())
            .map(ToString::to_string)
            .collect(),
        cells,
        units: units
            .iter()
            .map(|&(s, e)| {
                lines
                    .get(units_i)
                    .and_then(|line| line.get(s..e))
                    .unwrap_or("")
                    .to_string()
            })
            .collect(),
    })
}

fn after(line: &str, key: &str) -> Option<Cell> {
    let p = line.find(key)? + key.len();
    let w = words(line, p).first().copied()?;
    cell_of(line.get(w.0..w.1)?)
}

/// The condition of the pages of the hypersonic control methods: `MACH NUMBER=10.00   REYNOLDS NO./FT= 0.11E+06`.
fn parse_short_condition(lines: &[&str]) -> Option<Condition> {
    let m = lines.iter().find(|l| l.contains("MACH NUMBER="))?;
    let mach = after(m, "MACH NUMBER=")?;
    let re = after(m, "REYNOLDS NO./FT=").unwrap_or(Cell::Blank);
    let r = lines.iter().find(|l| l.contains("REF. AREA"));
    let area = r
        .and_then(|l| after(l, "REF. AREA (FT2)="))
        .unwrap_or(Cell::Blank);
    let len = r
        .and_then(|l| after(l, "LONG. REF. LENGTH(FT)="))
        .unwrap_or(Cell::Blank);
    Some(Condition {
        cells: alloc::vec![mach, re, area, len],
        names: ["MACH", "REYNOLDS", "REF AREA", "REF LONG"]
            .iter()
            .map(ToString::to_string)
            .collect(),
        units: ["1/FT", "FT2", "FT"]
            .iter()
            .map(ToString::to_string)
            .collect(),
    })
}

/// A table of the hypersonic control methods: a caption, `DELTA= v v v`, `alpha`, and rows of fields of 9 bytes.
fn parse_delta_table(lines: &[&str], k: usize, first: usize) -> Option<(Table, usize)> {
    let head = lines.get(k)?;
    let p = head.find("DELTA=")?;
    let vals = words(head, p + 6);
    let mut names = alloc::vec![String::from("ALPHA")];
    for &(s, e) in &vals {
        names.push(format!("DELTA={}", head.get(s..e)?));
    }
    let mut j = k + 1;
    if lines
        .get(j)
        .is_some_and(|l| l.trim().eq_ignore_ascii_case("alpha"))
    {
        j += 1;
    }
    let mut rows = Vec::new();
    while j < lines.len() {
        let l = lines.get(j)?;
        if l.len() < 9 || !l.is_char_boundary(9) || !l.is_ascii() || !l.starts_with(' ') {
            break;
        }
        let mut row = Vec::new();
        let mut at = 0;
        let mut ok = true;
        while at < l.len() {
            let end = (at + 9).min(l.len());
            let f = l.get(at..end)?.trim();
            if f.is_empty() {
                row.push(Cell::Blank);
            } else if let Some(c) = cell_of(f) {
                row.push(c);
            } else {
                ok = false;
                break;
            }
            at = end;
        }
        if !ok || row.len() != names.len() {
            break;
        }
        rows.push(row);
        j += 1;
    }
    if rows.is_empty() {
        return None;
    }
    let caption = k
        .checked_sub(1)
        .and_then(|c| lines.get(c))
        .map_or("", |line| line.trim())
        .to_string();
    Some((
        Table {
            names,
            rows,
            line: first + k,
            last_line: first + j - 1,
            caption,
        },
        j,
    ))
}

fn parse_page(first: usize, lines: &[&str]) -> Option<Page> {
    let mut titles: Vec<String> = Vec::new();
    let mut i = 1;
    while i < lines.len() && titles.len() < 3 {
        let l = lines.get(i)?;
        if l.trim().is_empty()
            || l.contains("FLIGHT CONDITIONS")
            || l.as_bytes().first() == Some(&b'0')
            || l.contains("MACH NUMBER=")
        {
            break;
        }
        if !l.trim().starts_with("APRIL 1976") {
            titles.push(l.trim().to_string());
        }
        i += 1;
    }
    let mut page = Page {
        line: first,
        kind: titles.first().cloned().unwrap_or_default(),
        config: if titles.len() == 2 {
            String::new()
        } else {
            titles.get(1).cloned().unwrap_or_default()
        },
        title: if titles.len() == 2 {
            titles.get(1).cloned().unwrap_or_default()
        } else {
            titles.get(2).cloned().unwrap_or_default()
        },
        condition: None,
        tables: Vec::new(),
        series: Vec::new(),
    };
    if let Some(at) = lines.iter().position(|l| l.contains("FLIGHT CONDITIONS")) {
        page.condition = Some(parse_condition(lines, at)?);
    } else {
        page.condition = parse_short_condition(lines);
    }
    let mut k = 1;
    while k < lines.len() {
        let l = lines.get(k)?;
        if l.trim_start().starts_with("DELTA=") {
            if let Some((t, j)) = parse_delta_table(lines, k, first) {
                page.tables.push(t);
                k = j;
                continue;
            }
        }
        if l.as_bytes().first() == Some(&b'0') && !l.contains("FLIGHT") {
            if let Some((table, end)) = parse_regular_table(lines, k, first, l)? {
                page.tables.push(table);
                k = end;
                continue;
            }
            // a row with a label
            let seg = segments(l, 1);
            if seg.len() >= 2 {
                let label = l.get(seg.first()?.0..seg.first()?.1)?.to_string();
                let cells: Vec<Cell> = seg
                    .get(1..)?
                    .iter()
                    .map(|&(s, e)| {
                        l.get(s..e)
                            .and_then(cell_of)
                            .unwrap_or_else(|| Cell::Text(l.get(s..e).unwrap_or("").to_string()))
                    })
                    .collect();
                if cell_of(&label).is_none()
                    && !label.contains('=')
                    && cells
                        .iter()
                        .all(|c| !matches!(c, Cell::Text(t) if t.len() > 8))
                    && label.bytes().any(|c| c.is_ascii_alphabetic())
                {
                    page.series.push(Series {
                        label,
                        cells,
                        line: first + k,
                    });
                }
            }
        }
        k += 1;
    }
    Some(page)
}

fn mark_same(names: &[String], rows: &mut [Vec<Cell>]) {
    for (c, n) in names.iter().enumerate() {
        if !is_derivative(n) {
            continue;
        }
        let mut seen = false;
        for r in rows.iter_mut() {
            if let Some(cell) = r.get_mut(c) {
                if *cell == Cell::Blank {
                    if seen {
                        *cell = Cell::Same;
                    }
                } else {
                    seen = true;
                }
            }
        }
    }
}

impl DatcomOutput {
    /// Reads the output text. A line with `1` in column 1 starts a page. A page with the program title line
    /// (`AUTOMATED STABILITY AND CONTROL METHODS`) is read: the three title lines, the flight condition line and
    /// the tables; each other page that has text goes to [`DatcomOutput::unknown`] with its line numbers.
    /// A page that has the title line and that cannot be placed in columns also goes to `unknown`.
    ///
    /// # Errors
    /// The text has more than 2 million lines (position: the byte offset where this is seen).
    ///
    /// # Limits
    /// Columns count bytes. A heading is a run of words with at most one blank between them; a table ends at the
    /// first line that is not a row of numbers, `NDM`, `NA` or asterisks. Two cells in the same column of one line
    /// make the page unknown.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::datcom::DatcomOutput;
    /// let o = DatcomOutput::parse("1   AUTOMATED STABILITY AND CONTROL METHODS\n  X\n  Y\n  Z\n0 ALPHA     CD\n0\n    1.0    0.5\n    NDM    0.5\n").unwrap();
    /// assert_eq!(o.pages[0].tables[0].rows.len(), 2);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/datcom.md#datcom-functions
    /// Note: The rules are read from the 11 sample outputs of AFFDL-TR-79-3032 and from namelist.pdf (docs/sources/datcom/); no DATCOM reader or port was read.
    /// ```
    /// <!-- bibliography:end -->
    pub fn parse(text: &str) -> Result<DatcomOutput, Error> {
        let all: Vec<&str> = text.lines().collect();
        if all.len() > 2_000_000 {
            return Err(Error::new(
                ErrorKind::Limit,
                text.len(),
                "more than 2 million lines",
            ));
        }
        let mut out = DatcomOutput::default();
        let mut start = 0;
        for i in 0..=all.len() {
            let boundary = all.get(i).is_none_or(|line| {
                line.as_bytes().first() == Some(&b'1')
                    || (line.contains(TITLE) && !line.starts_with('1'))
            });
            if boundary && i > start {
                let Some(page) = all.get(start..i) else {
                    continue;
                };
                if page
                    .iter()
                    .any(|l| l.get(1..).is_some_and(|r| !r.trim().is_empty()))
                {
                    let known = page.first().is_some_and(|l| l.contains(TITLE));
                    match if known {
                        parse_page(start + 1, page)
                    } else {
                        None
                    } {
                        Some(p) => out.pages.push(p),
                        None => {
                            let head = page
                                .iter()
                                .find_map(|l| l.get(1..).filter(|r| !r.trim().is_empty()))
                                .unwrap_or("");
                            out.unknown.push(UnknownPage {
                                first_line: start + 1,
                                last_line: i,
                                head: head.trim().to_string(),
                            });
                        }
                    }
                }
            }
            if boundary {
                start = i;
            }
        }
        Ok(out)
    }

    /// The case titles in order of first appearance, without repeats of the same title.
    ///
    /// # Errors
    /// None.
    ///
    /// # Limits
    /// A title is the third line of the page head.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::datcom::DatcomOutput;
    /// assert!(DatcomOutput::parse("").unwrap().case_titles().is_empty());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/datcom.md#datcom-functions
    /// Note: The rules are read from the 11 sample outputs of AFFDL-TR-79-3032 and from namelist.pdf (docs/sources/datcom/); no DATCOM reader or port was read.
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn case_titles(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for p in &self.pages {
            if !p.title.is_empty() && !v.contains(&p.title) {
                v.push(p.title.clone());
            }
        }
        v
    }

    /// The tables as CSV: for each table a heading line `title,config,mach,<names>` and a line for each row. A
    /// number is written with `{}`; `NDM`, `NA`, `****` are written as words, a blank cell as nothing and a cell
    /// that is the same as above as `SAME`. A table is followed by an empty line.
    ///
    /// # Errors
    /// None.
    ///
    /// # Limits
    /// A comma or a quote in a title is quoted.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::datcom::DatcomOutput;
    /// assert_eq!(DatcomOutput::parse("").unwrap().to_csv(), "");
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/datcom.md#datcom-functions
    /// Note: The rules are read from the 11 sample outputs of AFFDL-TR-79-3032 and from namelist.pdf (docs/sources/datcom/); no DATCOM reader or port was read.
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn to_csv(&self) -> String {
        let mut o = String::new();
        for p in &self.pages {
            let mach = p.condition.as_ref().map_or(String::new(), |c| {
                c.cells.first().map_or(String::new(), cell_csv)
            });
            for t in &p.tables {
                let _ = write!(
                    o,
                    "{},{},mach,{}\n",
                    csv(&p.title),
                    csv(&p.config),
                    t.names.iter().map(|n| csv(n)).collect::<Vec<_>>().join(",")
                );
                for r in &t.rows {
                    let _ = write!(
                        o,
                        "{},{},{},{}\n",
                        csv(&p.title),
                        csv(&p.config),
                        mach,
                        r.iter().map(cell_csv).collect::<Vec<_>>().join(",")
                    );
                }
                o.push('\n');
            }
        }
        o
    }

    /// The pages as JSON: `{"pages":[{"line":..,"kind":..,"config":..,"title":..,"condition":{..}|null,"tables":[..],
    /// "series":[..]}],"unknown":[{"first_line":..,"last_line":..,"head":..}]}`. A number is a JSON number; the other
    /// cells are the strings `"NDM"`, `"NA"`, `"STARS"`, `"BLANK"`, `"SAME"`, and text cells are `{"text":".."}`.
    ///
    /// # Errors
    /// None.
    ///
    /// # Limits
    /// A number is written with `{}` of `f64` (shortest text that reads back the same).
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::datcom::DatcomOutput;
    /// assert_eq!(DatcomOutput::parse("").unwrap().to_json(), "{\"pages\":[],\"unknown\":[]}");
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/datcom.md#datcom-functions
    /// Note: The rules are read from the 11 sample outputs of AFFDL-TR-79-3032 and from namelist.pdf (docs/sources/datcom/); no DATCOM reader or port was read.
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut o = String::from("{\"pages\":[");
        for (i, p) in self.pages.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(
                o,
                "{{\"line\":{},\"kind\":{},\"config\":{},\"title\":{},\"condition\":",
                p.line,
                js(&p.kind),
                js(&p.config),
                js(&p.title)
            );
            match &p.condition {
                None => o.push_str("null"),
                Some(c) => {
                    o.push('{');
                    for (k, (n, v)) in c.names.iter().zip(&c.cells).enumerate() {
                        if k > 0 {
                            o.push(',');
                        }
                        let _ = write!(o, "{}:{}", js(n), cell_json(v));
                    }
                    let _ = write!(
                        o,
                        ",\"units\":[{}]}}",
                        c.units.iter().map(|u| js(u)).collect::<Vec<_>>().join(",")
                    );
                }
            }
            o.push_str(",\"tables\":[");
            for (j, t) in p.tables.iter().enumerate() {
                if j > 0 {
                    o.push(',');
                }
                let _ = write!(
                    o,
                    "{{\"line\":{},\"names\":[{}],\"rows\":[",
                    t.line,
                    t.names.iter().map(|n| js(n)).collect::<Vec<_>>().join(",")
                );
                let rows: Vec<String> = t
                    .rows
                    .iter()
                    .map(|r| {
                        format!(
                            "[{}]",
                            r.iter().map(cell_json).collect::<Vec<_>>().join(",")
                        )
                    })
                    .collect();
                o.push_str(&rows.join(","));
                o.push_str("]}");
            }
            o.push_str("],\"series\":[");
            let s: Vec<String> = p
                .series
                .iter()
                .map(|s| {
                    format!(
                        "{{\"label\":{},\"cells\":[{}]}}",
                        js(&s.label),
                        s.cells.iter().map(cell_json).collect::<Vec<_>>().join(",")
                    )
                })
                .collect();
            o.push_str(&s.join(","));
            o.push_str("]}");
        }
        o.push_str("],\"unknown\":[");
        let u: Vec<String> = self
            .unknown
            .iter()
            .map(|u| {
                format!(
                    "{{\"first_line\":{},\"last_line\":{},\"head\":{}}}",
                    u.first_line,
                    u.last_line,
                    js(&u.head)
                )
            })
            .collect();
        o.push_str(&u.join(","));
        o.push_str("]}");
        o
    }
}

fn csv(s: &str) -> String {
    if s.contains([',', '"']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn cell_csv(c: &Cell) -> String {
    match c {
        Cell::Num(v) => format!("{v}"),
        Cell::Ndm => "NDM".to_string(),
        Cell::Na => "NA".to_string(),
        Cell::Stars => "****".to_string(),
        Cell::Blank => String::new(),
        Cell::Same => "SAME".to_string(),
        Cell::Text(t) => csv(t),
    }
}

fn cell_json(c: &Cell) -> String {
    match c {
        Cell::Num(v) => format!("{v}"),
        Cell::Ndm => "\"NDM\"".to_string(),
        Cell::Na => "\"NA\"".to_string(),
        Cell::Stars => "\"STARS\"".to_string(),
        Cell::Blank => "\"BLANK\"".to_string(),
        Cell::Same => "\"SAME\"".to_string(),
        Cell::Text(t) => format!("{{\"text\":{}}}", js(t)),
    }
}

fn js(s: &str) -> String {
    let mut o = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn parse_regular_table(
    lines: &[&str],
    k: usize,
    first: usize,
    l: &str,
) -> Option<Option<(Table, usize)>> {
    let head = segments(l, 1);
    if head.len() >= 2
        && head
            .iter()
            .all(|&(s, e)| l.get(s..e).and_then(cell_of).is_none())
        && head.iter().all(|&(s, e)| {
            l.get(s..e)
                .is_some_and(|word| word.bytes().any(|c| c.is_ascii_alphabetic()))
        })
    {
        let mut j = k + 1;
        while j < lines.len() && lines.get(j).is_some_and(|line| line.trim().is_empty())
            || (j < lines.len() && lines.get(j).is_some_and(|line| line.trim() == "0"))
        {
            j += 1;
        }
        let mut rows = Vec::new();
        let mut last = k + 1;
        while j < lines.len() && lines.get(j).is_some_and(|line| is_row(line)) {
            rows.push(place(&head, lines.get(j)?, 0)?);
            last = j + 1;
            j += 1;
        }
        if !rows.is_empty() {
            let names: Vec<String> = head
                .iter()
                .map(|&(s, e)| l.get(s..e).unwrap_or("").to_string())
                .collect();
            mark_same(&names, &mut rows);
            return Some(Some((
                Table {
                    names,
                    rows,
                    line: first + k,
                    last_line: first + last - 1,
                    caption: String::new(),
                },
                j,
            )));
        }
    }

    Some(None)
}
