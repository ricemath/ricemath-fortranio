//! Read and write the text and binary files of Fortran programs, compare outputs by their numbers, and replay
//! recorded calls. `no_std` with `alloc`.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod capture;
pub mod compare;
#[cfg(feature = "datcom")]
pub mod datcom;
pub mod fixed;
pub mod format;
pub mod list;
pub mod namelist;
pub mod number;
pub mod unformatted;
pub mod value;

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
