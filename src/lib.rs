//! Read and write the text and binary files of Fortran programs, compare outputs by their numbers, and replay
//! recorded calls. `no_std` with `alloc`.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod capture;
pub mod compare;
#[cfg(feature = "datcom")]
pub mod datcom;
mod exact_number;
pub mod fixed;
pub mod format;
pub mod list;
pub mod namelist;
pub mod number;
pub mod unformatted;
pub mod value;

pub use exact_number::{ExactNumber, Fraction};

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
#[must_use]
pub fn trim(text: &str) -> String {
    String::from(text.trim_end_matches(' '))
}
