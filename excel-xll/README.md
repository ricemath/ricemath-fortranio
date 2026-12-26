# ricemath-fortranio for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

This add-in reads numbers that a Fortran program wrote, and writes numbers in Fortran form. It works inside Excel
worksheet cells. It follows the output of gfortran 15.

The add-in has these parts:
- Read a number from Fortran text, for example `1.5D3` or `1.5-3`.
- Write one record with a Fortran FORMAT, and read one record.
- Cut a line into fixed columns.
- Compare two texts or two ranges of cells by their numbers, with tolerances.

## Install

1. Get `ricemath_fortranio_xll.dll` for 64-bit Windows and rename it to `ricemath_fortranio_xll.xll`.
2. In Excel choose File, Options, Add-ins, Go. Choose Browse and pick the `.xll` file.
3. Excel adds the functions under the category `RM Fortranio`.

## Example

Type these formulas in cells A1 to A3:

```text
A1: =RM.FORTRANIO.PARSE_REAL_FREE("1.5D3")
A2: =RM.FORTRANIO.FORMAT_WRITE("(I5,F8.3)", 42, 3.14159)
A3: =RM.FORTRANIO.COMPARE_TEXT("x = 0.1000E+01", "x = 1.00000")
```

The cells show:

```text
A1: 1500
A2:    42   3.142
A3: TRUE
```

## Errors

A function that cannot do its work shows an error code in the cell:
- `#VALUE!` means the input is not valid. The text is not a number, or an argument has the wrong type.
- `#NUM!` means a number is out of range. The number is not whole, is negative where it cannot be, or is too large.

The function `RM.FORTRANIO.LAST_ERROR()` gives the text of the last error: its kind, the name of the argument and the reason.

## Functions

Each function name starts with `RM.FORTRANIO.`. An argument in brackets can be left out.

### RM.FORTRANIO.PARSE_REAL_FREE
Reads a real number from Fortran text. It reads `1.5`, `.5`, `1E3`, `1D3` and `1.5-3`.
- `text`: the number as text. Result: the number.

### RM.FORTRANIO.PARSE_REAL_FIELD
Reads a real number from a fixed width field, as the F, E, D and G edit descriptors do.
- `text`: the field. `w`: the width of the field. `d`: the number of digits after the implied decimal point.
- `scale`: the scale factor (default 0). `blanks_zero`: 1 reads blanks as zeros, 0 ignores them (default 0).
- Result: the number.

### RM.FORTRANIO.PARSE_INT_FIELD
Reads a whole number from a fixed width field, as the I edit descriptor does.
- `text`: the field. `w`: the width. `blanks_zero`: as above. Result: the number. A number above 2^53 gives `#NUM!`.

### RM.FORTRANIO.PARSE_LOGICAL_FIELD
Reads a truth value from a field, as the L edit descriptor does.
- `text`: the field. `w`: the width. Result: TRUE or FALSE.

### RM.FORTRANIO.DIGITS_FIXED
Gives the exact decimal digits of a number, rounded half to even.
- `x`: the number. `d`: the number of digits after the decimal point. Result: text.

### RM.FORTRANIO.FORMAT_WRITE
Writes one record with a Fortran FORMAT, as gfortran does.
- `format`: the FORMAT, for example `(I5,F8.3)`.
- `value1`, `value2`, `value3`, `value4`: up to four values; only the first is needed. A number is written as a real; a whole number is written as an integer
  when the FORMAT needs one. A text and a truth value are also allowed.
- Result: the record as text.

### RM.FORTRANIO.FORMAT_READ
Reads one record with a Fortran FORMAT and gives one numeric item.
- `format`: the FORMAT. `record`: the text of the record. `index`: which item to give, from 1 to 12.
- Result: the number. Text items are not supported.

### RM.FORTRANIO.FIXED_COLUMNS
Cuts a line into fixed width fields and gives one of them.
- `line`: the text. `widths`: the widths with commas, for example `4,2,3`. `index`: the field, counted from 1.
- Result: the field as text. An index past the last field gives `#NUM!`.

### RM.FORTRANIO.COMPARE_TEXT
Compares two texts. Numbers are compared by value, so `0.1000E+01` equals `1.00000`.
- `a` and `b`: the texts. `abs_tol` and `rel_tol`: the absolute and relative tolerance (default 0).
- Result: TRUE when they are equal.

### RM.FORTRANIO.COMPARE_RANGES
Compares two ranges of numbers cell by cell.
- `a` and `b`: the ranges. They must have the same shape. `abs_tol` and `rel_tol`: as above.
- Result: TRUE when each pair of cells agrees.

### RM.FORTRANIO.LAST_ERROR
Gives the text of the last error of the add-in. It has no input.

## Not in Excel

Excel has no use for these functions. Each one is in the Rust library. The file functions are not for Excel.
- `parse_real_free_f32`, `parse_real_field_f32`, `compare_arrays_f32`: single precision; a cell holds a double.
- `parse_radix_field`, `digits_exp`, `expand_tabs`, `trim`: no use in a worksheet; Excel has `TRIM`.
- `read_list`, `read_list_with`, `write_list`: list-directed text goes with files.
- `write_formatted_to`, `read_formatted_with`: write to a stream and the option PAD=NO.
- `detect_layout`, `parse_layout`: unformatted files.
- `encode_header`, `encode_call`, `reduce`, `extract`, `replay`: recorded calls need files and call-backs.

## Release notes

0.1.0: first release. Eleven worksheet functions for 64-bit Excel on Windows.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
