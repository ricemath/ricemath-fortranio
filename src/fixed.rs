//! Cutting card images (lines read by columns) into fields. Rules are in `spec/list.md`.

use alloc::string::String;
use alloc::vec::Vec;

/// The distance between two tab stops when tabs are expanded.
pub const TAB_WIDTH: usize = 8;

/// Replaces each tab by blanks up to the next tab stop (columns 9, 17, 25, ...). A tab counts as one column.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_fortranio::fixed::expand_tabs("a\tb"), "a       b");
/// ```
#[must_use]
pub fn expand_tabs(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut col = 0usize;
    for c in line.chars() {
        if c == '\t' {
            let n = TAB_WIDTH - col % TAB_WIDTH;
            out.extend(core::iter::repeat_n(' ', n));
            col += n;
        } else {
            out.push(c);
            col += 1;
        }
    }
    out
}

/// Cuts a card image into fields of the given widths, in characters. A field after the end of the line is empty;
/// a field that crosses the end gets the part that exists. With `tabs` set, tabs are expanded first
/// ([`expand_tabs`]). Characters after the last field are dropped.
///
/// # Errors
/// None: the function does not fail.
///
/// # Limits
/// The result has one entry for each width; a width of 0 gives an empty field. Memory is bounded by the line and
/// the number of widths, not by their sum.
///
/// # Examples
/// ```
/// use ricemath_fortranio::fixed::fixed_columns;
/// assert_eq!(fixed_columns("  12  3.5abc", &[4, 2, 3], false), ["  12", "  ", "3.5"]);
/// assert_eq!(fixed_columns("ab", &[1, 1, 3], false), ["a", "b", ""]);
/// assert_eq!(fixed_columns("1\t2", &[8, 1], true), ["1       ", "2"]);
/// ```
#[must_use]
pub fn fixed_columns(line: &str, widths: &[usize], tabs: bool) -> Vec<String> {
    let expanded;
    let text = if tabs {
        expanded = expand_tabs(line);
        expanded.as_str()
    } else {
        line
    };
    let mut chars = text.chars();
    widths
        .iter()
        .map(|&w| chars.by_ref().take(w).collect())
        .collect()
}
