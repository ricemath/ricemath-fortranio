# ricemath-fortranio for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

Read and write numbers and records as a Fortran program does, from COBOL (GnuCOBOL 3 or later).
The code is the Rust library `ricemath-fortranio`, called through its C library with `CALL`.

## What it does

- Writes values with a Fortran FORMAT such as `(I5,F8.3)`, as gfortran does.
- Reads values with a FORMAT from text records.
- Reads the records of unformatted sequential files (4 or 8 byte markers, both byte orders).
- Compares two texts or two arrays of doubles by their numbers, with a tolerance.

## Install

You need `cobc` (GnuCOBOL 3 or later) and the C library `ricemath_fortranio_capi`.
Build the C library with `cargo build -p ricemath-fortranio-capi` in the repository.
It makes `libricemath_fortranio_capi.a` (static) and `libricemath_fortranio_capi.so` (shared).

Copy the folder `copybooks/` to your project. Compile with static calls:

```sh
cobc -x -free -fstatic-call -I copybooks -o myprog myprog.cob \
    libricemath_fortranio_capi.a -lpthread -ldl -lm
```

For the shared library, leave out `-fstatic-call` and use `-L<folder> -lricemath_fortranio_capi`.

## Copybooks

| Copybook | Content |
| --- | --- |
| `RMFIOCON.cpy` | Status codes (`RMFIO-OK` ...) and kind codes (`RMFIO-KIND-REAL8` ...). |
| `RMFIODET.cpy` | `rm_fortranio_detail`: kind, position, argument, reason of an error. |
| `RMFIOVAL.cpy` | `rm_fortranio_value`: one tagged value (kind, integer, real, imaginary, text). |
| `RMFIOOPT.cpy` | `rm_fortranio_compare_options`: tolerances and flags of a comparison. |

## How arguments are passed

- A C `double` is `COMP-2`. A C `float` is `COMP-1`.
- `int32_t` is `BINARY-LONG`. `int64_t` is `BINARY-DOUBLE`. `size_t` and `uint64_t` are `BINARY-DOUBLE UNSIGNED`.
- A scalar that C takes by value is passed `BY VALUE`, with a variable of the exact width (not a literal).
- A pointer to a buffer, a result or a struct is passed `BY REFERENCE`.
- A handle is a `USAGE POINTER`. Pass it `BY VALUE` to a function, and `BY REFERENCE` to the function that makes it.
- The status is the result: use `RETURNING` with a `BINARY-LONG`.
- Text that C returns ends with a zero byte (and each record with a line feed). Cut it with `UNSTRING ... DELIMITED BY X"0A"`.
- Text that you give is not zero ended: pass its length.
- Pass the null pointer as `BY VALUE` of a `USAGE POINTER` that you set `TO NULL`.

## Example

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. DEMO.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMFIOCON.
COPY RMFIODET.
COPY RMFIOVAL.
01  FMT-TEXT    PIC X(8) VALUE "(F8.3)".
01  FMT-LEN     BINARY-DOUBLE UNSIGNED VALUE 6.
01  FMT-HANDLE  USAGE POINTER.
01  ONE         BINARY-DOUBLE UNSIGNED VALUE 1.
01  OUT-TEXT    PIC X(80).
01  OUT-CAP     BINARY-DOUBLE UNSIGNED VALUE 80.
01  NEEDED      BINARY-DOUBLE UNSIGNED.
01  RC          BINARY-LONG.
01  LINE-OUT    PIC X(80).
PROCEDURE DIVISION.
    CALL "rm_fortranio_format_parse" USING
        BY REFERENCE FMT-TEXT BY VALUE FMT-LEN
        BY REFERENCE FMT-HANDLE BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    MOVE LOW-VALUES TO RMFIO-VALUE
    MOVE RMFIO-KIND-REAL8 TO RMV-KIND
    MOVE 3.14159 TO RMV-RE
    CALL "rm_fortranio_format_write" USING
        BY VALUE FMT-HANDLE
        BY REFERENCE RMFIO-VALUE BY VALUE ONE
        BY REFERENCE OUT-TEXT BY VALUE OUT-CAP
        BY REFERENCE NEEDED BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    IF RC = 0
        UNSTRING OUT-TEXT DELIMITED BY X"0A" INTO LINE-OUT
        DISPLAY "[" FUNCTION TRIM(LINE-OUT TRAILING) "]"
    ELSE
        DISPLAY "error " RC ": " FUNCTION TRIM(RMD-REASON)
    END-IF
    CALL "rm_fortranio_format_free" USING BY VALUE FMT-HANDLE
    STOP RUN.
```

Output:

```text
[   3.142]
```

## How to read an error

Each function returns a status. `0` is success.

| Status | Name | Meaning |
| --- | --- | --- |
| 1 | `RMFIO-INVALID-INPUT` | The input is not valid. |
| 2 | `RMFIO-LENGTH` | A length is wrong or your buffer is too small. `needed` has the size to use. |
| 3 | `RMFIO-OVERFLOW` | A value does not fit its type. |
| 4 | `RMFIO-NULL-POINTER` | A required pointer is null. |
| 5 | `RMFIO-INTERNAL` | A bug in the library. |

On an error, the `RMFIO-DETAIL` that you passed has the kind (`RMD-KIND`), the position (`RMD-POSITION`),
the name of the argument (`RMD-ARG`) and the reason in words (`RMD-REASON`). The program does not stop:
you decide what to do.

## Functions

Inputs are text and numbers; there are no units. Names are the C names.

### `rm_fortranio_format_parse`, `rm_fortranio_format_free`

Parses a FORMAT such as `(I5,2(F8.3,1X),A)` and gives a handle. Free the handle when you are done.
An error gives a position and the missing part.

### `rm_fortranio_format_write`

Writes values with a FORMAT. You give an array of `RMFIO-VALUE` (kind and value), a buffer and its size.
The records are joined, each ended by a line feed, and the text ends with a zero byte.
Result: the text as gfortran writes it. If the buffer is too small, the status is `RMFIO-LENGTH`.

### `rm_fortranio_format_read`

Reads values with a FORMAT. You give the records (each ended by a line feed) and an array of `RMFIO-VALUE`
with the kind of each wanted value set. Short records are filled with blanks. The values are set on success.
An error names the record, the column and the descriptor.

### `rm_fortranio_records_new`, `rm_fortranio_records_next`, `rm_fortranio_records_free`

Reads the records of an unformatted sequential file that you hold in memory. Give the bytes, the marker
size (4 or 8) and the byte order (0 little, 1 big). Each call of `rm_fortranio_records_next` gives the next record
and sets `has_record` to 0 at the end of the data. A record of 0 bytes is valid. Records of several
subrecords are joined. If your buffer is too small, `needed` is set and the reader does not move.

### `rm_fortranio_compare_text`

Compares two texts by their numbers (`D` exponent, no exponent letter, `3*1.5`, `Inf`, `NaN`).
The other text must be equal after blanks are joined. Give the options (`RMFIO-COMPARE-OPTIONS`:
`RMO-ABS-TOL`, `RMO-REL-TOL`, `RMO-PRINTED-DIGITS`, `RMO-NAN-EQUAL`, `RMO-EXACT-BLANKS`) or a null pointer for exact numbers.
Result: `equal` (1 or 0) and a report text.

### `rm_fortranio_compare_arrays`

The same comparison for two arrays of `COMP-2` of a given shape (column-major).

## Functions not in this binding

The C library has more functions. They work with `CALL` in the same way, but this binding has no
copybook example and no test for them yet:

- `rm_fortranio_parse_real_free`, `rm_fortranio_parse_real_field`, `rm_fortranio_parse_int_field`,
  `rm_fortranio_parse_radix_field`, `rm_fortranio_parse_logical_field` (and the `_f32` forms): number readers.
- `rm_fortranio_digits_fixed`, `rm_fortranio_digits_exp`, `rm_fortranio_expand_tabs`, `rm_fortranio_trim`.
- `rm_fortranio_list_read`, `rm_fortranio_list_write`: list-directed input and output.
- `rm_fortranio_writer_new`, `rm_fortranio_writer_write`, `rm_fortranio_writer_bytes`, `rm_fortranio_writer_free`:
  writing unformatted records.
- `rm_fortranio_compare_arrays_f32` (arrays of `COMP-1`) and `rm_fortranio_replay_report`.

The C library has no function that takes a callback, so no `PROCEDURE-POINTER` is needed.
Every function of the header can be called from COBOL; none is excluded by its types.

## Release notes

0.001: first version. FORMAT write and read, unformatted record reader and compare, checked against the
gfortran fixtures of the library.

Source: <https://github.com/ricemath/ricemath-fortranio/tree/main/cobol>

Licence: MIT OR Apache-2.0. Copyright (c) 2026 Kevin J. Rice.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
