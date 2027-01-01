# Exact numbers in the Rust files

An exact number has no measurement in it: an integer, a fraction of two integers in a formula,
a number that a standard defines, a mathematical constant. It is rounded to the float type one time only.

## The rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with the one constant.
- e. A mathematical constant comes from `core::f64::consts`, or it is one constant with 17 significant digits and its exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## The marks

A mark is a `//` comment that starts with the mark and has text after the colon.

- `cited: SOURCE` on the line, or `// cited-begin: SOURCE` to `// cited-end` (rule g).
- `exact-ok: REASON`: a tolerance or a limit of an algorithm, never a number of a formula.
- `// exact-ok-begin: REASON` to `// exact-ok-end`: a table of constants of rule e.

A decimal literal whose value is an integer or has a power of two as denominator (`2.0`, `0.125`, `1e3`) passes with no mark.
The check reads the code up to a line `#[cfg(test)]`.

## The scope

`tools/exact_scope.txt` has 16 files. These hand-written files of `src/` are not in it:

- `src/compare.rs`: 1 refused literal (line 593, `1e-9`).
- `src/datcom/schema.rs`: made by a tool, passes, stays out.

A later task corrects `src/compare.rs` and adds it to the scope.
