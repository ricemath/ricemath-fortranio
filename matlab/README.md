# fortranio for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

`fortranio` reads and writes the text and binary files of Fortran programs. It reads numbers the way Fortran does, writes
them with a FORMAT, reads and writes list-directed text, splits unformatted record files, compares two outputs by their
numbers, and replays recorded calls. This folder holds the MATLAB and Octave package `+ricemath/+fortranio`.

## Install

You need a C compiler and the C library of this repository (`libricemath_fortranio_capi.a`, built with
`cargo build --release -p ricemath-fortranio-capi`). Then build the MEX file once.

In Octave:

```text
mkoctfile --mex -I../capi/include src/ricemath_fortranio_mex.c ../target/release/libricemath_fortranio_capi.a -lpthread -ldl -lm -o ricemath_fortranio_mex.mex
```

In MATLAB, use `mex` with the same files and libraries. Then add this folder to the path:

```text
addpath('matlab')
```

Call each function as `ricemath.fortranio.<name>`.

## Example

```matlab
x = ricemath.fortranio.parse_real_field('  1234', 6, 2)
r = ricemath.fortranio.format_write('(I3,F7.2)', {int64(5), 0.5})
try
    ricemath.fortranio.parse_real_free('abc');
catch err
    disp(err.identifier)
    disp(err.message)
end
```

Output:

```text
x = 12.340
r =
{
  [1,1] =   5   0.50
}
ricemath:fortranio:invalid_input
ricemath_fortranio_mex: text: unknown word, expected inf, infinity or nan (position 0)
```

## Arrays

A function that reads one text works on a cell array of texts and gives an array of the same size. A function that
writes digits works on a real array. A scalar input gives a scalar result.

## Errors

Each error has the identifier `ricemath:fortranio:<kind>`. The kind is one of `invalid_input` (the input is not valid),
`length` (a size is wrong), `overflow` (a value does not fit its type), `null_pointer` or `internal` (a fault in the
library: please report it). The message names the argument and the reason. For text it ends with the position of the
first bad character, counted from 0.

## Functions

Every function of the C library has a function here. The functions `format_parse`, `format_free`, `records_new`,
`records_next`, `records_free`, `writer_new`, `writer_write`, `writer_bytes` and `writer_free` of the C library hold a
handle. Here, `format_read` and `format_write` parse the FORMAT for each call, `records_read` replaces the reader, and
`records_write` replaces the writer, so no handle is needed.

### `parse_real_free`

Read a real number in list-directed form, as a double.

- Input `text`: text (character row or cell array of them; no unit).
- Result: x: double, same size as text.
- Errors: ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.

### `parse_real_free_f32`

Read a real number in list-directed form, as a single.

- Input `text`: text (character row or cell array of them; no unit).
- Result: x: single, same size as text.
- Errors: ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.

### `parse_real_field`

Read an Fw.d field as a double.

- Input `text`: text (character row or cell array of them; no unit).
- Input `w`: field width in characters.
- Input `d`: digits after the point when the text has no point.
- Input `scale`: scale factor P (optional, default 0).
- Input `blanks_zero`: true: blanks count as zeros (optional, default false).
- Result: x: double, same size as text.
- Errors: ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.

### `parse_real_field_f32`

Read an Fw.d field as a single.

- Input `text`: text (character row or cell array of them; no unit).
- Input `w`: field width in characters.
- Input `d`: digits after the point when the text has no point.
- Input `scale`: scale factor P (optional, default 0).
- Input `blanks_zero`: true: blanks count as zeros (optional, default false).
- Result: x: single, same size as text.
- Errors: ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.

### `parse_int_field`

Read an Iw field as an int64.

- Input `text`: text (character row or cell array of them; no unit).
- Input `w`: field width in characters.
- Input `blanks_zero`: true: blanks count as zeros (optional).
- Result: n: int64, same size as text.
- Errors: ricemath:fortranio:invalid_input for a bad digit; ricemath:fortranio:overflow above the int64 range.

### `parse_radix_field`

Read a Bw, Ow or Zw field as a uint64.

- Input `text`: text (character row or cell array of them; no unit).
- Input `w`: field width in characters.
- Input `radix`: 2, 8 or 16.
- Input `blanks_zero`: true: blanks count as zeros (optional).
- Result: n: uint64, same size as text.
- Errors: ricemath:fortranio:invalid_input for a bad digit; ricemath:fortranio:overflow above 64 bits.

### `parse_logical_field`

Read an Lw field as a logical value.

- Input `text`: text (character row or cell array of them; no unit).
- Input `w`: field width in characters.
- Result: b: logical, same size as text.
- Errors: ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.

### `digits_fixed`

Exact digits of a number with d places after the point.

- Input `x`: real number or array of them (no unit).
- Input `d`: places after the point (count).
- Result: s: character row for a scalar x, otherwise a cell array of the size of x.
- Errors: ricemath:fortranio:invalid_input when d is negative or not a whole number.

### `digits_exp`

n significant digits of a number and its decimal exponent.

- Input `x`: real number or array of them (no unit).
- Input `n`: count of significant digits.
- Result: [digits, e]: digits as for digits_fixed; e is the decimal exponent (double, same size as x).
- Errors: ricemath:fortranio:invalid_input when n is negative or not a whole number.

### `expand_tabs`

Replace each tab by blanks up to the next multiple of 8 columns.

- Input `text`: text (character row or cell array of them; no unit).
- Result: s: character row, or cell array of the size of text.
- Errors: ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.

### `trim`

Remove the blanks at the end of a text, as Fortran TRIM does.

- Input `text`: text (character row or cell array of them; no unit).
- Result: s: character row, or cell array of the size of text.
- Errors: ricemath:fortranio:invalid_input when the text is not valid for the field; the message has the argument name and the position of the first bad character.

### `format_read`

Read values from text records with a FORMAT.

- Input `format`: FORMAT text, for example '(I5,F8.3)'.
- Input `records`: character row with one record per line, or a cell array of records.
- Input `kinds`: cell array with one entry per value: 'int4', 'int8', 'real4', 'real8', 'complex4', 'complex8', 'logical' or 'text:W'.
- Result: values: cell array with one value per kind (int32, int64, single, double, complex, logical or character row).
- Errors: ricemath:fortranio:invalid_input for a bad FORMAT or a bad input field; the message has the position.

### `format_write`

Write values with a FORMAT.

- Input `format`: FORMAT text, for example '(I3,F7.2)'.
- Input `values`: cell array of int32, int64, single, double, complex, logical or character row values.
- Result: records: cell array of character rows, one for each record.
- Errors: ricemath:fortranio:invalid_input for a bad FORMAT or a value the FORMAT cannot write.

### `list_read`

Read values from list-directed text.

- Input `text`: character row.
- Input `kinds`: cell array with one entry per value: 'int4', 'int8', 'real4', 'real8', 'complex4', 'complex8', 'logical' or 'text:W'.
- Input `decimal_comma`: true: the decimal mark is a comma (optional, default false).
- Result: [values, defaulted]: values as for format_read; defaulted is true where a null item left the value zero.
- Errors: ricemath:fortranio:invalid_input for text that is not a list of values of the given kinds.

### `list_write`

Write values in list-directed form.

- Input `values`: cell array of int32, int64, single, double, complex, logical or character row values.
- Input `line_length`: longest output line in characters (optional, default 80).
- Result: records: cell array of character rows, one for each line.
- Errors: ricemath:fortranio:invalid_input for a value of a class that has no Fortran kind.

### `records_read`

Split the bytes of an unformatted sequential file into records.

- Input `data`: uint8 array: the bytes of the file.
- Input `marker`: length marker size in bytes: 4 or 8 (optional, default 4).
- Input `big_endian`: true: marker is big endian (optional, default false).
- Result: records: column cell array; each cell is a uint8 row with the bytes of one record.
- Errors: ricemath:fortranio:invalid_input for a damaged file; the message has the byte position.

### `records_write`

Join records into the bytes of an unformatted sequential file.

- Input `records`: cell array of uint8 arrays, one for each record.
- Input `marker`: length marker size in bytes: 4 or 8 (optional, default 4).
- Input `big_endian`: true: marker is big endian (optional, default false).
- Result: data: uint8 row: the bytes of the file.
- Errors: ricemath:fortranio:invalid_input when records is not a cell array of uint8 arrays.

### `compare_text`

Compare two texts by their numbers.

- Input `a`: character row.
- Input `b`: character row.
- Input `options`: struct with the fields abs_tol, rel_tol, printed_digits, nan_equal and exact_blanks (all optional); no argument means exact numbers.
- Result: [equal, report]: equal is true when the texts agree; report is a character row that lists the differences.
- Errors: ricemath:fortranio:invalid_input when an argument is not of the stated class or size; the message has the argument name.

### `compare_arrays`

Compare two double arrays of the same size.

- Input `a`: double array.
- Input `b`: double array of the size of a.
- Input `options`: struct with the fields abs_tol, rel_tol, printed_digits, nan_equal and exact_blanks (all optional); no argument means exact numbers.
- Result: [equal, report]: equal is true when all elements agree; report lists the differences.
- Errors: ricemath:fortranio:invalid_input when an argument is not of the stated class or size; the message has the argument name.

### `compare_arrays_f32`

Compare two single arrays of the same size.

- Input `a`: single array.
- Input `b`: single array of the size of a.
- Input `options`: struct with the fields abs_tol, rel_tol, printed_digits, nan_equal and exact_blanks (all optional); no argument means exact numbers.
- Result: [equal, report]: equal is true when all elements agree; report lists the differences.
- Errors: ricemath:fortranio:invalid_input when an argument is not of the stated class or size; the message has the argument name.

### `replay_report`

Replay recorded calls against their recorded outputs.

- Input `cases`: recorded cases as text or a uint8 array.
- Input `abs_tol`: absolute tolerance (optional, default 0).
- Input `rel_tol`: relative tolerance (optional, default 0).
- Result: [equal, report]: equal is true when all outputs agree within the tolerances; report is a character row.
- Errors: ricemath:fortranio:invalid_input when an argument is not of the stated class or size; the message has the argument name.

## Release notes

- 0.1.0: first release of the MATLAB and Octave package. It has one function for each function of the C library, a MEX
  gateway, and errors with the identifier `ricemath:fortranio:<kind>`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
