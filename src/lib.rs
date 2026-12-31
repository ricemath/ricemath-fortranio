//! Read and write the text and binary files of Fortran programs, compare outputs by their numbers, and replay
//! recorded calls. Always `no_std`; the default `alloc` feature enables the public APIs.
//! Disable default features to build without allocation. The `std` feature enables file I/O
//! and implies `alloc`, as does `datcom`.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "alloc")]
pub mod capture;
#[cfg(feature = "alloc")]
pub mod compare;
#[cfg(feature = "datcom")]
pub mod datcom;
#[cfg(feature = "alloc")]
mod exact_number;
#[cfg(feature = "alloc")]
pub mod fixed;
#[cfg(feature = "alloc")]
pub mod format;
#[cfg(feature = "alloc")]
pub mod list;
#[cfg(feature = "alloc")]
pub mod namelist;
#[cfg(feature = "alloc")]
pub mod number;
#[cfg(feature = "alloc")]
pub mod unformatted;
#[cfg(feature = "alloc")]
pub mod value;

#[cfg(feature = "alloc")]
pub use exact_number::{ExactNumber, Fraction};

#[cfg(feature = "alloc")]
use alloc::string::String;

/// Returns the text without the blanks at its end, as Fortran's `TRIM` does.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_fortranio::trim("AB  "), "AB");
/// ```
///
/// # References
/// <!-- bibliography:begin -->
/// ```text
/// Kind: definition.
/// Method: docs/methods/lib.md#trim
/// ```
/// <!-- bibliography:end -->
#[cfg(feature = "alloc")]
#[must_use]
pub fn trim(text: &str) -> String {
    String::from(text.trim_end_matches(' '))
}
