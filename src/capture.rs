//! Recorded calls of a routine (file format `rmcase 1`, see spec/rmcase.md) and their replay on a new routine.
//!
//! [`CaseReader`] reads one call at a time, so a file never has to fit in memory. [`replay`] gives the inputs of
//! each call to a closure and compares the outputs with the recorded ones through [`crate::compare`]. No function
//! panics on any input: an error has a byte position and a reason.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]

use crate::compare::{Options, Tolerance, compare_arrays};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

/// The most bytes of a name in a case file.
pub const MAX_NAME: usize = 256;
/// The most arguments of one call.
pub const MAX_ARGS: usize = 4096;
const TAG: [u8; 4] = *b"CALL";
const CHUNK: usize = 65536;

/// An error of this module: a byte position in the file and a reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureError {
    /// Byte offset in the file (or in the data) where the problem is.
    pub position: u64,
    /// A sentence that names the problem.
    pub reason: String,
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "byte {}: {}", self.position, self.reason)
    }
}

fn err<T>(position: u64, reason: &str) -> Result<T, CaptureError> {
    Err(CaptureError {
        position,
        reason: reason.to_string(),
    })
}

/// The kind of the values of an argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `integer(4)`.
    I4,
    /// `integer(8)`.
    I8,
    /// `real(4)`.
    R4,
    /// `real(8)`.
    R8,
    /// `complex(4)`.
    C8,
    /// `complex(8)`.
    C16,
    /// `logical(4)`.
    L4,
    /// `character(len=n)`.
    Text,
}

impl Kind {
    fn from_code(c: u32) -> Option<Kind> {
        Some(match c {
            1 => Kind::I4,
            2 => Kind::I8,
            3 => Kind::R4,
            4 => Kind::R8,
            5 => Kind::C8,
            6 => Kind::C16,
            7 => Kind::L4,
            8 => Kind::Text,
            _ => return None,
        })
    }
    fn code(self) -> u32 {
        self as u32 + 1
    }
    /// Size in bytes of one element; `None` for text (its size is the length of the text).
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#kind-size
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn size(self) -> Option<usize> {
        match self {
            Kind::I4 | Kind::R4 | Kind::L4 => Some(4),
            Kind::I8 | Kind::R8 | Kind::C8 => Some(8),
            Kind::C16 => Some(16),
            Kind::Text => None,
        }
    }
}

/// Direction of an argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    /// Only the value before the call is recorded.
    In,
    /// Only the value after the call is recorded.
    Out,
    /// Both values are recorded.
    InOut,
}

/// The values of an argument as numbers (r4 and c8 are widened; the bits stay the same).
#[derive(Debug, Clone, PartialEq)]
pub enum Data {
    /// `i4` or `i8`.
    Int(Vec<i64>),
    /// `r4` or `r8`.
    Real(Vec<f64>),
    /// `c8` or `c16`: real and imaginary part one after the other.
    Complex(Vec<f64>),
    /// `l4`.
    Logical(Vec<bool>),
    /// `text`: one byte string for each element.
    Text(Vec<Vec<u8>>),
}

/// One argument of a recorded call.
#[derive(Debug, Clone, PartialEq)]
pub struct Arg {
    /// Name given by the recording program.
    pub name: String,
    /// Kind of the values.
    pub kind: Kind,
    /// Direction.
    pub dir: Dir,
    /// Bytes of one element (the text length for `Kind::Text`).
    pub elem_len: usize,
    /// Lower bound of each dimension (empty for a scalar).
    pub lower: Vec<i32>,
    /// Extent of each dimension (empty for a scalar).
    pub shape: Vec<usize>,
    /// Raw little-endian bytes before the call (empty for `Out`).
    pub before: Vec<u8>,
    /// Raw little-endian bytes after the call (empty for `In`).
    pub after: Vec<u8>,
}

/// One recorded call.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    /// Name of the routine.
    pub name: String,
    /// Number of the call in the recording program, counted from 1.
    pub number: u32,
    /// The arguments in the order of recording.
    pub args: Vec<Arg>,
}

impl Arg {
    /// Number of elements.
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#arg-count
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn count(&self) -> usize {
        self.shape.iter().product()
    }
    /// The values before the call.
    ///
    /// # Errors
    /// The byte count does not fit the kind and the shape.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::capture::*;
    /// let a = Arg { name: "X".into(), kind: Kind::I4, dir: Dir::In, elem_len: 4, lower: vec![], shape: vec![],
    ///     before: vec![7, 0, 0, 0], after: vec![] };
    /// assert_eq!(a.before_data().unwrap(), Data::Int(vec![7]));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#arg-before_data
    /// ```
    /// <!-- bibliography:end -->
    pub fn before_data(&self) -> Result<Data, CaptureError> {
        decode(self.kind, self.elem_len, &self.before)
    }
    /// The values after the call. Errors as [`Arg::before_data`].
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#arg-after_data
    /// ```
    /// <!-- bibliography:end -->
    pub fn after_data(&self) -> Result<Data, CaptureError> {
        decode(self.kind, self.elem_len, &self.after)
    }
}

fn decode(kind: Kind, elem_len: usize, b: &[u8]) -> Result<Data, CaptureError> {
    let size = kind.size().unwrap_or(elem_len);
    if size == 0 || b.len() % size != 0 {
        return err(0, "the byte count does not fit the element size");
    }
    let f4 = |c: &[u8]| f64::from(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
    let f8 = |c: &[u8]| {
        f64::from_bits(u64::from_le_bytes([
            c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7],
        ]))
    };
    Ok(match kind {
        Kind::I4 => Data::Int(
            b.chunks(4)
                .map(|c| i64::from(i32::from_le_bytes([c[0], c[1], c[2], c[3]])))
                .collect(),
        ),
        Kind::I8 => Data::Int(
            b.chunks(8)
                .map(|c| i64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
                .collect(),
        ),
        Kind::R4 => Data::Real(b.chunks(4).map(f4).collect()),
        Kind::R8 => Data::Real(b.chunks(8).map(f8).collect()),
        Kind::C8 => Data::Complex(b.chunks(4).map(f4).collect()),
        Kind::C16 => Data::Complex(b.chunks(8).map(f8).collect()),
        Kind::L4 => Data::Logical(b.chunks(4).map(|c| c != [0, 0, 0, 0]).collect()),
        Kind::Text => Data::Text(b.chunks(size).map(<[u8]>::to_vec).collect()),
    })
}

impl Data {
    /// Encodes the values as little-endian bytes of `kind` (a value of another type gives an error).
    ///
    /// # Errors
    /// The variant of the data does not fit the kind.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::capture::*;
    /// assert_eq!(Data::Int(vec![1]).to_bytes(Kind::I4).unwrap(), vec![1, 0, 0, 0]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#data-to_bytes
    /// ```
    /// <!-- bibliography:end -->
    pub fn to_bytes(&self, kind: Kind) -> Result<Vec<u8>, CaptureError> {
        let mut o = Vec::new();
        match (self, kind) {
            (Data::Int(v), Kind::I4) => v
                .iter()
                .for_each(|x| o.extend_from_slice(&(*x as i32).to_le_bytes())),
            (Data::Int(v), Kind::I8) => {
                v.iter().for_each(|x| o.extend_from_slice(&x.to_le_bytes()))
            }
            (Data::Real(v), Kind::R4) | (Data::Complex(v), Kind::C8) => {
                v.iter()
                    .for_each(|x| o.extend_from_slice(&(*x as f32).to_le_bytes()));
            }
            (Data::Real(v), Kind::R8) | (Data::Complex(v), Kind::C16) => {
                v.iter().for_each(|x| o.extend_from_slice(&x.to_le_bytes()));
            }
            (Data::Logical(v), Kind::L4) => v
                .iter()
                .for_each(|x| o.extend_from_slice(&u32::from(*x).to_le_bytes())),
            (Data::Text(v), Kind::Text) => v.iter().for_each(|x| o.extend_from_slice(x)),
            _ => return err(0, "the data does not fit the kind"),
        }
        Ok(o)
    }
}

/// A source of bytes that is read from the start to the end.
pub trait ByteSource {
    /// Fills a part of `buf` and returns the count of bytes; 0 means the end.
    fn read_some(&mut self, buf: &mut [u8]) -> usize;
}

impl ByteSource for &[u8] {
    fn read_some(&mut self, buf: &mut [u8]) -> usize {
        let n = buf.len().min(self.len());
        buf[..n].copy_from_slice(&self[..n]);
        *self = &self[n..];
        n
    }
}

/// A [`ByteSource`] for a `std::io::Read` value, for example a file. A read error counts as the end.
#[cfg(feature = "std")]
#[derive(Debug)]
pub struct IoSource<R>(pub R);

#[cfg(feature = "std")]
impl<R: std::io::Read> ByteSource for IoSource<R> {
    fn read_some(&mut self, buf: &mut [u8]) -> usize {
        loop {
            match self.0.read(buf) {
                Ok(n) => return n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return 0,
            }
        }
    }
}

/// Reads the calls of a case file one by one.
#[derive(Debug)]
pub struct CaseReader<S> {
    src: S,
    pos: u64,
    /// Name of the program that wrote the file, from the header line `writer`, if any.
    pub writer: Option<String>,
}

impl<S: ByteSource> CaseReader<S> {
    /// Reads the header.
    ///
    /// # Errors
    /// The first line is not `rmcase 1`, the byte order is not `little`, or the header is not closed by `data`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::capture::*;
    /// let file = encode_header();
    /// let mut r = CaseReader::new(&file[..]).unwrap();
    /// assert!(r.next_call().unwrap().is_none());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#casereader-new
    /// ```
    /// <!-- bibliography:end -->
    pub fn new(src: S) -> Result<Self, CaptureError> {
        let mut r = CaseReader {
            src,
            pos: 0,
            writer: None,
        };
        let mut first = true;
        let mut order = false;
        loop {
            let start = r.pos;
            let mut line = Vec::new();
            loop {
                let mut b = [0u8; 1];
                if r.src.read_some(&mut b) == 0 {
                    return err(r.pos, "the file ends inside the header");
                }
                r.pos += 1;
                if b[0] == b'\n' {
                    break;
                }
                if line.len() >= 256 {
                    return err(start, "a header line is too long");
                }
                line.push(b[0]);
            }
            let text = String::from_utf8_lossy(&line)
                .trim_end_matches('\r')
                .to_string();
            if first {
                if text != "rmcase 1" {
                    return err(start, "the first line must be `rmcase 1`");
                }
                first = false;
            } else if text == "data" {
                break;
            } else if let Some(v) = text.strip_prefix("byte-order ") {
                if v.trim() != "little" {
                    return err(start, "only the byte order little is supported");
                }
                order = true;
            } else if let Some(v) = text.strip_prefix("writer ") {
                r.writer = Some(v.to_string());
            }
        }
        if !order {
            return err(r.pos, "the header has no `byte-order` line");
        }
        Ok(r)
    }

    fn take(&mut self, n: usize, what: &str) -> Result<Vec<u8>, CaptureError> {
        let mut v = Vec::new();
        while v.len() < n {
            let step = (n - v.len()).min(CHUNK);
            let old = v.len();
            v.resize(old + step, 0);
            let got = self.src.read_some(&mut v[old..]);
            v.truncate(old + got);
            self.pos += got as u64;
            if got == 0 {
                return err(self.pos, &format!("the file ends inside {what}"));
            }
        }
        Ok(v)
    }
    fn u32(&mut self, what: &str) -> Result<u32, CaptureError> {
        let b = self.take(4, what)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn name(&mut self, what: &str) -> Result<String, CaptureError> {
        let at = self.pos;
        let n = self.u32(what)? as usize;
        if n > MAX_NAME {
            return err(at, "a name is too long");
        }
        let b = self.take(n, what)?;
        Ok(String::from_utf8_lossy(&b).into_owned())
    }

    /// Reads the next call; `None` at the end of the file.
    ///
    /// # Errors
    /// The data is not a call of the format: bad tag, unknown kind, sizes that do not agree, or a file that ends too soon.
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#casereader-next_call
    /// ```
    /// <!-- bibliography:end -->
    pub fn next_call(&mut self) -> Result<Option<Call>, CaptureError> {
        let at = self.pos;
        let mut tag = [0u8; 4];
        let mut n = 0;
        while n < 4 {
            let g = self.src.read_some(&mut tag[n..]);
            if g == 0 {
                break;
            }
            n += g;
            self.pos += g as u64;
        }
        if n == 0 {
            return Ok(None);
        }
        if n < 4 || tag != TAG {
            return err(at, "a call must start with the tag CALL");
        }
        let name = self.name("a routine name")?;
        let number = self.u32("a call number")?;
        let at_n = self.pos;
        let nargs = self.u32("an argument count")? as usize;
        if nargs > MAX_ARGS {
            return err(at_n, "too many arguments");
        }
        let mut args = Vec::new();
        for _ in 0..nargs {
            args.push(self.arg()?);
        }
        Ok(Some(Call { name, number, args }))
    }

    fn arg(&mut self) -> Result<Arg, CaptureError> {
        let name = self.name("an argument name")?;
        let at = self.pos;
        let kind = match Kind::from_code(self.u32("a kind")?) {
            Some(k) => k,
            None => return err(at, "unknown kind code"),
        };
        let at = self.pos;
        let dir = match self.u32("a direction")? {
            1 => Dir::In,
            2 => Dir::Out,
            3 => Dir::InOut,
            _ => return err(at, "unknown direction code"),
        };
        let at = self.pos;
        let elem_len = self.u32("an element size")? as usize;
        if elem_len == 0 || elem_len > (1 << 24) || kind.size().is_some_and(|s| s != elem_len) {
            return err(at, "the element size does not fit the kind");
        }
        let at = self.pos;
        let rank = self.u32("a rank")? as usize;
        if rank > 3 {
            return err(at, "the rank is more than 3");
        }
        let (mut lower, mut shape) = (Vec::new(), Vec::new());
        let mut total: u64 = 1;
        for _ in 0..rank {
            let l = self.u32("a lower bound")?;
            let e = self.u32("an extent")?;
            lower.push(l as i32);
            shape.push(e as usize);
            total = total.saturating_mul(u64::from(e));
        }
        let expect = total.saturating_mul(elem_len as u64);
        let part = |s: &mut Self, allowed: bool| -> Result<Vec<u8>, CaptureError> {
            let at = s.pos;
            let n = s.u32("a byte count")?;
            if n == 0 {
                return Ok(Vec::new());
            }
            if !allowed || u64::from(n) != expect {
                return err(
                    at,
                    "the byte count does not fit the shape and the direction",
                );
            }
            s.take(n as usize, "values")
        };
        let before = part(self, dir != Dir::Out)?;
        let after = part(self, dir != Dir::In)?;
        Ok(Arg {
            name,
            kind,
            dir,
            elem_len,
            lower,
            shape,
            before,
            after,
        })
    }
}

/// The header of a case file written by this library: `rmcase 1`, `byte-order little`, `data`.
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: definition.
/// Method: docs/methods/capture.md#encode_header
/// ```
/// <!-- bibliography:end -->
#[must_use]
pub fn encode_header() -> Vec<u8> {
    b"rmcase 1\nbyte-order little\nwriter ricemath-fortranio\ndata\n".to_vec()
}

fn put_name(o: &mut Vec<u8>, s: &str) {
    let b = s.as_bytes();
    let n = b.len().min(MAX_NAME);
    o.extend_from_slice(&(n as u32).to_le_bytes());
    o.extend_from_slice(&b[..n]);
}

/// Encodes one call in the form of spec/rmcase.md (without the header).
///
/// # Examples
/// ```
/// use ricemath_fortranio::capture::*;
/// let call = Call { name: "F".into(), number: 1, args: vec![] };
/// let mut file = encode_header();
/// file.extend(encode_call(&call));
/// let mut r = CaseReader::new(&file[..]).unwrap();
/// assert_eq!(r.next_call().unwrap().unwrap(), call);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: definition.
/// Method: docs/methods/capture.md#encode_call
/// ```
/// <!-- bibliography:end -->
#[must_use]
pub fn encode_call(c: &Call) -> Vec<u8> {
    let mut o = TAG.to_vec();
    put_name(&mut o, &c.name);
    o.extend_from_slice(&c.number.to_le_bytes());
    o.extend_from_slice(&(c.args.len() as u32).to_le_bytes());
    for a in &c.args {
        put_name(&mut o, &a.name);
        o.extend_from_slice(&a.kind.code().to_le_bytes());
        let d: u32 = match a.dir {
            Dir::In => 1,
            Dir::Out => 2,
            Dir::InOut => 3,
        };
        o.extend_from_slice(&d.to_le_bytes());
        o.extend_from_slice(&(a.elem_len as u32).to_le_bytes());
        o.extend_from_slice(&(a.shape.len() as u32).to_le_bytes());
        for (l, e) in a.lower.iter().zip(&a.shape) {
            o.extend_from_slice(&l.to_le_bytes());
            o.extend_from_slice(&(*e as u32).to_le_bytes());
        }
        for part in [&a.before, &a.after] {
            o.extend_from_slice(&(part.len() as u32).to_le_bytes());
            o.extend_from_slice(part);
        }
    }
    o
}

/// Tolerances of a replay: one default and one for each argument name.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tolerances {
    /// Used for an argument without its own entry. `None` fields mean 0.
    pub default: Tolerance,
    /// Tolerance of the named arguments.
    pub args: Vec<(String, Tolerance)>,
}

impl Tolerances {
    fn get(&self, name: &str) -> Tolerance {
        self.args
            .iter()
            .find(|(n, _)| n == name)
            .map_or(self.default, |(_, t)| *t)
    }
}

/// The result for one argument over all calls.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ArgReport {
    /// Name of the argument.
    pub name: String,
    /// Count of calls in which the argument was compared.
    pub calls: usize,
    /// Absolute tolerance used.
    pub abs_tol: f64,
    /// Relative tolerance used.
    pub rel_tol: f64,
    /// Largest absolute difference.
    pub max_abs: f64,
    /// Number of the call of the largest absolute difference.
    pub max_abs_call: u32,
    /// Subscript (with the recorded lower bounds) of the largest absolute difference; empty for a scalar.
    pub max_abs_subscript: Vec<i64>,
    /// Largest relative difference.
    pub max_rel: f64,
    /// Number of the call of the largest relative difference.
    pub max_rel_call: u32,
    /// Subscript of the largest relative difference.
    pub max_rel_subscript: Vec<i64>,
    /// Count of elements outside the tolerance.
    pub outside: usize,
    /// Number of the first call with a value outside the tolerance, or with a missing or wrong-shaped output.
    pub first_bad_call: Option<u32>,
    /// Count of calls where the port gave no output of this name or the wrong type or length.
    pub bad_output: usize,
    /// All values had the same bits.
    pub equal_bits: bool,
}

impl ArgReport {
    /// All compared values agree within the tolerance and every output was given.
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#argreport-equal
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn equal(&self) -> bool {
        self.outside == 0 && self.bad_output == 0
    }
}

/// What the replay knows of one call, for [`reduce`].
#[derive(Debug, Clone, PartialEq)]
pub struct CallSummary {
    /// Call number.
    pub number: u32,
    /// Largest absolute difference of the call over all arguments.
    pub max_abs: f64,
    /// For each numeric input: name, smallest and largest value.
    pub ranges: Vec<(String, f64, f64)>,
}

/// The report of [`replay`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReplayReport {
    /// Count of calls replayed.
    pub calls: usize,
    /// One entry for each output argument, in the order of first appearance.
    pub args: Vec<ArgReport>,
    /// One entry for each call.
    pub summaries: Vec<CallSummary>,
}

impl ReplayReport {
    /// All arguments agree within their tolerances.
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#replayreport-equal
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn equal(&self) -> bool {
        self.args.iter().all(ArgReport::equal)
    }

    /// The report as text: one block for each argument.
    ///
    /// # Examples
    /// ```
    /// let r = ricemath_fortranio::capture::ReplayReport::default();
    /// assert!(r.to_text().starts_with("calls: 0"));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/capture.md#replayreport-to_text
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut s = format!(
            "calls: {}\nresult: {}\n",
            self.calls,
            if self.equal() {
                "equal within the tolerances"
            } else {
                "DIFFERENT"
            }
        );
        for a in &self.args {
            s += &format!(
                "argument {}: calls {}, tolerance abs {:e} rel {:e}, largest abs {:e} (call {}, subscript {:?}), largest rel {:e} (call {}, subscript {:?}), outside {}, bad outputs {}, equal bits {}\n",
                a.name,
                a.calls,
                a.abs_tol,
                a.rel_tol,
                a.max_abs,
                a.max_abs_call,
                a.max_abs_subscript,
                a.max_rel,
                a.max_rel_call,
                a.max_rel_subscript,
                a.outside,
                a.bad_output,
                if a.equal_bits { "yes" } else { "no" }
            );
            if let Some(c) = a.first_bad_call {
                s += &format!("  first bad call: {c}\n");
            }
        }
        s
    }
}

fn subscript(sub: &[usize], lower: &[i32]) -> Vec<i64> {
    sub.iter()
        .zip(lower)
        .map(|(s, l)| i64::from(*l) + *s as i64 - 1)
        .collect()
}

#[expect(clippy::unwrap_used, reason = "the entry was pushed before the call")]
fn slot<'a>(rep: &'a mut ReplayReport, name: &str, tol: Tolerance) -> &'a mut ArgReport {
    if let Some(i) = rep.args.iter().position(|a| a.name == name) {
        return &mut rep.args[i];
    }
    rep.args.push(ArgReport {
        name: name.to_string(),
        abs_tol: tol.abs.unwrap_or(0.0),
        rel_tol: tol.rel.unwrap_or(0.0),
        equal_bits: true,
        ..ArgReport::default()
    });
    rep.args.last_mut().unwrap()
}

fn numbers(d: &Data) -> Option<Vec<f64>> {
    Some(match d {
        Data::Int(v) => v.iter().map(|x| *x as f64).collect(),
        Data::Real(v) | Data::Complex(v) => v.clone(),
        Data::Logical(v) => v.iter().map(|x| f64::from(u8::from(*x))).collect(),
        Data::Text(_) => return None,
    })
}

#[expect(
    clippy::cognitive_complexity,
    reason = "one loop over the calls with the report of each argument"
)]
/// Replays the recorded calls on a port. For each call the closure gets the call (read the values before the call
/// with [`Arg::before_data`]) and returns its outputs as `(name, values)`; each `Out` and `InOut` argument is
/// compared with the recorded value after the call, element by element, with the tolerance of its name.
///
/// # Errors
/// The case file is bad (see [`CaseReader::next_call`]).
///
/// # Limits
/// The report keeps one small summary for each call. A text argument is equal or not (no tolerance).
///
/// # Examples
/// ```
/// use ricemath_fortranio::capture::*;
/// let a = Arg { name: "Y".into(), kind: Kind::R8, dir: Dir::Out, elem_len: 8, lower: vec![], shape: vec![],
///     before: vec![], after: 2.0f64.to_le_bytes().to_vec() };
/// let mut file = encode_header();
/// file.extend(encode_call(&Call { name: "F".into(), number: 1, args: vec![a] }));
/// let mut r = CaseReader::new(&file[..]).unwrap();
/// let rep = replay(&mut r, &Tolerances::default(), |_| vec![("Y".to_string(), Data::Real(vec![2.0]))]).unwrap();
/// assert!(rep.equal() && rep.args[0].equal_bits);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: definition.
/// Method: docs/methods/capture.md#replay
/// ```
/// <!-- bibliography:end -->
pub fn replay<S: ByteSource, F: FnMut(&Call) -> Vec<(String, Data)>>(
    cases: &mut CaseReader<S>,
    tol: &Tolerances,
    mut port: F,
) -> Result<ReplayReport, CaptureError> {
    let mut rep = ReplayReport::default();
    while let Some(call) = cases.next_call()? {
        rep.calls += 1;
        let mut ranges = Vec::new();
        for a in call.args.iter().filter(|a| a.dir != Dir::Out) {
            if let Some(v) = a.before_data().ok().and_then(|d| numbers(&d)) {
                let lo = v
                    .iter()
                    .copied()
                    .filter(|x| !x.is_nan())
                    .fold(f64::INFINITY, f64::min);
                let hi = v
                    .iter()
                    .copied()
                    .filter(|x| !x.is_nan())
                    .fold(f64::NEG_INFINITY, f64::max);
                if lo <= hi {
                    ranges.push((a.name.clone(), lo, hi));
                }
            }
        }
        let outputs = port(&call);
        let mut call_max = 0.0f64;
        for a in call.args.iter().filter(|a| a.dir != Dir::In) {
            let t = tol.get(&a.name);
            let r = slot(&mut rep, &a.name, t);
            r.calls += 1;
            let want = a.after_data()?;
            let got = outputs.iter().find(|(n, _)| *n == a.name).map(|(_, d)| d);
            let ok_shape =
                got.is_some_and(|g| core::mem::discriminant(g) == core::mem::discriminant(&want));
            let mut bad = !ok_shape;
            if let (true, Some(got)) = (ok_shape, got) {
                match (&want, got) {
                    (Data::Text(w), Data::Text(g)) => {
                        let n = w.iter().zip(g).filter(|(x, y)| x != y).count()
                            + w.len().abs_diff(g.len());
                        if n > 0 {
                            r.outside += n;
                            r.equal_bits = false;
                            if r.first_bad_call.is_none() {
                                r.first_bad_call = Some(call.number);
                            }
                        }
                    }
                    _ => {
                        let (w, g) = (
                            numbers(&want).unwrap_or_default(),
                            numbers(got).unwrap_or_default(),
                        );
                        let parts = if matches!(want, Data::Complex(_)) {
                            2
                        } else {
                            1
                        };
                        if w.len() != g.len() || w.len() % parts != 0 {
                            bad = true;
                        } else {
                            let opts = Options {
                                abs_tol: t.abs.unwrap_or(0.0),
                                rel_tol: t.rel.unwrap_or(0.0),
                                nan_equal: true,
                                ..Options::default()
                            };
                            let n = w.len() / parts;
                            let shape: Vec<usize> = if a.shape.is_empty() || a.count() != n {
                                vec![n]
                            } else {
                                a.shape.clone()
                            };
                            let lower: Vec<i32> = if shape == a.shape {
                                a.lower.clone()
                            } else {
                                vec![1]
                            };
                            for p in 0..parts {
                                let wp: Vec<f64> =
                                    w.iter().skip(p).step_by(parts).copied().collect();
                                let gp: Vec<f64> =
                                    g.iter().skip(p).step_by(parts).copied().collect();
                                let Ok(c) = compare_arrays(&wp, &gp, &shape, &opts) else {
                                    bad = true;
                                    break;
                                };
                                r.outside += c.outside;
                                if c.within_tolerance + c.outside > 0 {
                                    r.equal_bits = false;
                                }
                                if c.outside > 0 && r.first_bad_call.is_none() {
                                    r.first_bad_call = Some(call.number);
                                }
                                if let Some(m) = &c.max_abs {
                                    call_max = call_max.max(m.value);
                                    if m.value > r.max_abs {
                                        r.max_abs = m.value;
                                        r.max_abs_call = call.number;
                                        r.max_abs_subscript = if a.shape.is_empty() {
                                            vec![]
                                        } else {
                                            subscript(&m.place.subscripts, &lower)
                                        };
                                    }
                                }
                                if let Some(m) = &c.max_rel {
                                    if m.value > r.max_rel {
                                        r.max_rel = m.value;
                                        r.max_rel_call = call.number;
                                        r.max_rel_subscript = if a.shape.is_empty() {
                                            vec![]
                                        } else {
                                            subscript(&m.place.subscripts, &lower)
                                        };
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if bad {
                r.bad_output += 1;
                r.equal_bits = false;
                if r.first_bad_call.is_none() {
                    r.first_bad_call = Some(call.number);
                }
            }
        }
        rep.summaries.push(CallSummary {
            number: call.number,
            max_abs: call_max,
            ranges,
        });
    }
    Ok(rep)
}

/// Chooses the calls to keep as a small test set: the `n` calls with the largest differences, and for each numeric
/// input the call with its smallest value and the call with its largest value. Returns the call numbers, sorted.
///
/// # Examples
/// ```
/// use ricemath_fortranio::capture::*;
/// let rep = ReplayReport { calls: 2, args: vec![], summaries: vec![
///     CallSummary { number: 1, max_abs: 0.0, ranges: vec![] },
///     CallSummary { number: 2, max_abs: 1.0, ranges: vec![] } ] };
/// assert_eq!(reduce(&rep, 1), vec![2]);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: definition.
/// Method: docs/methods/capture.md#reduce
/// ```
/// <!-- bibliography:end -->
#[must_use]
pub fn reduce(report: &ReplayReport, n: usize) -> Vec<u32> {
    let mut order: Vec<&CallSummary> = report.summaries.iter().collect();
    order.sort_by(|a, b| {
        b.max_abs
            .partial_cmp(&a.max_abs)
            .unwrap_or(core::cmp::Ordering::Equal)
            .then(a.number.cmp(&b.number))
    });
    let mut keep: Vec<u32> = order.iter().take(n).map(|s| s.number).collect();
    let mut names: Vec<&str> = Vec::new();
    for s in &report.summaries {
        for (nm, _, _) in &s.ranges {
            if !names.contains(&nm.as_str()) {
                names.push(nm);
            }
        }
    }
    for nm in names {
        let mut lo: Option<(f64, u32)> = None;
        let mut hi: Option<(f64, u32)> = None;
        for s in &report.summaries {
            for (n2, a, b) in s.ranges.iter().filter(|(n2, _, _)| n2 == nm) {
                let _ = n2;
                if lo.is_none_or(|(v, _)| *a < v) {
                    lo = Some((*a, s.number));
                }
                if hi.is_none_or(|(v, _)| *b > v) {
                    hi = Some((*b, s.number));
                }
            }
        }
        keep.extend(lo.map(|x| x.1));
        keep.extend(hi.map(|x| x.1));
    }
    keep.sort_unstable();
    keep.dedup();
    keep
}

/// Copies the calls with the given numbers into a new case file (header included), for example the result of
/// [`reduce`]. The result is held in memory: it is as large as the kept calls.
///
/// # Errors
/// The case file is bad.
///
/// # Examples
/// ```
/// use ricemath_fortranio::capture::*;
/// let mut file = encode_header();
/// file.extend(encode_call(&Call { name: "F".into(), number: 3, args: vec![] }));
/// let mut r = CaseReader::new(&file[..]).unwrap();
/// let small = extract(&mut r, &[3]).unwrap();
/// assert_eq!(small, file);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: definition.
/// Method: docs/methods/capture.md#extract
/// ```
/// <!-- bibliography:end -->
pub fn extract<S: ByteSource>(
    cases: &mut CaseReader<S>,
    keep: &[u32],
) -> Result<Vec<u8>, CaptureError> {
    let mut o = encode_header();
    while let Some(c) = cases.next_call()? {
        if keep.contains(&c.number) {
            o.extend(encode_call(&c));
        }
    }
    Ok(o)
}
