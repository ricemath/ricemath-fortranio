//! The DATCOM input deck: parse, write, resolve `SAVE` and check.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(
    clippy::format_push_string,
    reason = "text is built by push; no extra allocation matters"
)]

use super::schema::GROUPS;
use crate::namelist::{Dialect, Namelist, ParseOptions, Raw, Sub};
use crate::value::{Error, ErrorKind};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The number of a card: the line of the text where it starts (1 for the first line). It is not part of the
/// comparison of two decks, so a deck that is written and read again is equal to the first one.
#[derive(Debug, Clone, Copy, Default)]
pub struct Card(pub usize);

impl PartialEq for Card {
    fn eq(&self, _other: &Card) -> bool {
        true
    }
}
impl Eq for Card {}

/// One value of the right side of an assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Nothing between two commas.
    Null,
    /// A number or a logical, as it is in the text.
    Word(String),
    /// A text without the quotes.
    Text(String),
}

/// An assignment `NAME(start)=v1,v2,...`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Var {
    /// The name in upper case.
    pub name: String,
    /// The index in `NAME(index)`, when there is one.
    pub start: Option<i64>,
    /// The values with their repeat counts.
    pub values: Vec<(usize, Value)>,
    /// The card number.
    pub card: Card,
}

/// A namelist group `$NAME ... $`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The name in upper case.
    pub name: String,
    /// The assignments in the order of the text.
    pub vars: Vec<Var>,
    /// The card number.
    pub card: Card,
}

/// A control card: `CASEID text`, `SAVE`, `DIM FT`, `DERIV RAD`, `DUMP CASE`, `BUILD`, `PLOT`, `NACA W 4 2412`, ...
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Control {
    /// The first word in upper case.
    pub keyword: String,
    /// The rest of the card without the blanks at the end.
    pub arg: String,
    /// The card number.
    pub card: Card,
}

/// One item of a case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// A namelist group.
    Group(Group),
    /// A control card or a NACA card.
    Control(Control),
}

/// A case: the items up to `NEXT CASE`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Case {
    /// The items in order.
    pub items: Vec<Item>,
    /// True when the case ends with a `NEXT CASE` card.
    pub next_case: bool,
}

/// A deck: a list of cases.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DatcomDeck {
    /// The cases in order.
    pub cases: Vec<Case>,
}

/// A problem found by [`DatcomDeck::check`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The card number (the line); 0 when the problem has no card.
    pub card: usize,
    /// The message; it starts with `card N:`.
    pub message: String,
}

const KEYWORDS: &[&str] = &[
    "CASEID", "SAVE", "DIM", "DERIV", "DUMP", "BUILD", "PLOT", "NEXT", "TRIM", "PART", "DAMP",
    "NACA",
];
/// Groups that the samples use and that namelist.pdf does not list: the names in them are not checked.
const OPEN_GROUPS: &[&str] = &["WGPLNF", "WGSCHR", "HTPLNF", "HTSCHR", "VTPLNF", "VTSCHR"];
/// Variables that count the elements of an array: (counter, array).
const COUNTS: &[(&str, &str)] = &[
    ("NMACH", "MACH"),
    ("NALPHA", "ALSCHD"),
    ("NX", "X"),
    ("NALT", "ALT"),
    ("NGH", "GRDHT"),
    ("HNDLTA", "HDELTA"),
    ("NT", "TIME"),
];
const INT_NAMES: &[&str] = &[
    "NMACH", "NALPHA", "NX", "NALT", "NGH", "HNDLTA", "NT", "NDELTA", "NENGSJ", "NENGSP", "NOPBPE",
];
const LOGICALS: &[&str] = &[".TRUE.", ".FALSE.", "T", "F", ".T.", ".F.", "TRUE", "FALSE"];

fn err(position: usize, reason: &str) -> Error {
    Error::new(ErrorKind::Mismatch, position, reason)
}

fn group_schema(name: &str) -> Option<&'static [(&'static str, usize)]> {
    let base = match name.strip_prefix("EXPR") {
        Some(rest) if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) => "EXPR",
        _ => name,
    };
    GROUPS.iter().find(|g| g.0 == base).map(|g| g.1)
}

fn line_of(text: &str, offset: usize) -> usize {
    text.as_bytes()
        .iter()
        .take(offset)
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

fn convert_group(name: &str, body: &str, card: usize) -> Result<Group, Error> {
    let text = format!("${name}{body}$");
    let options = ParseOptions {
        dialect: Dialect::Datcom,
    };
    let nl = Namelist::parse_with(&text, &options).map_err(|e| {
        let line = card + line_of(&text, e.position).saturating_sub(1);
        err(line, &format!("card {line}: {}", e.reason))
    })?;
    let mut vars = Vec::new();
    for g in &nl.groups {
        for a in &g.assignments {
            let line = card + a.line.saturating_sub(1);
            if a.parts.len() != 1 || a.parts[0].subs.len() > 1 {
                return Err(err(
                    line,
                    &format!("card {line}: component or section not allowed"),
                ));
            }
            let p = &a.parts[0];
            let start = match p.subs.first() {
                None => None,
                Some(Sub::Index(i)) => Some(*i),
                Some(Sub::Range(..)) => {
                    return Err(err(line, &format!("card {line}: section not allowed")));
                }
            };
            let mut values = Vec::new();
            for v in &a.values {
                let value = match &v.raw {
                    Raw::Null => Value::Null,
                    Raw::Word(w) => Value::Word(w.to_ascii_uppercase()),
                    Raw::Text(t) => Value::Text(t.clone()),
                    Raw::Complex(..) => {
                        return Err(err(
                            line,
                            &format!("card {line}: complex value not allowed"),
                        ));
                    }
                };
                values.push((v.repeat, value));
            }
            vars.push(Var {
                name: p.name.to_ascii_uppercase(),
                start,
                values,
                card: Card(line),
            });
        }
    }
    Ok(Group {
        name: name.to_ascii_uppercase(),
        vars,
        card: Card(card),
    })
}

impl DatcomDeck {
    /// Reads a deck. A card that is not inside a group starts with a keyword (`CASEID`, `SAVE`, `DIM`, `DERIV`,
    /// `DUMP`, `BUILD`, `PLOT`, `NEXT CASE`, `TRIM`, `PART`, `DAMP`, `NACA`). A group starts with `$NAME` and ends
    /// with `$`; it is read in the `Datcom` dialect of [`Namelist`]. A line in column 1 inside a group is part of it.
    ///
    /// # Errors
    /// An unknown card, a group that does not end, or a wrong group. The position is the line number.
    ///
    /// # Limits
    /// At most 16 MiB of text. Names are made upper case; numbers are kept as text.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::datcom::DatcomDeck;
    /// let d = DatcomDeck::parse(" $FLTCON NMACH=1.0, MACH(1)=0.6$\nCASEID A TEST\nNEXT CASE\n").unwrap();
    /// assert_eq!(d.cases.len(), 1);
    /// assert!(DatcomDeck::parse(&d.write()).unwrap() == d);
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
    pub fn parse(text: &str) -> Result<DatcomDeck, Error> {
        if text.len() > 16 << 20 {
            return Err(Error::new(ErrorKind::Limit, 0, "text longer than 16 MiB"));
        }
        let mut deck = DatcomDeck::default();
        let mut case = Case::default();
        let mut group: Option<(String, String, usize)> = None;
        for (i, line) in text.lines().enumerate() {
            let no = i + 1;
            let mut rest = line;
            loop {
                if let Some((name, body, card)) = group.as_mut() {
                    if let Some(p) = rest.find('$') {
                        body.push_str(&rest[..p]);
                        let g = convert_group(name, body, *card)?;
                        case.items.push(Item::Group(g));
                        group = None;
                        rest = &rest[p + 1..];
                        continue;
                    }
                    body.push_str(rest);
                    body.push('\n');
                    break;
                }
                let t = rest.trim_start();
                if t.is_empty() {
                    break;
                }
                if let Some(after) = t.strip_prefix('$') {
                    let n = after.bytes().take_while(u8::is_ascii_alphanumeric).count();
                    if n == 0 {
                        return Err(err(no, &format!("card {no}: group without a name")));
                    }
                    group = Some((after[..n].to_ascii_uppercase(), String::from(" "), no));
                    rest = &after[n..];
                    continue;
                }
                let t0 = t;
                let t = t.trim_end();
                let (kw, arg) = match t.split_once(' ') {
                    Some((k, a)) => (k, a.trim_start().to_string()),
                    None => (t, String::new()),
                };
                let mut kw = kw.to_ascii_uppercase();
                let mut arg = arg;
                if kw.starts_with("NACA") {
                    kw = String::from("NACA");
                    arg = t.to_string();
                }
                if !KEYWORDS.contains(&kw.as_str()) {
                    return Err(err(no, &format!("card {no}: unknown card {kw}")));
                }
                if kw == "NEXT" {
                    case.next_case = true;
                    deck.cases.push(core::mem::take(&mut case));
                } else {
                    let arg = if kw == "CASEID" {
                        t0.get(7..).unwrap_or("").trim_end().to_string()
                    } else {
                        arg
                    };
                    case.items.push(Item::Control(Control {
                        keyword: kw,
                        arg,
                        card: Card(no),
                    }));
                }
                break;
            }
        }
        if let Some((_, _, card)) = group {
            return Err(err(
                card,
                &format!("card {card}: group does not end with $"),
            ));
        }
        if !case.items.is_empty() {
            deck.cases.push(case);
        }
        Ok(deck)
    }

    /// Writes the deck: a group starts in column 2 (` $NAME`), no line is longer than 80 columns, and the group
    /// ends with `$` after the last value. A control card starts in column 1. Each case ends with `NEXT CASE`
    /// when its flag is set.
    ///
    /// # Errors
    /// None.
    ///
    /// # Limits
    /// A name or a value longer than 70 characters is not split, so the line is longer than 80 columns.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::datcom::DatcomDeck;
    /// let d = DatcomDeck::parse("$OPTINS SREF=8.85$\nSAVE\n").unwrap();
    /// assert_eq!(d.write(), " $OPTINS SREF=8.85$\nSAVE\n");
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
    pub fn write(&self) -> String {
        let mut out = String::new();
        for case in &self.cases {
            for item in &case.items {
                match item {
                    Item::Control(c) => {
                        if c.keyword != "NACA" {
                            out.push_str(&c.keyword);
                        }
                        if !c.arg.is_empty() && c.keyword != "NACA" {
                            out.push(' ');
                        }
                        if !c.arg.is_empty() {
                            out.push_str(&c.arg);
                        }
                        out.push('\n');
                    }
                    Item::Group(g) => write_group(&mut out, g),
                }
            }
            if case.next_case {
                out.push_str("NEXT CASE\n");
            }
        }
        out
    }

    /// The groups that are in force for a case: the groups kept by `SAVE` in the cases before, then the groups of
    /// the case. A variable that is given again replaces the earlier one with the same name and start index.
    /// Without `SAVE` in a case, the next case starts empty.
    ///
    /// # Errors
    /// None; an index outside of the deck gives an empty list.
    ///
    /// # Limits
    /// The groups are copied.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::datcom::DatcomDeck;
    /// let d = DatcomDeck::parse("$FLTCON NMACH=1.0$\nSAVE\nNEXT CASE\n$OPTINS SREF=1.0$\n").unwrap();
    /// assert_eq!(d.resolved(1).len(), 2);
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
    pub fn resolved(&self, index: usize) -> Vec<Group> {
        let mut state: Vec<Group> = Vec::new();
        for (j, case) in self.cases.iter().enumerate().take(index + 1) {
            let mut save = false;
            for item in &case.items {
                match item {
                    Item::Control(c) if c.keyword == "SAVE" => save = true,
                    Item::Control(_) => {}
                    Item::Group(g) => merge(&mut state, g),
                }
            }
            if j < index && !save {
                state.clear();
            }
        }
        state
    }

    /// Checks the deck and gives all problems in one list in the order of the cases: an unknown group or variable
    /// name, an array with more elements than the limit of namelist.pdf, a scalar with more than one value, a
    /// count that does not agree with its array (`NMACH` and `MACH`, `NALPHA` and `ALSCHD`, `NX` and `X`, ...), a
    /// case with no `$FLTCON` or no `$SYNTHS`, a value that is not a number, and a whole number written without a
    /// point. Each message starts with `card N:`.
    ///
    /// # Errors
    /// None: problems are the result.
    ///
    /// # Limits
    /// The groups `WGPLNF`, `WGSCHR`, `HTPLNF`, `HTSCHR`, `VTPLNF`, `VTSCHR` are not in namelist.pdf: their names
    /// are not checked.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::datcom::DatcomDeck;
    /// let d = DatcomDeck::parse("$FLTCON NMACH=2.0, MACH(1)=0.6, MCH=1$\n$SYNTHS XCG=1.0$\n").unwrap();
    /// let f = d.check();
    /// assert_eq!(f.len(), 2);
    /// assert!(f[0].message.starts_with("card 1:"));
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
    pub fn check(&self) -> Vec<Finding> {
        let mut out = Vec::new();
        let mut add = |card: usize, msg: String| {
            out.push(Finding {
                card,
                message: format!("card {card}: {msg}"),
            });
        };
        for (ci, case) in self.cases.iter().enumerate() {
            let first = case.items.first().map_or(0, |i| match i {
                Item::Group(g) => g.card.0,
                Item::Control(c) => c.card.0,
            });
            for g in case.items.iter().filter_map(|i| {
                if let Item::Group(g) = i {
                    Some(g)
                } else {
                    None
                }
            }) {
                check_group(g, &mut add);
            }
            let r = self.resolved(ci);
            for need in ["FLTCON", "SYNTHS"] {
                if !r.iter().any(|g| g.name == need) {
                    add(first, format!("case {} has no ${need}", ci + 1));
                }
            }
            for g in &r {
                for (counter, array) in COUNTS {
                    check_count(g, counter, array, &mut add);
                }
            }
        }
        out
    }
}

fn merge(state: &mut Vec<Group>, g: &Group) {
    if let Some(s) = state.iter_mut().find(|s| s.name == g.name) {
        for v in &g.vars {
            if let Some(old) = s
                .vars
                .iter_mut()
                .find(|o| o.name == v.name && o.start == v.start)
            {
                *old = v.clone();
            } else {
                s.vars.push(v.clone());
            }
        }
    } else {
        state.push(g.clone());
    }
}

fn count(v: &Var) -> usize {
    v.values.iter().map(|x| x.0).sum()
}

fn number(v: &Var) -> Option<f64> {
    match v.values.first() {
        Some((_, Value::Word(w))) => w.replace('D', "E").parse::<f64>().ok(),
        _ => None,
    }
}

fn check_count(g: &Group, counter: &str, array: &str, add: &mut impl FnMut(usize, String)) {
    let c = g.vars.iter().rev().find(|v| v.name == counter);
    let a = g
        .vars
        .iter()
        .rev()
        .find(|v| v.name == array && v.start.unwrap_or(1) == 1);
    if let (Some(c), Some(a)) = (c, a) {
        let alt = counter == "NMACH" && g.vars.iter().any(|v| v.name == "VINF");
        if let Some(n) = number(c) {
            #[expect(
                clippy::cast_precision_loss,
                reason = "count or small value is exact in f64"
            )]
            if (n - count(a) as f64).abs() > 0.0 && !alt {
                add(
                    c.card.0,
                    format!("{counter} is {n} but {array} has {} values", count(a)),
                );
            }
        }
    }
}

fn check_group(g: &Group, add: &mut impl FnMut(usize, String)) {
    let open = OPEN_GROUPS.contains(&g.name.as_str());
    let schema = group_schema(&g.name);
    if schema.is_none() && !open {
        add(g.card.0, format!("unknown group ${}", g.name));
        return;
    }
    for v in &g.vars {
        let limit = if let Some(s) = schema {
            if let Some(e) = s.iter().find(|e| e.0 == v.name) {
                Some(e.1)
            } else {
                add(v.card.0, format!("unknown name {} in ${}", v.name, g.name));
                None
            }
        } else {
            None
        };
        let n = count(v);
        if let Some(limit) = limit {
            if limit == 1 && (v.start.is_some() || n > 1) {
                add(
                    v.card.0,
                    format!("{} is not an array: it takes one value", v.name),
                );
            } else if limit > 1 {
                let first = usize::try_from(v.start.unwrap_or(1)).unwrap_or(0);
                if first == 0 || first - 1 + n > limit {
                    add(
                        v.card.0,
                        format!(
                            "{} holds {limit} values: {} given from index {first}",
                            v.name, n
                        ),
                    );
                }
            }
        }
        for (_, val) in &v.values {
            if let Value::Word(w) = val {
                if LOGICALS.contains(&w.as_str()) {
                    continue;
                }
                if w.replace('D', "E").parse::<f64>().is_err() {
                    add(
                        v.card.0,
                        format!("{} has the value {w}, which is not a number", v.name),
                    );
                } else if INT_NAMES.contains(&v.name.as_str()) && !w.contains(['.', 'E', 'D']) {
                    add(v.card.0, format!("{} = {w} needs a decimal point", v.name));
                }
            }
        }
    }
}

fn push_token(out: &mut String, line_len: &mut usize, tok: &str) {
    if *line_len + tok.len() > 80 && *line_len > 7 {
        out.push('\n');
        out.push_str("       ");
        *line_len = 7;
    }
    out.push_str(tok);
    *line_len += tok.len();
}

fn write_group(out: &mut String, g: &Group) {
    let head = format!(" ${}", g.name);
    let mut len = head.len();
    out.push_str(&head);
    for v in &g.vars {
        let mut name = String::from(" ");
        name.push_str(&v.name);
        if let Some(s) = v.start {
            name.push_str(&format!("({s})"));
        }
        name.push('=');
        let mut toks: Vec<String> = Vec::new();
        for (r, val) in &v.values {
            let mut s = String::new();
            if *r != 1 {
                s.push_str(&format!("{r}*"));
            }
            match val {
                Value::Null => {}
                Value::Word(w) => s.push_str(w),
                Value::Text(t) => {
                    s.push('\'');
                    s.push_str(&t.replace('\'', "''"));
                    s.push('\'');
                }
            }
            s.push(',');
            toks.push(s);
        }
        push_token(out, &mut len, &name);
        for t in &toks {
            push_token(out, &mut len, t);
        }
    }
    if out.ends_with(',') {
        out.pop();
    }
    out.push('$');
    out.push('\n');
}
