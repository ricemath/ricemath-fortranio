# ricemath-fortranio for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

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

### RM.FORTRANIO.PARSE_RADIX_FIELD
Reads a binary, octal or hexadecimal fixed width field.
- `text`: the field. `w`: field width. `radix`: 2, 8 or 16.
- `blanks_zero`: 1 reads blanks as zeros, 0 ignores them (default 0).
- Result: a number. Integers above 2^53 give `#NUM!` to avoid rounding.

### RM.FORTRANIO.DIGITS_EXP
Gives significant decimal digits and the decimal exponent of a finite number.
- `x`: the number. `n`: number of significant digits, at most 32767.
- `part`: 1 gives the digit text (default); 2 gives the exponent as a number.
- Call once for each part to put the pair in separate cells. Digits are rounded half to even.

### RM.FORTRANIO.EXPAND_TABS
Replaces tabs with blanks to reach tab stops at columns 9, 17, 25 and so on.
- `text`: input text. Result: expanded text. Results above 32767 UTF-16 units give `#VALUE!`.

### RM.FORTRANIO.LIST_READ
Reads one selected item from list-directed text.
- `text`: input text. `kinds`: comma-separated item types, at most twelve.
  Use R8 for a double, I4 or I8 for an integer, L for a truth value, or A followed by a text width (at most 32767).
- `index`: item counted from 1. `decimal_comma`: 1 uses a decimal comma and semicolon separators (default 0).
- Result: the selected number, truth value or text. All listed items are parsed.
  A null item or slash that leaves the selected item unset gives `#VALUE!`; integers outside ±2^53 give `#NUM!`.

### RM.FORTRANIO.LIST_WRITE
Writes list-directed text with a line length of 80, following gfortran 15.
- `value1`: first value. `value2`, `value3`, `value4`: optional values; empty optional cells are skipped.
- Numbers are doubles; text and truth values are also accepted. Nonfinite numbers give `#NUM!`.
- Result: text; records are separated by newlines, with no final newline.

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

The worksheet API accepts numbers, truth values and UTF-16 text. It has no binary byte value or persistent native-handle type.
- `parse_real_free_f32`, `parse_real_field_f32`, `compare_arrays_f32`: single precision; a cell holds a double.
- `parse_radix_field`, `digits_exp`, `expand_tabs`: no use in a worksheet.
- `trim`: available through Excel text functions (`TRIM`).
- `digits_fixed_f32`, `digits_fixed_ratio`, `digits_exp_f32`, `digits_exp_ratio`: number forms; Excel cells use `f64`.
- `read_list`, `read_list_with`, `write_list`: list-directed text goes with files.
- `write_formatted_to`, `read_formatted_with`: write to a stream and the option PAD=NO.
- `detect_layout`, `parse_layout`: unformatted files.
- `encode_header`, `encode_call`, `reduce`, `extract`, `replay`: recorded calls need files and call-backs.
- `records_new`, `records_next`, `records_free`: the C reader owns a binary byte buffer and a mutable native handle.
  Cells have no binary byte or handle type; worksheet recalculation cannot order reads or guarantee a single release.
- `writer_new`, `writer_write`, `writer_bytes`, `writer_free`: the C writer appends binary records to a mutable native handle.
  Cells cannot carry that handle or a binary byte buffer, and recalculation cannot guarantee append order or a single release.
- `replay_report`: the C function takes an encoded binary capture stream, not text.
  A cell's UTF-16 string is not an arbitrary byte buffer; this interface has no binary capture input.

## Release notes

0.1.0: first release. Sixteen worksheet functions for 64-bit Excel on Windows.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
