//! Values read from or written to Fortran text, and the error type of this crate.

use alloc::string::String;
use core::fmt;

/// A value of a Fortran item that this crate reads or writes.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// An integer.
    Int(i64),
    /// An integer of 4 bytes.
    Int4(i32),
    /// A default real (`REAL(4)`).
    Real4(f32),
    /// A double precision real (`REAL(8)`).
    Real8(f64),
    /// A default complex: real part, imaginary part.
    Complex4(f32, f32),
    /// A double precision complex: real part, imaginary part.
    Complex8(f64, f64),
    /// A logical.
    Logical(bool),
    /// A character value.
    Text(String),
}

/// Like [`Value`], but the text is borrowed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValueRef<'a> {
    /// An integer.
    Int(i64),
    /// An integer of 4 bytes.
    Int4(i32),
    /// A default real.
    Real4(f32),
    /// A double precision real.
    Real8(f64),
    /// A default complex.
    Complex4(f32, f32),
    /// A double precision complex.
    Complex8(f64, f64),
    /// A logical.
    Logical(bool),
    /// A character value, borrowed.
    Text(&'a str),
}

impl ValueRef<'_> {
    /// Copies the value, and its text, into a [`Value`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::value::{Value, ValueRef};
    /// assert_eq!(ValueRef::Text("ab").to_value(), Value::Text("ab".into()));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/value.md#valueref-to_value
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn to_value(&self) -> Value {
        match *self {
            ValueRef::Int(v) => Value::Int(v),
            ValueRef::Int4(v) => Value::Int4(v),
            ValueRef::Real4(v) => Value::Real4(v),
            ValueRef::Real8(v) => Value::Real8(v),
            ValueRef::Complex4(a, b) => Value::Complex4(a, b),
            ValueRef::Complex8(a, b) => Value::Complex8(a, b),
            ValueRef::Logical(v) => Value::Logical(v),
            ValueRef::Text(t) => Value::Text(String::from(t)),
        }
    }
}

impl Value {
    /// Borrows the value as a [`ValueRef`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_fortranio::value::{Value, ValueRef};
    /// assert_eq!(Value::Int(3).as_ref(), ValueRef::Int(3));
    /// ```
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/value.md#value-as_ref
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn as_ref(&self) -> ValueRef<'_> {
        match self {
            Value::Int(v) => ValueRef::Int(*v),
            Value::Int4(v) => ValueRef::Int4(*v),
            Value::Real4(v) => ValueRef::Real4(*v),
            Value::Real8(v) => ValueRef::Real8(*v),
            Value::Complex4(a, b) => ValueRef::Complex4(*a, *b),
            Value::Complex8(a, b) => ValueRef::Complex8(*a, *b),
            Value::Logical(v) => ValueRef::Logical(*v),
            Value::Text(t) => ValueRef::Text(t),
        }
    }
}

/// The kind of an [`Error`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// The text is not a number of the expected form.
    BadNumber,
    /// The number is valid but too large for the result type.
    Overflow,
    /// The text is not a valid logical.
    BadLogical,
    /// The FORMAT text is wrong.
    BadFormat,
    /// A limit of this library is exceeded (nesting, repeat count, work).
    Limit,
    /// A value does not agree with its edit descriptor.
    Mismatch,
    /// Values are left and the format has no data descriptor.
    NoData,
    /// The edit descriptor is read but not written by this library.
    Unsupported,
    /// The input ends before all wanted values are read.
    EndOfInput,
}

/// The type of a value that a reading function must produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// An integer of 4 bytes, read into [`Value::Int4`].
    Int4,
    /// An integer of 8 bytes, read into [`Value::Int`].
    Int8,
    /// A default real, read into [`Value::Real4`].
    Real4,
    /// A double precision real, read into [`Value::Real8`].
    Real8,
    /// A default complex, read into [`Value::Complex4`].
    Complex4,
    /// A double precision complex, read into [`Value::Complex8`].
    Complex8,
    /// A logical.
    Logical,
    /// Text of the given length in characters, padded with blanks or cut, read into [`Value::Text`].
    Text(usize),
}

/// An error with a kind, the position (byte offset in the text) and a reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// What went wrong, in short.
    pub kind: ErrorKind,
    /// Byte offset in the input text where the problem is.
    pub position: usize,
    /// A sentence that names the problem, for example the missing part.
    pub reason: String,
}

impl Error {
    /// Builds an error.
    ///
    /// # References
    /// <!-- bibliography:begin -->
    /// ```text
    /// Kind: definition.
    /// Method: docs/methods/value.md#error-new
    /// ```
    /// <!-- bibliography:end -->
    #[must_use]
    pub fn new(kind: ErrorKind, position: usize, reason: &str) -> Self {
        Error {
            kind,
            position,
            reason: String::from(reason),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} at byte {}: {}",
            self.kind, self.position, self.reason
        )
    }
}

impl core::error::Error for Error {}
