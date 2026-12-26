# ricemath fortranio for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

This add-in gives Excel the functions of the ricemath fortranio library. The library reads and writes the text that
Fortran programs use: numbers such as `1.5D3` or `1.5+3`, and records made with a FORMAT such as `(I5,F8.2)`. It gives
the same results as gfortran. It measures nothing and computes nothing else.

All functions are in the namespace `RICEMATH.FORTRANIO`. Type `=RICEMATH.FORTRANIO.` in a cell to see them.

## Install

1. Install the package: `npm install` in this folder. It brings the WebAssembly package `@ricemath/fortranio`.
2. Build the add-in files with your add-in build tool. Start from `src/functions.ts`; it calls `associateAll()`.
3. Put `functions.json` and `functions.js` on your web server, and set the three addresses in `manifest.xml`.
4. In Excel, choose Insert, Add-ins, My Add-ins, and load `manifest.xml`.

## Example

Example:

| Formula | Result |
|---|---|
| `=RICEMATH.FORTRANIO.READREALFIELD("  1234",6,2)` | `12.34` |
| `=RICEMATH.FORTRANIO.READREAL("1.5+3")` | `1500` |
| `=RICEMATH.FORTRANIO.READINT(" -12",4)` | `-12` |
| `=RICEMATH.FORTRANIO.DIGITSFIXED(0.25,1)` | `0.2` |
| `=RICEMATH.FORTRANIO.DIGITSEXP(12345,3)` | `123 4` |

The last formula gives a row of two cells: `123` and `4`. A tie goes to the even digit, so 0.25 with one decimal is `0.2`.

## How to read an error

A function that cannot do its work gives `#VALUE!` or `#NUM!`. The message starts with the name of the argument, then
the kind of the error, then the reason. For example `text: bad-number: ...` means that the argument `text` is not a number.

* `#NUM!`: a number does not fit (the library kind `overflow` or `limit`), or an argument must be a number and is not.
  An integer above 2^53 cannot be held by an Excel number, and gives `#NUM!`.
* `#VALUE!`: all other errors, such as text that is not a number or a bad FORMAT.

When you give a range for an argument that takes one value, the result is a range of the same size. An error stays in its
own cell. Ranges that have different sizes give `#VALUE!`.

## Functions

### `READREAL`

Reads a Fortran real number from text (1.5, 1D3, 1.5+3, inf).

* `text`: The text of the number.
* Result: one value.

### `READREAL32`

Like READREAL, rounded once to single precision.

* `text`: The text of the number.
* Result: one value.

### `READREALFIELD`

Reads a real number from a field of width w with d decimals (Fw.d).

* `text`: The text of the field.
* `w`: Width of the field.
* `d`: Number of decimals when the text has no point.
* `scale` (optional): Scale factor (nP), default 0.
* `blanks` (optional): How blanks inside the field are read: "null" (BN, default) or "zero" (BZ).
* Result: one value.

### `READREALFIELD32`

Like READREALFIELD, rounded once to single precision.

* `text`: The text of the field.
* `w`: Width of the field.
* `d`: Number of decimals when the text has no point.
* `scale` (optional): Scale factor (nP), default 0.
* `blanks` (optional): How blanks inside the field are read: "null" (BN, default) or "zero" (BZ).
* Result: one value.

### `READINT`

Reads an integer from a field of width w (Iw).

* `text`: The text of the field.
* `w`: Width of the field.
* `blanks` (optional): How blanks inside the field are read: "null" (BN, default) or "zero" (BZ).
* Result: one value.

### `READRADIX`

Reads an unsigned integer in radix 2, 8 or 16 from a field of width w (Bw, Ow, Zw).

* `text`: The text of the field.
* `w`: Width of the field.
* `radix`: Radix: 2, 8 or 16.
* `blanks` (optional): How blanks inside the field are read: "null" (BN, default) or "zero" (BZ).
* Result: one value.

### `READLOGICAL`

Reads a logical value from a field of width w (Lw).

* `text`: The text of the field.
* `w`: Width of the field.
* Result: one value.

### `DIGITSFIXED`

Gives the exact digits of x with d decimals, as text (a tie goes to the even digit).

* `x`: The number.
* `d`: Number of decimals.
* Result: one value.

### `DIGITSEXP`

Gives n significant digits of x and the decimal exponent, as one row: digits, exponent.

* `x`: The number.
* `n`: Number of significant digits.
* Result: a range of cells.

### `EXPANDTABS`

Replaces each tab of a source line by blanks up to the next multiple of 8 columns.

* `line`: The line of source text.
* Result: one value.

### `TRIMTEXT`

Removes the blanks at the end of the text.

* `text`: The text.
* Result: one value.

### `FORMATWRITE`

Writes values with a Fortran FORMAT. Gives one row for each record, in one column.

* `format`: The FORMAT, for example "(I5,F8.2)".
* `values`: The values, in one row or one column.
* `types`: The type of each value: i4, i8, r4, r8, l or aN (for example a5).
* Result: a range of cells.

### `FORMATREAD`

Reads one record with a Fortran FORMAT. Gives one row with one cell for each value.

* `format`: The FORMAT, for example "(I3,A3,L2)".
* `record`: The text of the record.
* `types`: The type of each value: i4, i8, r4, r8, l or aN, in one row or one column.
* Result: a range of cells.

### `FIXEDCOLUMNS`

Cuts one record into fixed columns of the given widths. Gives one row of text.

* `record`: The text of the record.
* `widths`: The width of each column, in one row or one column.
* Result: a range of cells.

Units: the functions use no units. Widths and decimals count characters. Reals are `double` numbers unless the name ends in
`32`. Logical values are TRUE or FALSE. A complex value of FORMATREAD is given as text `re,im`.

## What Excel cannot call

These functions of the WebAssembly package have no Excel function:

* `init`: it loads the WebAssembly file; the add-in calls it once at start.
* `heldBytes`: it is a memory check for programs.
* `FortranioError`: it is the error class; Excel shows #VALUE! or #NUM! instead.

The library also reads and writes unformatted files, namelists and recorded calls, and compares two outputs. These work on
files and on whole programs, so Excel does not offer them. The compare of two ranges is not in this release.

## Release notes

* 0.1.0: first release. Reading of number texts, FORMAT write and read of one record, and fixed columns.

Licence: MIT OR Apache-2.0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
