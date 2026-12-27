# rmricefortranio

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

Read and write numbers and records as a Fortran program does, from R.
The code is the Rust library `ricemath-fortranio`, called through its C library.

## What it does

- Reads a number from Fortran text: `1.5D3`, `1.5+3`, `inf`, and fixed fields with blanks and a scale factor.
- Gives the digits of a number, rounded as gfortran rounds (ties go to the even digit).
- Reads and writes records with a FORMAT such as `(I5,F8.3)`, and in list-directed form.
- Reads and writes the records of unformatted sequential files (4 or 8 byte markers, both byte orders).
- Compares two texts or two arrays by their numbers, with a tolerance.
- Replays recorded calls of an old routine against their recorded results.

## Install

You need R 4.0 or newer, a C compiler, and Rust (`cargo`). The package builds the C library
`ricemath_fortranio_capi` from the source and links it in, so the installed package does not need the source folder.
Run these commands in a new folder; they work from the first to the last:

```sh
git clone https://github.com/ricemath/ricemath-fortranio.git
cd ricemath-fortranio
cargo build --release -p ricemath-fortranio-capi
export RICEMATH_FORTRANIO_INCLUDE="$PWD/capi/include"
export RICEMATH_FORTRANIO_LIBDIR="$PWD/target/release"
R CMD INSTALL r
```

## Example

```r
library(rmricefortranio)
parse_real_free("1.5D3")
write_formatted("(I5,F8.3)", list(42, 3.14159), c("i4", "r8"))
compare_text("1.0 2.0", "1.0 2.5")
```

Output:

```text
[1] 1500
[1] "   42   3.142"
DIFFERENT
numbers compared: 2; equal bits: 1; within tolerance: 0; outside tolerance: 1
text differences: 0; lines only in A: 0; lines only in B: 0
largest absolute difference: 5e-1 (2.0 vs 2.5) at A line 1 column 5, B line 1 column 5, number 2
largest relative difference: 2e-1 (2.0 vs 2.5) at A line 1 column 5, B line 1 column 5, number 2
first 1 of 1 differences:
  A line 1 column 5, B line 1 column 5, number 2: number 2.0 vs 2.5
```

## Errors

A bad input stops the call with an R error. R keeps running. You can catch the error with `tryCatch`.
The message has the form `fortranio error <code> (<argument>): <reason>`.

```r
parse_real_free("abc")
#> Error : fortranio error 1 (text): unknown word, expected inf, infinity or nan
```

Code 1 means the input is not valid. Code 2 means a length is wrong. Code 3 means a value does not fit its type.

## Functions

Widths are in characters. A kind is one of `"i4"`, `"i8"`, `"r4"`, `"r8"`, `"c4"`, `"c8"`, `"l"`, or `"a"` followed by a
width for text, such as `"a8"`.

| Function | Inputs | Result |
| --- | --- | --- |
| `parse_real_free(text, single)` | a string; `single = TRUE` for a single real | the number |
| `parse_real_field(text, w, d, scale, blanks, single)` | an `Fw.d` field, the `P` scale factor, `blanks` is `"null"` or `"zero"` | the number |
| `parse_int_field(text, w, blanks)` | an `Iw` field | the number |
| `parse_radix_field(text, w, radix, blanks)` | a `Bw`, `Ow` or `Zw` field; `radix` 2, 8 or 16 | the number (exact up to 2^53) |
| `parse_logical_field(text, w)` | an `Lw` field | `TRUE` or `FALSE` |
| `digits_fixed(x, d)` | a number, places after the point | the exact digits, a string |
| `digits_exp(x, n)` | a number, count of digits | a list with `digits` and `exponent` |
| `expand_tabs(text)` | a string | the string with tabs turned into blanks (columns of 8) |
| `trim(text)` | a string | the string without the blanks at its end |
| `write_formatted(format, values, kinds)` | a FORMAT text, a list of values, their kinds | a character vector, one string per record |
| `read_formatted(format, text, kinds)` | a FORMAT text, the records joined by newlines, the kinds | a list of values |
| `write_list(values, kinds, line_length)` | a list of values, their kinds, the line length (0 for the default) | a character vector, one string per record |
| `read_list(text, kinds, decimal_comma)` | list-directed text, the kinds | a list of values; the attribute `defaulted` marks unset values |
| `read_records(data, marker, endian)` | a raw vector, marker size 4 or 8, `"little"` or `"big"` | a list of raw vectors, one per record |
| `write_records(records, marker, endian)` | a list of raw vectors | a raw vector |
| `compare_text(a, b, options)` | two strings; `options` is `NULL` (exact) or a list | a list with `equal` and `report`, with a print method |
| `compare_arrays(a, b, shape, options, single)` | two numeric vectors (column-major), the sizes | the same kind of list |
| `replay_report(cases, abs_tol, rel_tol)` | recorded calls as a raw vector, the largest allowed differences | the same kind of list |

The options of a comparison are `abs_tol`, `rel_tol` (the largest allowed difference), `printed_digits`,
`nan_equal` and `exact_blanks`. Without options the numbers must be equal.

## Release notes

0.1.0: first version. Each function of the C library has an R function.

Source: https://github.com/ricemath/ricemath-fortranio/tree/main/r

Licence: MIT OR Apache-2.0. Copyright (c) 2026 Kevin J. Rice.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
