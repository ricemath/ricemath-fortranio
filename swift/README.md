# Fortranio for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

Read and write numbers and records as a Fortran program does, from Swift. The package `RiceMathFortranIo` reads numbers in Fortran form (`1.5D-3`, `1.5+3`, fixed-width fields), reads and writes records with a `FORMAT`, reads and writes list-directed text, reads and writes unformatted sequential files, and compares texts and arrays by their numbers. The code is the Rust library `ricemath-fortranio`, called through its C library. The package has no other dependency.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package is not in a package index: use it as a path dependency.

## Install

You need Swift 6 and Rust (to build the C library).

1. Build the C library: `cargo build --release -p ricemath-fortranio-capi`. This makes `target/release/libricemath_fortranio_capi.so`.
2. In the `Package.swift` of your program, add a path dependency on the `swift/` folder of this repository: `.package(path: "../ricemath-fortranio/swift")`, and add the product `RiceMathFortranIo` to your target.
3. Build and run with the folder of the C library: `swift run -Xlinker -L/path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release`.

## Example

```swift
import RiceMathFortranIo

print(try Fortranio.parseRealFree("1.5D-3"))
let format = try Format("(I5,F8.3)")
print(try format.write([.int4(42), .real8(3.14159)]), terminator: "")
do {
    _ = try Fortranio.parseRealFree("abc")
} catch let error as FortranioError {
    print(error.kind, error.arg, error.position)
}
```

Output:

```text
0.0015
   42   3.142
invalidInput text 0
```

## Errors

When the library rejects an input, the function throws a `FortranioError`. The program goes on. It has:

- `kind`: a `FortranioErrorKind`: `invalidInput`, `length`, `overflow`, `nullPointer` or `internal`;
- `arg`: the name of the argument at fault, for example `text`;
- `position`: the byte offset in the input, 0 when it does not apply;
- `reason`: a short explanation.

A status code of the C library is never given back as a number.

## Results

A result is a `Double`, a `Float`, an integer, a `Bool`, a `String`, bytes, or a Sendable struct (`DigitsExp`, `CompareReport`, `ListResult`). This library measures nothing, so no function gives a result with a standard deviation and a note.

## Threads and memory

Each call keeps no memory after it returns. All functions of `Fortranio` can be called from several threads at the same time. A `Format`, `RecordReader` or `RecordWriter` holds a C object: it is freed when the value goes away. Use one object from one thread at a time.

## Functions

All functions are in the enum `Fortranio`, except the types `Format`, `RecordReader` and `RecordWriter`. A value is a `Value`: `.int4`, `.int8`, `.real4`, `.real8`, `.complex4`, `.complex8`, `.logical` or `.text`. To read, give the kinds you expect: `.int4`, `.real8`, `.text(width: 8)` and so on. Each C function has one Swift call. The `Float` and the `Double` forms share a line. This library has no `bulk` call and no `batch` call.

| C function | Swift call | Inputs and result |
| --- | --- | --- |
| `rm_fortranio_parse_real_free` | `parseRealFree(_:)`, `parseRealFree(_:as: Float.self)` | Reads a real in list-directed form (`1.5D-3`, `1.5+3`, `inf`). Result: `Double` or `Float`. |
| `rm_fortranio_parse_real_free_f32` | `parseRealFree(_:as: Float.self)` | The same, rounded once to `Float`. |
| `rm_fortranio_parse_real_field` | `parseRealField(_:w:d:scale:blanks:)` | Reads an `Fw.d` field of width `w`. No point means the last `d` digits are the fraction. `scale` is the `P` factor. Result: `Double`. |
| `rm_fortranio_parse_real_field_f32` | `parseRealField(_:w:d:scale:blanks:as: Float.self)` | The same, result: `Float`. |
| `rm_fortranio_parse_int_field` | `parseIntField(_:w:blanks:)` | Reads an `Iw` field. Result: `Int64`. |
| `rm_fortranio_parse_radix_field` | `parseRadixField(_:w:radix:blanks:)` | Reads a `Bw`, `Ow` or `Zw` field (`radix` 2, 8 or 16). Result: `UInt64`. |
| `rm_fortranio_parse_logical_field` | `parseLogicalField(_:w:)` | Reads an `Lw` field. Result: `Bool`. |
| `rm_fortranio_digits_fixed` | `digitsFixed(_:d:)` | Exact digits of `x` with `d` places after the point, ties to even. Result: `String`. |
| `rm_fortranio_digits_exp` | `digitsExp(_:n:)` | `n` significant digits of `x` and the decimal exponent. Result: `DigitsExp`. |
| `rm_fortranio_expand_tabs` | `expandTabs(_:)` | Replaces tabs by blanks to the next multiple of 8 columns. Result: `String`. |
| `rm_fortranio_trim` | `trim(_:)` | Removes the blanks at the end, as Fortran `TRIM` does. Result: `String`. |
| `rm_fortranio_format_parse` | `Format(_:)` | Parses a `FORMAT` such as `(I5,F8.3)`. |
| `rm_fortranio_format_free` | end of the life of a `Format` | Frees the parsed `FORMAT`. |
| `rm_fortranio_format_read` | `Format.read(_:expecting:)` | Reads values from records joined by newlines. Result: `[Value]`. |
| `rm_fortranio_format_write` | `Format.write(_:)` | Writes values. Result: the records, each ended by a newline, as `String`. |
| `rm_fortranio_list_read` | `listRead(_:decimalComma:expecting:)` | Reads list-directed text. Result: `ListResult` with the values and a flag for each value left unset by a null item. |
| `rm_fortranio_list_write` | `listWrite(_:lineLength:)` | Writes list-directed text as gfortran does. Result: `String`. |
| `rm_fortranio_records_new` | `RecordReader(_:marker:endian:)` | Opens a reader on the bytes of an unformatted file. `marker` is 4 or 8. |
| `rm_fortranio_records_free` | end of the life of a `RecordReader` | Frees the reader. |
| `rm_fortranio_records_next` | `RecordReader.next()` | Result: the next record as `[UInt8]`, or `nil` at the end. |
| `rm_fortranio_writer_new` | `RecordWriter(marker:endian:)` | Opens a writer. |
| `rm_fortranio_writer_free` | end of the life of a `RecordWriter` | Frees the writer. |
| `rm_fortranio_writer_write` | `RecordWriter.write(_:)` | Appends one record (`[UInt8]`). |
| `rm_fortranio_writer_bytes` | `RecordWriter.bytes()` | Result: the bytes written so far, as `[UInt8]`. |
| `rm_fortranio_compare_text` | `compareText(_:_:options:)` | Compares two texts by their numbers. Pass `nil` for exact numbers. Result: `CompareReport` (`equal`, `text`). |
| `rm_fortranio_compare_arrays` | `compareArrays(_:_:shape:options:)` | Compares two column-major `[Double]` arrays. Result: `CompareReport`. |
| `rm_fortranio_compare_arrays_f32` | `compareArrays(_:_:shape:options:)` | The same for `[Float]`. |
| `rm_fortranio_replay_report` | `replayReport(_:absTol:relTol:)` | Replays recorded calls against their own recorded outputs. Result: `CompareReport`. |

`CompareOptions` holds `absTol`, `relTol`, `printedDigits`, `nanEqual` and `exactBlanks`. All fields have a default, so `CompareOptions(absTol: 1e-6)` sets one tolerance.

No function of the C library is left out. The `NAMELIST` groups, the capture writers and the fixed-column splitter of the Rust library are not in the C library, so they are not in this package.

## Release notes

0.1.0: first version, for Swift 6 on Linux. All functions of the C library have a Swift call. The tests replay the gfortran data of the library bit for bit and run the library from 4 threads. The parts for iPhone and Mac are not in this release.

More: <https://github.com/ricemath/ricemath-fortranio/tree/main/swift>

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
