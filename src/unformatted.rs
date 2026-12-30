//! Unformatted files of Fortran programs: sequential records with length markers (also gfortran subrecords),
//! direct access, stream access, detection of the marker layout, and decoding and encoding of record items.
//!
//! Everything here works on byte slices. With the feature `std`, [`FileRecords`] and
//! [`DirectFile::read_from`] work on `Read + Seek` values without loading the whole file.
//!
//! No function panics on any input. An [`UnformattedError`] has a kind, a byte position and a reason; errors
//! of sequential files also have the record number (counted from 1).
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::value::Value;

/// Byte order of the numbers in a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endian {
    /// Least significant byte first.
    Little,
    /// Most significant byte first.
    Big,
}

/// Size of a record marker (gfortran: 4 bytes, or 8 bytes with `-frecord-marker=8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerSize {
    /// 4-byte markers.
    Four,
    /// 8-byte markers.
    Eight,
}

/// The form of the markers of a sequential file: size and byte order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Size of each marker.
    pub marker: MarkerSize,
    /// Byte order of the markers.
    pub endian: Endian,
}

/// The kind of an [`UnformattedError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnformattedErrorKind {
    /// A marker is larger than the file.
    MarkerTooLarge,
    /// The marker after the data is not the one that the marker before it asks for.
    MarkerMismatch,
    /// The file ends inside a marker, inside the data, or between subrecords of one record.
    Truncated,
    /// A decode asked for more bytes than the record has.
    EndOfRecord,
    /// `finish` found bytes that no item used.
    BytesLeft,
    /// A direct record number of 0, or a position that does not fit.
    BadRecordNumber,
    /// Text that is not UTF-8, or a logical or number kind that does not exist.
    BadValue,
    /// A layout text that `parse_layout` does not accept.
    BadLayout,
    /// A limit of this library is exceeded.
    Limit,
    /// The reader returned an error.
    Io,
}

/// An error of this module: a kind, a byte position, the record number (0 when not known) and a reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnformattedError {
    /// What went wrong, in short.
    pub kind: UnformattedErrorKind,
    /// Byte offset in the file or record (for `parse_layout`: in the text).
    pub position: u64,
    /// Record number from 1, or 0 when there is none.
    pub record: usize,
    /// A sentence that names the problem.
    pub reason: String,
}

impl UnformattedError {
    fn new(kind: UnformattedErrorKind, position: u64, record: usize, reason: &str) -> Self {
        UnformattedError {
            kind,
            position,
            record,
            reason: String::from(reason),
        }
    }
}

impl fmt::Display for UnformattedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} at byte {} (record {}): {}",
            self.kind, self.position, self.record, self.reason
        )
    }
}

impl core::error::Error for UnformattedError {}

type Res<T> = Result<T, UnformattedError>;

fn to_u64(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

impl MarkerSize {
    /// The number of bytes of a marker.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::MarkerSize;
    /// assert_eq!(MarkerSize::Eight.bytes(), 8);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#markersize-bytes
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub const fn bytes(self) -> usize {
        match self {
            MarkerSize::Four => 4,
            MarkerSize::Eight => 8,
        }
    }
}

/// Copies up to `N` bytes into an array (the rest stays 0), so no index can fail.
fn arr<const N: usize>(b: &[u8]) -> [u8; N] {
    let mut a = [0u8; N];
    let n = N.min(b.len());
    a[..n].copy_from_slice(&b[..n]);
    a
}

impl Layout {
    /// The four layouts that `detect_layout` tries.
    pub const ALL: [Layout; 4] = [
        Layout {
            marker: MarkerSize::Four,
            endian: Endian::Little,
        },
        Layout {
            marker: MarkerSize::Four,
            endian: Endian::Big,
        },
        Layout {
            marker: MarkerSize::Eight,
            endian: Endian::Little,
        },
        Layout {
            marker: MarkerSize::Eight,
            endian: Endian::Big,
        },
    ];

    /// Builds a layout.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize};
    /// let l = Layout::new(MarkerSize::Four, Endian::Little);
    /// assert_eq!(l.to_string(), "4-byte little-endian markers");
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#layout-new
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub const fn new(marker: MarkerSize, endian: Endian) -> Self {
        Layout { marker, endian }
    }

    fn read_marker(self, b: &[u8]) -> i64 {
        match (self.marker, self.endian) {
            (MarkerSize::Four, Endian::Little) => i64::from(i32::from_le_bytes(arr(b))),
            (MarkerSize::Four, Endian::Big) => i64::from(i32::from_be_bytes(arr(b))),
            (MarkerSize::Eight, Endian::Little) => i64::from_le_bytes(arr(b)),
            (MarkerSize::Eight, Endian::Big) => i64::from_be_bytes(arr(b)),
        }
    }

    fn push_marker(self, out: &mut Vec<u8>, v: i64) {
        // A 4-byte marker only gets values that the writer limits to the `i32` range.
        let v32 = i32::try_from(v).unwrap_or(i32::MAX);
        match (self.marker, self.endian) {
            (MarkerSize::Four, Endian::Little) => out.extend_from_slice(&v32.to_le_bytes()),
            (MarkerSize::Four, Endian::Big) => out.extend_from_slice(&v32.to_be_bytes()),
            (MarkerSize::Eight, Endian::Little) => out.extend_from_slice(&v.to_le_bytes()),
            (MarkerSize::Eight, Endian::Big) => out.extend_from_slice(&v.to_be_bytes()),
        }
    }
}

impl fmt::Display for Layout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let e = match self.endian {
            Endian::Little => "little-endian",
            Endian::Big => "big-endian",
        };
        write!(f, "{}-byte {e} markers", self.marker.bytes())
    }
}

/// Checks that a marker `len` at `pos` fits in a file of `file_len` bytes (data and second marker).
fn check_len(len: u64, pos: u64, m: usize, file_len: u64, record: usize) -> Res<()> {
    if len > file_len {
        return Err(UnformattedError::new(
            UnformattedErrorKind::MarkerTooLarge,
            pos,
            record,
            "the marker is larger than the file",
        ));
    }
    let end = pos.saturating_add(to_u64(m) * 2).saturating_add(len);
    if end > file_len {
        return Err(UnformattedError::new(
            UnformattedErrorKind::Truncated,
            file_len,
            record,
            "the file ends inside the record",
        ));
    }
    Ok(())
}

/// Checks the marker after the data: `len` when the subrecord starts its record, else `-len`.
fn check_after(m2: i64, len: u64, in_record: bool, pos: u64, record: usize) -> Res<()> {
    let want = i64::try_from(len).unwrap_or(i64::MAX);
    let want = if in_record { -want } else { want };
    if m2 == want {
        Ok(())
    } else {
        Err(UnformattedError::new(
            UnformattedErrorKind::MarkerMismatch,
            pos,
            record,
            "the marker after the data differs from the marker before it",
        ))
    }
}

/// Iterator over the records of a sequential file in memory. A record of one part is borrowed; a record of
/// several subrecords is joined into an owned buffer. After an error the iterator ends.
///
/// # Examples
/// ```
/// use ricemath_fortranio::unformatted::{Layout, Records, MarkerSize, Endian};
/// let data = [2, 0, 0, 0, 7, 8, 2, 0, 0, 0];
/// let layout = Layout::new(MarkerSize::Four, Endian::Little);
/// let mut records = Records::new(&data, layout);
/// assert_eq!(&*records.next().unwrap().unwrap(), &[7u8, 8][..]);
/// assert!(records.next().is_none());
/// ```
#[derive(Debug, Clone)]
pub struct Records<'a> {
    data: &'a [u8],
    layout: Layout,
    pos: usize,
    record: usize,
    failed: bool,
}

impl<'a> Records<'a> {
    /// Starts reading at the first byte of `data`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, Records};
    /// let records = Records::new(&[], Layout::new(MarkerSize::Four, Endian::Big));
    /// assert_eq!(records.count(), 0);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#records-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn new(data: &'a [u8], layout: Layout) -> Self {
        Records {
            data,
            layout,
            pos: 0,
            record: 0,
            failed: false,
        }
    }

    /// The byte offset of the next record.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, Records};
    /// let records = Records::new(&[1], Layout::new(MarkerSize::Four, Endian::Big));
    /// assert_eq!(records.position(), 0);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#records-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn position(&self) -> usize {
        self.pos
    }

    /// One subrecord at `self.pos`: (data start, data length, more follow).
    fn sub(&mut self, in_record: bool) -> Res<(usize, usize, bool)> {
        let m = self.layout.marker.bytes();
        let pos = self.pos;
        let file_len = to_u64(self.data.len());
        if self.data.len() - pos < m {
            return Err(UnformattedError::new(
                UnformattedErrorKind::Truncated,
                file_len,
                self.record,
                "the file ends inside a marker",
            ));
        }
        let m1 = self.layout.read_marker(&self.data[pos..]);
        let len64 = m1.unsigned_abs();
        check_len(len64, to_u64(pos), m, file_len, self.record)?;
        // check_len made sure that len fits in the file, so it fits in usize.
        let len = usize::try_from(len64).unwrap_or(0);
        let after = pos + m + len;
        let m2 = self.layout.read_marker(&self.data[after..]);
        check_after(m2, len64, in_record, to_u64(after), self.record)?;
        self.pos = after + m;
        Ok((pos + m, len, m1 < 0))
    }

    fn next_record(&mut self) -> Res<Cow<'a, [u8]>> {
        let data = self.data;
        let (start, len, mut more) = self.sub(false)?;
        if !more {
            return Ok(Cow::Borrowed(&data[start..start + len]));
        }
        let mut joined = data[start..start + len].to_vec();
        while more {
            if self.pos >= data.len() {
                return Err(UnformattedError::new(
                    UnformattedErrorKind::Truncated,
                    to_u64(data.len()),
                    self.record,
                    "the file ends before the last subrecord of the record",
                ));
            }
            let (s, l, mo) = self.sub(true)?;
            joined.extend_from_slice(&data[s..s + l]);
            more = mo;
        }
        Ok(Cow::Owned(joined))
    }
}

impl<'a> Iterator for Records<'a> {
    type Item = Res<Cow<'a, [u8]>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.failed || self.pos >= self.data.len() {
            return None;
        }
        self.record += 1;
        let r = self.next_record();
        if r.is_err() {
            self.failed = true;
        }
        Some(r)
    }
}

/// The default longest subrecord of gfortran (the value of its documentation for `-fmax-subrecord-length`).
pub const DEFAULT_MAX_SUBRECORD: usize = 2_147_483_639;

/// Writes records with markers, as gfortran does, into a buffer.
///
/// # Examples
/// ```
/// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, RecordWriter};
/// let mut w = RecordWriter::new(Layout::new(MarkerSize::Four, Endian::Little)).with_max_subrecord(16);
/// w.write_record(&[0u8; 20]);
/// // markers: -16, 16, 4, -4
/// assert_eq!(w.as_bytes().len(), 20 + 16);
/// assert_eq!(&w.as_bytes()[..4], &(-16i32).to_le_bytes());
/// ```
#[derive(Debug, Clone)]
pub struct RecordWriter {
    layout: Layout,
    max_sub: usize,
    out: Vec<u8>,
}

impl RecordWriter {
    /// A writer with the longest subrecord of gfortran.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, RecordWriter};
    /// let w = RecordWriter::new(Layout::new(MarkerSize::Eight, Endian::Big));
    /// assert!(w.as_bytes().is_empty());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordwriter-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn new(layout: Layout) -> Self {
        RecordWriter {
            layout,
            max_sub: DEFAULT_MAX_SUBRECORD,
            out: Vec::new(),
        }
    }

    /// Sets the longest subrecord (like `-fmax-subrecord-length`). A value of 0 is 1; with 4-byte markers a
    /// value above `i32::MAX` is `i32::MAX`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, RecordWriter};
    /// let w = RecordWriter::new(Layout::new(MarkerSize::Four, Endian::Big)).with_max_subrecord(0);
    /// assert!(w.as_bytes().is_empty());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordwriter-with_max_subrecord
    /// Note: The option name -fmax-subrecord-length is from the gfortran manual, which was not read (read none); the clamp is this crate's rule.
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn with_max_subrecord(mut self, n: usize) -> Self {
        let top = match self.layout.marker {
            MarkerSize::Four => usize::try_from(i32::MAX).unwrap_or(usize::MAX),
            MarkerSize::Eight => usize::try_from(i64::MAX).unwrap_or(usize::MAX),
        };
        self.max_sub = n.clamp(1, top);
        self
    }

    /// Appends one record. A record that is longer than the longest subrecord is split in subrecords.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, RecordWriter};
    /// let mut w = RecordWriter::new(Layout::new(MarkerSize::Four, Endian::Little));
    /// w.write_record(&[1, 2]);
    /// assert_eq!(w.as_bytes(), &[2, 0, 0, 0, 1, 2, 2, 0, 0, 0]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: algorithm.
    /// Method: docs/methods/unformatted.md#recordwriter-write_record
    /// ricemath-fortranio repository (2026), Output of tests/oracle/unfmt.f90 compiled with gfortran 15.2 for 4 layouts (tests/data/unfmt_*.out): unformatted record bytes; tests/data/unfmt_m4le.out, m4be, m8le, m8be; read directly; role: algorithm.
    /// ```
    /// <!-- bibliography:end -->
    pub fn write_record(&mut self, data: &[u8]) {
        if data.is_empty() {
            self.layout.push_marker(&mut self.out, 0);
            self.layout.push_marker(&mut self.out, 0);
            return;
        }
        let count = data.len().div_ceil(self.max_sub);
        for (i, chunk) in data.chunks(self.max_sub).enumerate() {
            let len = i64::try_from(chunk.len()).unwrap_or(i64::MAX);
            let before = if i + 1 < count { -len } else { len };
            let after = if i == 0 { len } else { -len };
            self.layout.push_marker(&mut self.out, before);
            self.out.extend_from_slice(chunk);
            self.layout.push_marker(&mut self.out, after);
        }
    }

    /// The bytes written so far.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, RecordWriter};
    /// let w = RecordWriter::new(Layout::new(MarkerSize::Four, Endian::Little));
    /// assert_eq!(w.as_bytes(), &[] as &[u8]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordwriter-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.out
    }

    /// Returns the bytes written.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, RecordWriter};
    /// let mut w = RecordWriter::new(Layout::new(MarkerSize::Four, Endian::Little));
    /// w.write_record(&[]);
    /// assert_eq!(w.into_bytes(), vec![0u8; 8]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordwriter-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.out
    }

    /// Writes the buffered bytes to `w` and empties the buffer.
    ///
    /// # Errors
    /// The error of the writer.
    ///
    /// # Examples
    /// ```
    /// # #[cfg(feature = "std")] {
    /// use ricemath_fortranio::unformatted::{Endian, Layout, MarkerSize, RecordWriter};
    /// let mut w = RecordWriter::new(Layout::new(MarkerSize::Four, Endian::Little));
    /// w.write_record(&[1]);
    /// let mut sink = Vec::new();
    /// w.flush_to(&mut sink).unwrap();
    /// assert_eq!(sink.len(), 9);
    /// # }
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordwriter-flush_to
    /// ```
    /// <!-- bibliography:end -->
    #[cfg(feature = "std")]
    pub fn flush_to<W: std::io::Write>(&mut self, w: &mut W) -> std::io::Result<()> {
        w.write_all(&self.out)?;
        self.out.clear();
        Ok(())
    }
}

/// The answer of [`detect_layout`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detection {
    /// Exactly one layout fits.
    One(Layout),
    /// Several layouts fit (for example a file of empty records); the caller decides.
    Several(Vec<Layout>),
    /// No layout fits.
    NoMatch,
}

fn fits(first: &[u8], file_len: u64, layout: Layout) -> bool {
    let m = layout.marker.bytes();
    let mut pos = 0usize;
    let mut in_record = false;
    let mut checked = 0usize;
    loop {
        if pos == first.len() {
            if to_u64(pos) >= file_len && in_record {
                return false;
            }
            break;
        }
        if first.len() - pos < m {
            if to_u64(first.len()) >= file_len {
                return false;
            }
            break;
        }
        let m1 = layout.read_marker(&first[pos..]);
        let len = m1.unsigned_abs();
        if check_len(len, to_u64(pos), m, file_len, 0).is_err() {
            return false;
        }
        checked += 1;
        let end = to_u64(pos) + to_u64(m) * 2 + len;
        if end > to_u64(first.len()) {
            break; // the second marker is not in the bytes given
        }
        let after = pos + m + usize::try_from(len).unwrap_or(0);
        if check_after(layout.read_marker(&first[after..]), len, in_record, 0, 0).is_err() {
            return false;
        }
        in_record = m1 < 0;
        pos = after + m;
    }
    checked > 0
}

/// Finds the layout of a sequential file from its first bytes and its length. A layout is accepted when the
/// markers of the records in `first` agree and every marker fits in the file. When `first` is the whole
/// file, it also checks that the last record is complete.
///
/// # Examples
/// ```
/// use ricemath_fortranio::unformatted::{detect_layout, Detection, Endian, Layout, MarkerSize};
/// let data = [2, 0, 0, 0, 7, 8, 2, 0, 0, 0];
/// let want = Layout::new(MarkerSize::Four, Endian::Little);
/// assert_eq!(detect_layout(&data, 10), Detection::One(want));
/// assert_eq!(detect_layout(&[1, 2, 3], 3), Detection::NoMatch);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: algorithm.
/// Method: docs/methods/unformatted.md#detect_layout
/// ricemath-fortranio repository (2026), Output of tests/oracle/unfmt.f90 compiled with gfortran 15.2 for 4 layouts (tests/data/unfmt_*.out): unformatted record bytes; tests/data/unfmt_m4le.out, m4be, m8le, m8be; read directly; role: algorithm.
/// Note: The test of a layout is this crate's rule; the oracle data give the four layouts.
/// ```
/// <!-- bibliography:end -->
#[must_use]
pub fn detect_layout(first: &[u8], file_len: u64) -> Detection {
    let mut found: Vec<Layout> = Layout::ALL
        .iter()
        .copied()
        .filter(|l| fits(first, file_len, *l))
        .collect();
    match found.len() {
        0 => Detection::NoMatch,
        1 => Detection::One(found.remove(0)),
        _ => Detection::Several(found),
    }
}

/// A file with fixed-length records and no markers (`ACCESS='DIRECT'`).
///
/// The length of a record is in units. With gfortran a unit is 1 byte; some compilers count 4-byte words
/// (`unit_bytes` 4). Record `n` (from 1) starts at byte `(n - 1) * record_length * unit_bytes`.
///
/// # Examples
/// ```
/// use ricemath_fortranio::unformatted::DirectFile;
/// let d = DirectFile::new(16);
/// assert_eq!(d.offset(2).unwrap(), 16);
/// assert_eq!(DirectFile { record_length: 4, unit_bytes: 4 }.offset(3).unwrap(), 32);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectFile {
    /// The length of one record in units.
    pub record_length: usize,
    /// The bytes in one unit (1 for gfortran; 4 for compilers that count words).
    pub unit_bytes: usize,
}

impl DirectFile {
    /// A direct file with a record length in bytes.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::DirectFile;
    /// assert_eq!(DirectFile::new(8).record_length, 8);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#directfile-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub const fn new(record_length: usize) -> Self {
        DirectFile {
            record_length,
            unit_bytes: 1,
        }
    }

    /// The length of a record in bytes, or `None` when it does not fit.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::DirectFile;
    /// assert_eq!(DirectFile { record_length: 3, unit_bytes: 4 }.record_bytes(), Some(12));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#directfile-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn record_bytes(&self) -> Option<usize> {
        self.record_length.checked_mul(self.unit_bytes)
    }

    /// The byte offset of record `n`.
    ///
    /// # Errors
    /// `BadRecordNumber` for `n` = 0 or an offset that does not fit in 64 bits.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::DirectFile;
    /// assert!(DirectFile::new(8).offset(0).is_err());
    /// assert_eq!(DirectFile::new(8).offset(1).unwrap(), 0);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#directfile-offset
    /// ```
    /// <!-- bibliography:end -->
    pub fn offset(&self, n: u64) -> Res<u64> {
        let bad = || {
            UnformattedError::new(
                UnformattedErrorKind::BadRecordNumber,
                0,
                usize::try_from(n).unwrap_or(usize::MAX),
                "the record number is 0 or too large",
            )
        };
        let size = self.record_bytes().ok_or_else(bad)?;
        n.checked_sub(1)
            .and_then(|k| k.checked_mul(to_u64(size)))
            .ok_or_else(bad)
    }

    /// Record `n` of a file in memory.
    ///
    /// # Errors
    /// `BadRecordNumber`, or `Truncated` when the file ends before the end of the record.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::DirectFile;
    /// let data = [1u8, 2, 3, 4];
    /// assert_eq!(DirectFile::new(2).record(&data, 2).unwrap(), &[3u8, 4][..]);
    /// assert!(DirectFile::new(2).record(&data, 3).is_err());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#directfile-record
    /// ```
    /// <!-- bibliography:end -->
    pub fn record<'a>(&self, data: &'a [u8], n: u64) -> Res<&'a [u8]> {
        let start = self.offset(n)?;
        let size = self.record_bytes().unwrap_or(0);
        let rec = usize::try_from(n).unwrap_or(usize::MAX);
        let end = start.saturating_add(to_u64(size));
        if end > to_u64(data.len()) {
            return Err(UnformattedError::new(
                UnformattedErrorKind::Truncated,
                to_u64(data.len()),
                rec,
                "the file ends before the end of the record",
            ));
        }
        // start <= end <= data.len(), so both fit in usize.
        let s = usize::try_from(start).unwrap_or(0);
        Ok(&data[s..s + size])
    }

    /// The number of whole records in a file of `file_len` bytes.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::DirectFile;
    /// assert_eq!(DirectFile::new(16).record_count(40), 2);
    /// assert_eq!(DirectFile::new(0).record_count(40), 0);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#directfile-record_count
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn record_count(&self, file_len: u64) -> u64 {
        match self.record_bytes() {
            Some(s) if s > 0 => file_len / to_u64(s),
            _ => 0,
        }
    }

    /// Writes record `n` into `out`: the data, then zero bytes up to the record length. The buffer grows with
    /// zero bytes when `n` is past its end.
    ///
    /// # Errors
    /// `BadRecordNumber`, or `Limit` when the data is longer than the record.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::DirectFile;
    /// let mut out = Vec::new();
    /// DirectFile::new(4).write_record(&mut out, 2, &[9, 9]).unwrap();
    /// assert_eq!(out, vec![0, 0, 0, 0, 9, 9, 0, 0]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#directfile-write_record
    /// ```
    /// <!-- bibliography:end -->
    pub fn write_record(&self, out: &mut Vec<u8>, n: u64, data: &[u8]) -> Res<()> {
        let start = self.offset(n)?;
        let size = self.record_bytes().unwrap_or(0);
        let rec = usize::try_from(n).unwrap_or(usize::MAX);
        if data.len() > size {
            return Err(UnformattedError::new(
                UnformattedErrorKind::Limit,
                0,
                rec,
                "the data is longer than the record",
            ));
        }
        let (Ok(s), Some(end)) = (
            usize::try_from(start),
            usize::try_from(start)
                .ok()
                .and_then(|s| s.checked_add(size)),
        ) else {
            return Err(UnformattedError::new(
                UnformattedErrorKind::Limit,
                start,
                rec,
                "the offset does not fit in memory",
            ));
        };
        if out.len() < end {
            if end > MAX_DIRECT_BYTES || out.try_reserve(end - out.len()).is_err() {
                return Err(UnformattedError::new(
                    UnformattedErrorKind::Limit,
                    start,
                    rec,
                    "the offset does not fit in memory",
                ));
            }
            out.resize(end, 0);
        }
        out[s..s + data.len()].copy_from_slice(data);
        out[s + data.len()..end].fill(0);
        Ok(())
    }

    /// Reads record `n` from a file without loading the rest.
    ///
    /// # Errors
    /// `BadRecordNumber`, `Truncated` when the file is too short, `Io` for a reader error.
    ///
    /// # Examples
    /// ```
    /// # #[cfg(feature = "std")] {
    /// use ricemath_fortranio::unformatted::DirectFile;
    /// let mut file = std::io::Cursor::new(vec![1u8, 2, 3, 4]);
    /// assert_eq!(DirectFile::new(2).read_from(&mut file, 2).unwrap(), vec![3, 4]);
    /// # }
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: same-as.
    /// Same method as `DirectFile::record`.
    /// Note: Reads one record from a reader instead of a slice; the same offset rule.
    /// ```
    /// <!-- bibliography:end -->
    #[cfg(feature = "std")]
    pub fn read_from<R: std::io::Read + std::io::Seek>(&self, r: &mut R, n: u64) -> Res<Vec<u8>> {
        let start = self.offset(n)?;
        let size = self.record_bytes().unwrap_or(0);
        let rec = usize::try_from(n).unwrap_or(usize::MAX);
        let io = |_: std::io::Error| {
            UnformattedError::new(UnformattedErrorKind::Io, start, rec, "the reader failed")
        };
        let file_len = r.seek(std::io::SeekFrom::End(0)).map_err(io)?;
        if start.saturating_add(to_u64(size)) > file_len {
            return Err(UnformattedError::new(
                UnformattedErrorKind::Truncated,
                file_len,
                rec,
                "the file ends before the end of the record",
            ));
        }
        r.seek(std::io::SeekFrom::Start(start)).map_err(io)?;
        let mut buf = alloc::vec![0u8; size];
        r.read_exact(&mut buf).map_err(io)?;
        Ok(buf)
    }
}

/// Sequential records of a file, read one by one from a `Read + Seek` value. The file is not loaded whole;
/// one record (joined) is in memory at a time, and its size is checked against the file length first.
///
/// # Examples
/// ```
/// # #[cfg(feature = "std")] {
/// use ricemath_fortranio::unformatted::{Endian, FileRecords, Layout, MarkerSize};
/// let data = vec![1, 0, 0, 0, 5, 1, 0, 0, 0];
/// let layout = Layout::new(MarkerSize::Four, Endian::Little);
/// let mut f = FileRecords::new(std::io::Cursor::new(data), layout).unwrap();
/// assert_eq!(f.next().unwrap().unwrap(), vec![5]);
/// assert!(f.next().is_none());
/// # }
/// ```
#[cfg(feature = "std")]
#[derive(Debug)]
pub struct FileRecords<R> {
    reader: R,
    layout: Layout,
    pos: u64,
    len: u64,
    record: usize,
    failed: bool,
}

#[cfg(feature = "std")]
impl<R: std::io::Read + std::io::Seek> FileRecords<R> {
    /// Starts at the beginning of the file.
    ///
    /// # Errors
    /// The error of the reader when it cannot seek.
    ///
    /// # Examples
    /// ```
    /// # #[cfg(feature = "std")] {
    /// use ricemath_fortranio::unformatted::{Endian, FileRecords, Layout, MarkerSize};
    /// let f = FileRecords::new(std::io::Cursor::new(Vec::new()), Layout::new(MarkerSize::Four, Endian::Big));
    /// assert!(f.is_ok());
    /// # }
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#filerecords-accessors
    /// ```
    /// <!-- bibliography:end -->
    pub fn new(mut reader: R, layout: Layout) -> std::io::Result<Self> {
        let len = reader.seek(std::io::SeekFrom::End(0))?;
        reader.seek(std::io::SeekFrom::Start(0))?;
        Ok(FileRecords {
            reader,
            layout,
            pos: 0,
            len,
            record: 0,
            failed: false,
        })
    }

    fn io_err(&self) -> UnformattedError {
        UnformattedError::new(
            UnformattedErrorKind::Io,
            self.pos,
            self.record,
            "the reader failed",
        )
    }

    fn marker(&mut self) -> Res<i64> {
        let m = self.layout.marker.bytes();
        if self.len - self.pos < to_u64(m) {
            return Err(UnformattedError::new(
                UnformattedErrorKind::Truncated,
                self.len,
                self.record,
                "the file ends inside a marker",
            ));
        }
        let mut b = [0u8; 8];
        self.reader
            .read_exact(&mut b[..m])
            .map_err(|_| self.io_err())?;
        Ok(self.layout.read_marker(&b[..m]))
    }

    fn sub(&mut self, in_record: bool, out: &mut Vec<u8>) -> Res<bool> {
        let m = self.layout.marker.bytes();
        let start = self.pos;
        let m1 = self.marker()?;
        let len = m1.unsigned_abs();
        check_len(len, start, m, self.len, self.record)?;
        // check_len made sure that len is at most the file length, which fits in memory when it is read.
        let n = usize::try_from(len).map_err(|_| {
            UnformattedError::new(
                UnformattedErrorKind::Limit,
                start,
                self.record,
                "the subrecord does not fit in memory",
            )
        })?;
        let old = out.len();
        out.resize(old + n, 0);
        self.reader
            .read_exact(&mut out[old..])
            .map_err(|_| self.io_err())?;
        self.pos = start + to_u64(m) + len;
        let m2 = self.marker()?;
        check_after(m2, len, in_record, self.pos, self.record)?;
        self.pos += to_u64(m);
        Ok(m1 < 0)
    }

    fn next_record(&mut self) -> Res<Vec<u8>> {
        let mut out = Vec::new();
        let mut more = self.sub(false, &mut out)?;
        while more {
            if self.pos >= self.len {
                return Err(UnformattedError::new(
                    UnformattedErrorKind::Truncated,
                    self.len,
                    self.record,
                    "the file ends before the last subrecord of the record",
                ));
            }
            more = self.sub(true, &mut out)?;
        }
        Ok(out)
    }
}

#[cfg(feature = "std")]
impl<R: std::io::Read + std::io::Seek> Iterator for FileRecords<R> {
    type Item = Res<Vec<u8>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.failed || self.pos >= self.len {
            return None;
        }
        self.record += 1;
        let r = self.next_record();
        if r.is_err() {
            self.failed = true;
        }
        Some(r)
    }
}

/// A number type that a record holds. Implemented for `i8`, `i16`, `i32`, `i64`, `f32` and `f64`.
pub trait Element: Sized + Copy {
    /// The size in bytes.
    const SIZE: usize;
    /// Decodes a value from `SIZE` bytes (fewer bytes give a value from zero-filled bytes).
    fn decode(b: &[u8], endian: Endian) -> Self;
    /// Appends the bytes of the value.
    fn encode(self, endian: Endian, out: &mut Vec<u8>);
}

macro_rules! element {
    ($($t:ty),*) => {$(
        impl Element for $t {
            const SIZE: usize = core::mem::size_of::<$t>();
            fn decode(b: &[u8], endian: Endian) -> Self {
                match endian {
                    Endian::Little => <$t>::from_le_bytes(arr(b)),
                    Endian::Big => <$t>::from_be_bytes(arr(b)),
                }
            }
            fn encode(self, endian: Endian, out: &mut Vec<u8>) {
                match endian {
                    Endian::Little => out.extend_from_slice(&self.to_le_bytes()),
                    Endian::Big => out.extend_from_slice(&self.to_be_bytes()),
                }
            }
        }
    )*};
}
element!(i8, i16, i32, i64, f32, f64);

/// Decodes the items of one record (or of a stream file: a cursor over the bytes). Errors have the byte
/// position in the data and the record number set with [`RecordReader::for_record`].
///
/// # Examples
/// ```
/// use ricemath_fortranio::unformatted::{Endian, RecordReader};
/// let bytes = [7, 0, 0, 0, 0, 0, 0xC0, 0x3F];
/// let mut r = RecordReader::new(&bytes, Endian::Little);
/// assert_eq!(r.get::<i32>().unwrap(), 7);
/// assert_eq!(r.get::<f32>().unwrap(), 1.5);
/// r.finish().unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct RecordReader<'a> {
    data: &'a [u8],
    pos: usize,
    endian: Endian,
    record: usize,
}

/// A cursor over a stream file in memory: the same type as [`RecordReader`], with [`RecordReader::seek`].
pub type StreamCursor<'a> = RecordReader<'a>;

impl<'a> RecordReader<'a> {
    /// Starts at the first byte.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// assert_eq!(RecordReader::new(&[1, 2], Endian::Big).remaining(), 2);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn new(data: &'a [u8], endian: Endian) -> Self {
        RecordReader {
            data,
            pos: 0,
            endian,
            record: 0,
        }
    }

    /// Sets the record number that the errors carry.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// let mut r = RecordReader::new(&[], Endian::Big).for_record(3);
    /// assert_eq!(r.get::<i8>().unwrap_err().record, 3);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn for_record(mut self, record: usize) -> Self {
        self.record = record;
        self
    }

    /// The offset of the next byte.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// assert_eq!(RecordReader::new(&[1], Endian::Big).position(), 0);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn position(&self) -> usize {
        self.pos
    }

    /// The number of bytes that are not read yet.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// assert_eq!(RecordReader::new(&[1, 2, 3], Endian::Big).remaining(), 3);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    /// Moves to the offset `pos` (stream access).
    ///
    /// # Errors
    /// `EndOfRecord` when `pos` is past the end of the data.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// let mut r = RecordReader::new(&[1, 2, 3], Endian::Big);
    /// r.seek(2).unwrap();
    /// assert_eq!(r.get::<i8>().unwrap(), 3);
    /// assert!(r.seek(4).is_err());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-seek
    /// ```
    /// <!-- bibliography:end -->
    pub fn seek(&mut self, pos: usize) -> Res<()> {
        if pos > self.data.len() {
            return Err(self.end_error());
        }
        self.pos = pos;
        Ok(())
    }

    fn end_error(&self) -> UnformattedError {
        UnformattedError::new(
            UnformattedErrorKind::EndOfRecord,
            to_u64(self.pos),
            self.record,
            "the record has no more bytes",
        )
    }

    /// The next `n` bytes.
    ///
    /// # Errors
    /// `EndOfRecord` when fewer than `n` bytes are left.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// let mut r = RecordReader::new(&[1, 2, 3], Endian::Big);
    /// assert_eq!(r.bytes(2).unwrap(), &[1, 2]);
    /// assert!(r.bytes(2).is_err());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-bytes
    /// ```
    /// <!-- bibliography:end -->
    pub fn bytes(&mut self, n: usize) -> Res<&'a [u8]> {
        if n > self.remaining() {
            return Err(self.end_error());
        }
        let b = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(b)
    }

    /// Reads one number of type `T` (`i8`, `i16`, `i32`, `i64`, `f32` or `f64`).
    ///
    /// # Errors
    /// `EndOfRecord` at the end of the data.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// let mut r = RecordReader::new(&[0, 0, 0, 5], Endian::Big);
    /// assert_eq!(r.get::<i32>().unwrap(), 5);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: algorithm.
    /// Method: docs/methods/unformatted.md#recordreader-get
    /// ricemath-fortranio repository (2026), Output of tests/oracle/unfmt.f90 compiled with gfortran 15.2 for 4 layouts (tests/data/unfmt_*.out): unformatted record bytes; tests/data/unfmt_m4le.out, m4be, m8le, m8be; read directly; role: algorithm.
    /// ```
    /// <!-- bibliography:end -->
    pub fn get<T: Element>(&mut self) -> Res<T> {
        let b = self.bytes(T::SIZE)?;
        Ok(T::decode(b, self.endian))
    }

    /// Reads `count` numbers of type `T`. The size is checked before memory is used.
    ///
    /// # Errors
    /// `EndOfRecord` when the data is too short.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// let mut r = RecordReader::new(&[1, 0, 2, 0], Endian::Little);
    /// assert_eq!(r.get_array::<i16>(2).unwrap(), vec![1, 2]);
    /// assert!(RecordReader::new(&[], Endian::Little).get_array::<i64>(usize::MAX).is_err());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: same-as.
    /// Same method as `RecordReader::get`.
    /// ```
    /// <!-- bibliography:end -->
    pub fn get_array<T: Element>(&mut self, count: usize) -> Res<Vec<T>> {
        let total = count.checked_mul(T::SIZE).ok_or_else(|| self.end_error())?;
        let b = self.bytes(total)?;
        Ok(b.chunks_exact(T::SIZE)
            .map(|c| T::decode(c, self.endian))
            .collect())
    }

    /// Reads a complex number: the real part, then the imaginary part. Use `f32` for `COMPLEX(4)` and `f64`
    /// for `COMPLEX(8)`.
    ///
    /// # Errors
    /// `EndOfRecord` at the end of the data.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// let mut r = RecordReader::new(&[0, 0, 0x80, 0x3F, 0, 0, 0, 0xC0], Endian::Little);
    /// assert_eq!(r.complex::<f32>().unwrap(), (1.0, -2.0));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: same-as.
    /// Same method as `RecordReader::get`.
    /// ```
    /// <!-- bibliography:end -->
    pub fn complex<T: Element>(&mut self) -> Res<(T, T)> {
        Ok((self.get()?, self.get()?))
    }

    /// Reads a logical of `kind` bytes (1, 2, 4 or 8). 0 is false; any other value is true.
    ///
    /// # Errors
    /// `BadValue` for another kind, `EndOfRecord` at the end of the data.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// let mut r = RecordReader::new(&[1, 0, 0, 0, 0, 0, 0, 0], Endian::Little);
    /// assert!(r.logical(4).unwrap());
    /// assert!(!r.logical(4).unwrap());
    /// assert!(r.logical(3).is_err());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-logical
    /// ```
    /// <!-- bibliography:end -->
    pub fn logical(&mut self, kind: u8) -> Res<bool> {
        if !matches!(kind, 1 | 2 | 4 | 8) {
            return Err(UnformattedError::new(
                UnformattedErrorKind::BadValue,
                to_u64(self.pos),
                self.record,
                "a logical has 1, 2, 4 or 8 bytes",
            ));
        }
        let b = self.bytes(usize::from(kind))?;
        Ok(b.iter().any(|x| *x != 0))
    }

    /// Reads `n` bytes as text.
    ///
    /// # Errors
    /// `EndOfRecord`, or `BadValue` when the bytes are not UTF-8 (use [`RecordReader::bytes`] then).
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// assert_eq!(RecordReader::new(b"abc", Endian::Big).text(2).unwrap(), "ab");
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-text
    /// ```
    /// <!-- bibliography:end -->
    pub fn text(&mut self, n: usize) -> Res<&'a str> {
        let at = to_u64(self.pos);
        let b = self.bytes(n)?;
        core::str::from_utf8(b).map_err(|_| {
            UnformattedError::new(
                UnformattedErrorKind::BadValue,
                at,
                self.record,
                "the text is not UTF-8",
            )
        })
    }

    /// Fails when bytes are left.
    ///
    /// # Errors
    /// `BytesLeft` with the position of the first byte that no item used.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordReader};
    /// let mut r = RecordReader::new(&[1, 2], Endian::Big);
    /// r.get::<i8>().unwrap();
    /// assert_eq!(r.finish().unwrap_err().position, 1);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-finish
    /// ```
    /// <!-- bibliography:end -->
    pub fn finish(&self) -> Res<()> {
        if self.remaining() == 0 {
            Ok(())
        } else {
            Err(UnformattedError::new(
                UnformattedErrorKind::BytesLeft,
                to_u64(self.pos),
                self.record,
                "bytes are left in the record",
            ))
        }
    }

    /// Reads the items of a layout (see [`parse_layout`]) and gives at most `max_values` values. Text is
    /// converted with replacement of bytes that are not UTF-8.
    ///
    /// # Errors
    /// `EndOfRecord` when the record is shorter than the layout asks.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{parse_layout, Endian, RecordReader};
    /// use ricemath_fortranio::value::Value;
    /// let specs = parse_layout("i1, 2*a1").unwrap();
    /// let mut r = RecordReader::new(&[5, b'x', b'y'], Endian::Little);
    /// let v = r.read_fields(&specs, 10).unwrap();
    /// assert_eq!(v, vec![Value::Int(5), Value::Text("x".into()), Value::Text("y".into())]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordreader-read_fields
    /// ```
    /// <!-- bibliography:end -->
    pub fn read_fields(&mut self, specs: &[FieldSpec], max_values: usize) -> Res<Vec<Value>> {
        let mut out = Vec::new();
        for spec in specs {
            for _ in 0..spec.repeat {
                if out.len() >= max_values {
                    return Ok(out);
                }
                out.push(self.one(spec.field)?);
            }
        }
        Ok(out)
    }

    fn one(&mut self, f: Field) -> Res<Value> {
        Ok(match f {
            Field::Int(1) => Value::Int(i64::from(self.get::<i8>()?)),
            Field::Int(2) => Value::Int(i64::from(self.get::<i16>()?)),
            Field::Int(4) => Value::Int(i64::from(self.get::<i32>()?)),
            Field::Int(_) => Value::Int(self.get::<i64>()?),
            Field::Real(4) => Value::Real4(self.get()?),
            Field::Real(_) => Value::Real8(self.get()?),
            Field::Complex(4) => {
                let (a, b) = self.complex::<f32>()?;
                Value::Complex4(a, b)
            }
            Field::Complex(_) => {
                let (a, b) = self.complex::<f64>()?;
                Value::Complex8(a, b)
            }
            Field::Logical(k) => Value::Logical(self.logical(k)?),
            Field::Text(n) => Value::Text(String::from_utf8_lossy(self.bytes(n)?).into_owned()),
        })
    }
}

/// Builds the bytes of one record: the opposite of [`RecordReader`].
///
/// # Examples
/// ```
/// use ricemath_fortranio::unformatted::{Endian, RecordEncoder};
/// let mut e = RecordEncoder::new(Endian::Big);
/// e.put(7i32).put_text("ab", 3);
/// assert_eq!(e.as_bytes(), &[0, 0, 0, 7, b'a', b'b', b' ']);
/// ```
#[derive(Debug, Clone)]
pub struct RecordEncoder {
    out: Vec<u8>,
    endian: Endian,
}

impl RecordEncoder {
    /// An empty record.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordEncoder};
    /// assert!(RecordEncoder::new(Endian::Little).as_bytes().is_empty());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordencoder-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn new(endian: Endian) -> Self {
        RecordEncoder {
            out: Vec::new(),
            endian,
        }
    }

    /// Appends a number.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordEncoder};
    /// let mut e = RecordEncoder::new(Endian::Little);
    /// e.put(1.5f32);
    /// assert_eq!(e.as_bytes(), &[0, 0, 0xC0, 0x3F]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: algorithm.
    /// Method: docs/methods/unformatted.md#recordencoder-put
    /// ricemath-fortranio repository (2026), Output of tests/oracle/unfmt.f90 compiled with gfortran 15.2 for 4 layouts (tests/data/unfmt_*.out): unformatted record bytes; tests/data/unfmt_m4le.out, m4be, m8le, m8be; read directly; role: algorithm.
    /// ```
    /// <!-- bibliography:end -->
    pub fn put<T: Element>(&mut self, v: T) -> &mut Self {
        v.encode(self.endian, &mut self.out);
        self
    }

    /// Appends an array of numbers.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordEncoder};
    /// let mut e = RecordEncoder::new(Endian::Big);
    /// e.put_slice(&[1i16, 2]);
    /// assert_eq!(e.as_bytes(), &[0, 1, 0, 2]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: same-as.
    /// Same method as `RecordEncoder::put`.
    /// ```
    /// <!-- bibliography:end -->
    pub fn put_slice<T: Element>(&mut self, v: &[T]) -> &mut Self {
        for x in v {
            self.put(*x);
        }
        self
    }

    /// Appends a complex number (`f32` for `COMPLEX(4)`, `f64` for `COMPLEX(8)`).
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordEncoder};
    /// let mut e = RecordEncoder::new(Endian::Big);
    /// e.put_complex(1.0f32, 2.0f32);
    /// assert_eq!(e.as_bytes().len(), 8);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: same-as.
    /// Same method as `RecordEncoder::put`.
    /// ```
    /// <!-- bibliography:end -->
    pub fn put_complex<T: Element>(&mut self, re: T, im: T) -> &mut Self {
        self.put(re).put(im)
    }

    /// Appends a logical of `kind` bytes (1, 2, 4 or 8): 1 for true, 0 for false.
    ///
    /// # Errors
    /// `BadValue` for another kind.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordEncoder};
    /// let mut e = RecordEncoder::new(Endian::Big);
    /// e.put_logical(2, true).unwrap();
    /// assert_eq!(e.as_bytes(), &[0, 1]);
    /// assert!(e.put_logical(5, true).is_err());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordencoder-put_logical
    /// ```
    /// <!-- bibliography:end -->
    pub fn put_logical(&mut self, kind: u8, v: bool) -> Res<&mut Self> {
        if !matches!(kind, 1 | 2 | 4 | 8) {
            return Err(UnformattedError::new(
                UnformattedErrorKind::BadValue,
                to_u64(self.out.len()),
                0,
                "a logical has 1, 2, 4 or 8 bytes",
            ));
        }
        let n = usize::from(kind);
        let start = self.out.len();
        self.out.resize(start + n, 0);
        let at = match self.endian {
            Endian::Little => start,
            Endian::Big => start + n - 1,
        };
        self.out[at] = u8::from(v);
        Ok(self)
    }

    /// Appends text of exactly `width` bytes: cut at `width`, or filled with blanks (as a Fortran assignment).
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordEncoder};
    /// let mut e = RecordEncoder::new(Endian::Big);
    /// e.put_text("abcd", 2);
    /// assert_eq!(e.as_bytes(), b"ab");
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordencoder-put_text
    /// ```
    /// <!-- bibliography:end -->
    pub fn put_text(&mut self, text: &str, width: usize) -> &mut Self {
        let b = text.as_bytes();
        let n = b.len().min(width);
        self.out.extend_from_slice(&b[..n]);
        self.out.resize(self.out.len() + (width - n), b' ');
        self
    }

    /// The bytes so far.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordEncoder};
    /// assert_eq!(RecordEncoder::new(Endian::Big).as_bytes(), &[] as &[u8]);
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordencoder-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.out
    }

    /// Returns the bytes of the record.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::unformatted::{Endian, RecordEncoder};
    /// assert!(RecordEncoder::new(Endian::Big).into_bytes().is_empty());
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/unformatted.md#recordencoder-accessors
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.out
    }
}

/// The type of one item of a layout text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// `i1`, `i2`, `i4`, `i8`: an integer of that many bytes.
    Int(u8),
    /// `r4`, `r8`: a real.
    Real(u8),
    /// `c4`, `c8`: a complex whose parts have that many bytes.
    Complex(u8),
    /// `l1`, `l2`, `l4`, `l8`: a logical of that many bytes.
    Logical(u8),
    /// `aN`: text of `N` bytes.
    Text(usize),
}

/// An item of a layout text with its repeat count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldSpec {
    /// How many times the item comes.
    pub repeat: usize,
    /// The item.
    pub field: Field,
}

/// The most bytes that `DirectFile::write_record` makes in memory; more is an error of kind `Limit`.
pub const MAX_DIRECT_BYTES: usize = 1 << 28;

/// The most items in a layout text, and the biggest repeat count.
pub const MAX_LAYOUT_ITEMS: usize = 4096;
/// The biggest repeat count in a layout text.
pub const MAX_REPEAT: usize = 1_000_000;

/// Parses a layout text such as `i4, 3*r8`: items `i1 i2 i4 i8`, `r4 r8`, `c4 c8`, `l1 l2 l4 l8` and `aN`, with
/// an optional repeat count `n*`, separated by commas. Letters are not case sensitive.
///
/// # Errors
/// `BadLayout` with the byte offset of the item, or `Limit` for more than [`MAX_LAYOUT_ITEMS`] items or a
/// repeat count above [`MAX_REPEAT`].
///
/// # Examples
/// ```
/// use ricemath_fortranio::unformatted::{parse_layout, Field};
/// let specs = parse_layout("i4, 3*r8").unwrap();
/// assert_eq!(specs[1].repeat, 3);
/// assert_eq!(specs[1].field, Field::Real(8));
/// assert_eq!(parse_layout("i3").unwrap_err().position, 0);
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: definition.
/// Method: docs/methods/unformatted.md#parse_layout
/// ```
/// <!-- bibliography:end -->
pub fn parse_layout(text: &str) -> Res<Vec<FieldSpec>> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    for piece in text.split(',') {
        let at = to_u64(offset + (piece.len() - piece.trim_start().len()));
        offset += piece.len() + 1;
        let item = piece.trim();
        if out.len() >= MAX_LAYOUT_ITEMS {
            return Err(UnformattedError::new(
                UnformattedErrorKind::Limit,
                at,
                0,
                "too many items in the layout",
            ));
        }
        let bad = |why: &str| UnformattedError::new(UnformattedErrorKind::BadLayout, at, 0, why);
        let (rep, kind) = match item.split_once('*') {
            Some((r, k)) => {
                let n: usize = r
                    .trim()
                    .parse()
                    .map_err(|_| bad("the repeat count is not a number"))?;
                if n == 0 {
                    return Err(bad("the repeat count is 0"));
                }
                if n > MAX_REPEAT {
                    return Err(UnformattedError::new(
                        UnformattedErrorKind::Limit,
                        at,
                        0,
                        "the repeat count is too large",
                    ));
                }
                (n, k.trim())
            }
            None => (1, item),
        };
        let mut chars = kind.chars();
        let letter = chars.next().map(|c| c.to_ascii_lowercase());
        let size: u32 = chars
            .as_str()
            .parse()
            .map_err(|_| bad("the item needs a letter and a size, for example i4"))?;
        let small = u8::try_from(size).unwrap_or(0);
        let field = match (letter, small) {
            (Some('i'), 1 | 2 | 4 | 8) => Field::Int(small),
            (Some('r'), 4 | 8) => Field::Real(small),
            (Some('c'), 4 | 8) => Field::Complex(small),
            (Some('l'), 1 | 2 | 4 | 8) => Field::Logical(small),
            (Some('a'), _) if size > 0 => Field::Text(usize::try_from(size).unwrap_or(0)),
            _ => return Err(bad("unknown item or size")),
        };
        out.push(FieldSpec { repeat: rep, field });
    }
    Ok(out)
}
