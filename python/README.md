# pyrmathfortranio

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

Read and write the text and binary files of Fortran programs from Python: numbers in Fortran form, records with a
`FORMAT`, list-directed I/O, `NAMELIST` groups, unformatted sequential files, number-aware comparison, and capture
replay. Backed by the Rust crate `ricemath-fortranio` through its C shared library via `ctypes`. No runtime
dependencies; Python 3.10 or later; includes `py.typed`.

## What it does

- **Fortran numbers**: `1.5D-3`, `1.5+3`, `inf`, fixed-width `Fw.d`/`Iw`/`Bw`/`Ow`/`Zw`/`Lw` fields with `BN`/`BZ`
  blank modes and `kP` scale factors, and exact decimal rounding (ties to even, matching gfortran).
- **FORMAT and list-directed I/O**: read and write records with Fortran `FORMAT` descriptors and gfortran-compatible
  list-directed rules.
- **Unformatted sequential files (`read_unformatted`)**: SciPy's `scipy.io.FortranFile` reads simple unformatted files
  with fixed 4-byte markers and a known byte order. `read_unformatted` adds:
  - **gfortran subrecords**: transparently joins records split across negative/positive subrecord markers
    (such as files written past the 2 GiB marker limit or with `-fmax-subrecord-length`).
  - **8-byte record markers**: supports both 4-byte and 8-byte markers in little- or big-endian byte order.
  - **Automatic layout detection**: detects marker size and byte order from the file bytes when not specified.
  - Optional NumPy array decoding when `dtype` is passed and NumPy is installed (with no hard dependency on NumPy).
- **NAMELIST**: `Namelist` provides a dict-like class for reading and writing Fortran `&GROUP ... /` blocks.
- **Number-aware compare**: `compare_files(a, b, rel=..., abs=...)` returns a report with `.ok` and prints itself, so
  `assert compare_files(...).ok` works directly in tests. Also available from the command line as
  `python -m pyrmathfortranio compare old new`.

## Install

```sh
pip install pyrmathfortranio
```

Wheels bundle the compiled C shared library (`libricemath_fortranio_capi.so` / `.dylib` / `.dll`). When running from a
source checkout, build the C library first:

```sh
cargo build --release -p ricemath-fortranio-capi
```

## Example

```python
import pyrmathfortranio as fio

print(fio.parse_real_free("1.5D-3"))
print(fio.write_formatted("(I5,F8.3,A)", [42, 3.14159, "pi"], ["i4", "r8", "a"]))
print(fio.read_formatted("(F6.2/F5.0)", ["1234", "12+3"], ["r8", "r8"]))

nml = fio.Namelist.parse("&SIM n = 3, dt = 1.0D-3, ok = .TRUE. /")
print(nml.name, nml["n"], nml["dt"], nml["ok"])

try:
    fio.parse_real_free("abc")
except fio.FortranioError as err:
    print(err.kind, err.name, err.position)
```

Output:

```text
0.0015
['   42   3.142pi']
[12.34, 12000.0]
sim 3 0.001 True
invalid_input text 0
```

## Errors

When the Rust library rejects an input or argument, a `FortranioError` (which is a subclass of `ValueError`) is raised.
Numeric overflows raise `FortranioOverflowError` (a subclass of both `FortranioError` and `OverflowError`). Every
exception exposes:

- `kind`: error category (`"invalid_input"`, `"length"`, `"overflow"`, `"null_pointer"`, `"internal"`).
- `name`: the offending argument name (for example `"text"`, `"w"`, `"records"`, `"values"`, `"shape"`).
- `reason`: a human-readable explanation.
- `position`: byte offset in the input text or buffer (`0` when not applicable).

## Command line

```sh
python -m pyrmathfortranio compare old.out new.out --rel 1e-6 --abs 1e-9
```

Exits `0` when the files agree within the tolerances, `1` when differences are found, and `2` on an error.

## Functions and classes

| Name | Description |
| --- | --- |
| `parse_real_free(text)` | Parse a list-directed real (`float`, binary64). |
| `parse_real_free_f32(text)` | Parse a list-directed real rounded once to binary32. |
| `parse_real_field(text, w, d, scale=0, blanks="null")` | Parse an `Fw.d` fixed-width real field. |
| `parse_real_field_f32(text, w, d, scale=0, blanks="null")` | Parse an `Fw.d` field rounded once to binary32. |
| `parse_int_field(text, w, blanks="null")` | Parse an `Iw` 64-bit signed integer field. |
| `parse_radix_field(text, w, radix, blanks="null")` | Parse a `Bw`, `Ow`, or `Zw` unsigned 64-bit integer field. |
| `parse_logical_field(text, w)` | Parse an `Lw` logical field (`bool`). |
| `digits_fixed(x, d)` | Exact decimal digits of `x` to `d` decimal places (ties to even). |
| `digits_exp(x, n)` | `(digits, exponent)` with `n` significant digits of `x`. |
| `trim(text)` | Remove trailing ASCII spaces (Fortran `TRIM`). |
| `expand_tabs(line)` | Expand tabs to 8-column tab stops. |
| `fixed_columns(line, widths, tabs=False)` | Split a card image into fixed-width character fields. |
| `Format(text)` | Compiled Fortran `FORMAT` handle (context manager). |
| `read_formatted(format, records, kinds)` | Read typed values from text records using a `FORMAT`. |
| `read_formatted_with(format, records, kinds, options=None)` | Read formatted records with read options. |
| `write_formatted(format, values, kinds=None)` | Format values into text records using a `FORMAT`. |
| `write_formatted_to(format, values, out, kinds=None)` | Write formatted records into a list or writable text stream. |
| `read_list(text, kinds, out=None)` | Read values from Fortran list-directed text. |
| `read_list_with(text, kinds, out=None, options=None, *, decimal_comma=False)` | Read list-directed text with options. |
| `write_list(values, line_length=0, kinds=None)` | Write values in gfortran list-directed form. |
| `Records(data, marker=4, endian="little")` | Sequential unformatted record reader (iterator & context manager). |
| `iter_records(data, marker=4, endian="little")` | Iterator yielding each unformatted record as `bytes`. |
| `RecordWriter(marker=4, endian="little")` | Sequential unformatted record writer. |
| `write_records(records, marker=4, endian="little")` | Encode records into sequential unformatted bytes. |
| `detect_layout(first, file_len=None)` | Detect candidate `(marker, endian)` layouts of an unformatted file. |
| `parse_layout(text)` | Parse a record field layout string such as `"i4, 3*r8, a10"`. |
| `read_unformatted(path, dtype=None, *, marker=None, endian=None)` | Iterate over records in an unformatted file (`bytes` or NumPy arrays). |
| `Namelist(name, data=None)` | Dict-like Fortran `NAMELIST` group (`Namelist.parse`, `Namelist.parse_all`, `to_fortran`). |
| `compare_text(a, b, opts=None, *, abs_tol=0.0, rel_tol=0.0, ...)` | Compare two texts by their numbers; returns `CompareReport`. |
| `compare_arrays(a, b, shape, opts=None, *, abs_tol=0.0, rel_tol=0.0, ...)` | Compare two column-major binary64 arrays; returns `CompareReport`. |
| `compare_arrays_f32(a, b, shape, opts=None, *, abs_tol=0.0, rel_tol=0.0, ...)` | Compare two column-major binary32 arrays; returns `CompareReport`. |
| `compare_files(a, b, *, rel=0.0, abs=0.0, ...)` | Compare two text files; returns `CompareReport` with `.ok` and `__str__`. |
| `replay(cases, abs_tol=0.0, rel_tol=0.0)` | Replay recorded `rmcase 1` calls and return a `CompareReport`. |
| `encode_header()` | Return the `rmcase 1` binary file header. |
| `encode_call(c)` | Encode a recorded call dict in `rmcase 1` format. |
| `reduce(report, n)` | Select up to `n` worst-difference calls plus range extremes. |
| `extract(cases, keep)` | Extract selected call numbers into a new `rmcase 1` byte stream. |

Licence: MIT OR Apache-2.0. Copyright (c) 2026 Kevin J. Rice.

## Release notes

- 0.1.0: first release. There is no published package yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
