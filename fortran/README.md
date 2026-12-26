# ricemath_fortranio for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

Compare the output of two Fortran runs by their numbers, and replay recorded calls of an old routine, from a Fortran
program. The code is the Rust library `ricemath-fortranio`, called through its C library with `iso_c_binding`.

## What it does

- Compares two texts by their numbers (`1.0E+00` and `1.00000` are the same number), with a tolerance.
- Compares two arrays of `real(c_double)` or `real(c_float)` of a given shape, with a tolerance.
- Replays the calls recorded with the module `rm_capture` against their recorded results.
- The module `rm_capture` is in this package (`src/rm_capture.f90`). It records the inputs and outputs of a routine in a case file.

Fortran has `FORMAT`, `NAMELIST` and unformatted files itself, so the package does not bind the functions for them.
These functions of the library are left out for that reason: the number readers, digits, `trim`, `expand_tabs`,
`FORMAT` read and write, list-directed read and write, and the record reader and writer of unformatted files.
Layout detection of unformatted files and the DATCOM reader are not in the C library yet, so they are not in this package.

## Install

You need gfortran 15 or newer, [fpm](https://fpm.fortran-lang.org), and the C library `ricemath_fortranio_capi`
(build it with `cargo build --release -p ricemath-fortranio-capi`). Add the package to your `fpm.toml`:

```toml
[dependencies]
ricemath_fortranio = { path = "path/to/fortran" }
```

Link the C library when you build, for example:

```sh
fpm build --link-flag "-Wl,--whole-archive /path/to/libricemath_fortranio_capi.a -Wl,--no-whole-archive -lpthread -ldl -lm"
```

## Example

```fortran
program example
  use ricemath_fortranio
  implicit none
  character(len=:), allocatable :: report, msg
  logical :: equal
  integer :: status

  call rmf_compare_text('x = 0.1000E+01', 'x = 1.00000', equal, report, status)
  print *, 'same number:', equal, status

  call rmf_compare_text('x = 1.0', 'x = 1.1', equal, report, status, abs_tol=0.2d0)
  print *, 'within 0.2: ', equal, status

  call rmf_compare_arrays([1.0d0, 2.0d0], [1.0d0, 2.0d0], [3], equal, report, status, msg)
  print *, 'bad shape:  ', status
  print *, trim(msg)
end program example
```

Output:

```text
 same number: T           0
 within 0.2:  T           0
 bad shape:             1
 the length of an array does not match the shape
```

## Errors

No function stops your program. Each one gives `status`: `0` (`RMF_OK`) when it worked. Another value is an error:
`RMF_INVALID_INPUT` (1), `RMF_LENGTH` (2), `RMF_OVERFLOW` (3), `RMF_NULL_POINTER` (4) or `RMF_INTERNAL` (5). The optional
argument `errmsg` then holds the reason in words. On an error, `equal` is `.false.` and `report` is empty.

## Functions

All functions give `equal` (`.true.` when the inputs agree within the tolerances), `report` (the report as text),
`status` and the optional `errmsg`. The optional tolerances are `abs_tol` and `rel_tol` (the largest allowed absolute
and relative difference; without them the numbers must be equal), and `nan_equal` (`.true.` to count NaN as equal to NaN).

| Function | Inputs | Result |
| --- | --- | --- |
| `rmf_compare_text(a, b, equal, report, status [, errmsg, abs_tol, rel_tol, nan_equal])` | two texts | Cuts each line into numbers and other text and compares them. |
| `rmf_compare_arrays(a, b, shape, equal, report, status [, errmsg, abs_tol, rel_tol, nan_equal])` | two `real(c_double)` vectors, the shape (column-major) | Compares the arrays; the report names the subscripts of the differences. |
| `rmf_compare_arrays_f32(a, b, shape, ...)` | two `real(c_float)` vectors, the shape | The same for single precision. |
| `rmf_replay_report(cases, equal, report, status [, errmsg, abs_tol, rel_tol])` | the bytes of a case file as `integer(c_int8_t)` | Compares each recorded call with its own recorded outputs. |

## Release notes

0.1.0: first version. The tests replay the gfortran fixtures of the library (case files and number forms) and check the error cases.

Source: https://github.com/ricemath/ricemath-fortranio/tree/main/fortran

Licence: MIT OR Apache-2.0. Copyright (c) 2026 Kevin J. Rice.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
