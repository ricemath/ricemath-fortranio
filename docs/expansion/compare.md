# compare: signatures

```rust
// src/compare.rs
pub struct Options { pub abs_tol: f64, pub rel_tol: f64, pub printed_digits: bool, pub nan_equal: bool,
                     pub exact_blanks: bool, pub rules: Rules, pub work_limit: usize }
pub struct Rules { pub ignore_lines: Vec<String>, pub ignore_ranges: Vec<(String, String)>,
                   pub columns: Vec<(usize, Tolerance)>, pub after: Vec<(String, Tolerance)> }
pub struct Tolerance { pub abs: Option<f64>, pub rel: Option<f64> }
pub struct Report { /* equal, counts, max_abs, max_rel, max_ulps, differences, note */ }
pub fn compare_text(a: &str, b: &str, options: &Options) -> Report;
pub fn compare_arrays(a: &[f64], b: &[f64], shape: &[usize], options: &Options) -> Result<Report, Error>;
pub fn compare_arrays_f32(a: &[f32], b: &[f32], shape: &[usize], options: &Options) -> Result<Report, Error>;
impl Rules { pub fn parse(text: &str) -> Result<Rules, Error>; }
impl Report { pub fn to_text(&self) -> String; pub fn to_json(&self) -> String; pub fn difference_count(&self) -> usize; }
// cli/src/main.rs: binary fortranio-compare (workspace member, publish = false)
```

Not done in this task: a rule for a column of a table by its character columns (only the index of the number is used);
a rule that changes the pattern language; comparison of two files that are read in pieces (both texts are in memory);
`printed_digits` for arrays.
