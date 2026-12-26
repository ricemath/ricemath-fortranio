# RiceMath.FortranIo for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

Read and write the text and binary files of Fortran programs from C#, F# and Visual Basic. The library reads and writes
numbers in Fortran form (`1.5D-3`, `Fw.d` fields), records with a `FORMAT`, list-directed text, unformatted sequential
files, and compares two outputs by their numbers. It calls the compiled C library of the Rust crate
`ricemath-fortranio`. It needs .NET 10 or later and no other package.

## Install

Put the C library next to your program, or set the environment variable `RICEMATH_FORTRANIO_LIB` to its full path. The
file name is `libricemath_fortranio_capi.so` (Linux), `libricemath_fortranio_capi.dylib` (macOS) or
`ricemath_fortranio_capi.dll` (Windows). Build it from the repository:

```sh
cargo build --release -p ricemath-fortranio-capi
```

The library looks for the file in this order: the variable `RICEMATH_FORTRANIO_LIB`, then `runtimes/<rid>/native/` next to
the assembly, then the system search path. When none works, the error names the variable and the file name. Then add a
reference to the assembly `RiceMath.FortranIo`.

## Example

```csharp
using System;
using RiceMath.FortranIo;

Console.WriteLine(FortranIo.ParseRealFree("1.5D-3"));
using Format format = FortranIo.FormatParse("(I5,F8.3,A)");
Console.Write(FortranIo.FormatWrite(format,
    new[] { FortranValue.Int4(42), FortranValue.Real8(3.14159), FortranValue.Character("pi") }));
try
{
    FortranIo.ParseRealFree("abc");
}
catch (FortranIoException e)
{
    Console.WriteLine($"{e.Kind} {e.Argument} {e.Position}");
}
```

Output:

```text
0.0015
   42   3.142pi
InvalidInput text 0
```

F#:

```fsharp
open RiceMath.FortranIo

printfn "%g" (FortranIo.ParseRealFree "1.5D-3")
```

Visual Basic:

```vb
Imports RiceMath.FortranIo

Module Demo
    Sub Main()
        Console.WriteLine(FortranIo.ParseRealFree("1.5D-3"))
    End Sub
End Module
```

## Errors

When the C library rejects an input, a `FortranIoException` is thrown. The process does not stop. The exception has:

- `Kind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`.
- `Argument`: the name of the input that was rejected, such as `text`.
- `Reason`: a short reason in plain words.
- `Position`: the byte offset in the input, or 0 when it does not apply.

A status code of the C library never reaches your code as a number. No function of this library takes a callback.

## Functions

All functions are static methods of `FortranIo`. Text is UTF-8. Numbers have no units. A function with a single-precision
form has a `F32` name (or a `float` overload for a slice). Every function can throw `FortranIoException`.

| Method | Input | Result |
| --- | --- | --- |
| `ParseRealFree(text)` | List-directed real: `1.5`, `.5`, `1E3`, `1D3`, `1.5+3`, `inf`, `nan`. | `double`. Too large gives infinity. |
| `ParseRealFreeF32(text)` | The same. | `float`. |
| `ParseRealField(text, w, d, scale, blanksZero)` | An `Fw.d` field; `scale` is the `P` factor; `blanksZero` reads blanks as zeros (`BZ`). | `double`. No point means the last `d` digits are the fraction. |
| `ParseRealFieldF32(...)` | The same. | `float`. |
| `ParseIntField(text, w, blanksZero)` | An `Iw` field. | `long`. Above 64 bits: `Overflow`. |
| `ParseRadixField(text, w, radix, blanksZero)` | A `Bw`, `Ow` or `Zw` field; `radix` is 2, 8 or 16. | `ulong`. |
| `ParseLogicalField(text, w)` | An `Lw` field. | `bool`. |
| `DigitsFixed(x, d)` | A `double` and the places after the point. | Exact digits as text; a tie goes to the even digit. |
| `DigitsExp(x, n)` | A `double` and the number of significant digits. | `DigitsExpResult(Digits, Exponent)`. |
| `ExpandTabs(text)` | Text with tabs. | Text with tabs replaced by blanks to the next multiple of 8 columns. |
| `Trim(text)` | Text. | Text without the blanks at its end, as Fortran `TRIM`. |
| `FormatParse(text)` | A `FORMAT` such as `(I5,F8.3)`. | A `Format` handle. Dispose it to free it. |
| `FormatRead(format, records, start)` | Records, each ended by a newline; `start` gives the kind of each value (and the width of a text). | `FortranValue[]`. |
| `FormatWrite(format, values)` | A `Format` and values. | The records as text, each ended by a newline. |
| `ListRead(text, decimalComma, start)` | List-directed text; `start` gives the kind and the start value of each item. | `ListReadResult(Values, Defaulted)`. A null item leaves its start value. |
| `ListWrite(values, lineLength)` | Values; a line length of 0 takes the default. | The list-directed text, each record ended by a newline. |
| `RecordsNew(data, marker, endian)` | The bytes of an unformatted file; `marker` is 4 or 8. | A `RecordReader` handle. Dispose it. |
| `RecordsNext(reader)` | A `RecordReader`. | The next record as `byte[]`, or `null` at the end. |
| `WriterNew(marker, endian)` | The marker size and byte order. | A `RecordWriter` handle. Dispose it. |
| `WriterWrite(writer, data)` | One record. | Nothing. |
| `WriterBytes(writer)` | A `RecordWriter`. | The bytes written so far. |
| `CompareText(a, b, options)` | Two texts; `CompareOptions` has `AbsTol`, `RelTol`, `PrintedDigits`, `NanEqual`, `ExactBlanks`. Null options compare exact numbers. | `CompareReport(Equal, Text)`. |
| `CompareArrays(a, b, shape, options)` | Two column-major arrays as `ReadOnlySpan<double>` or `ReadOnlySpan<float>`, and the shape. | `CompareReport`. |
| `ReplayReport(cases, absTol, relTol)` | The bytes of a recorded-call file. | `CompareReport`. |

Helpers on top of these: `ReadRecords(path or Stream, marker, endian)`, `WriteRecords(path or Stream, records, marker,
endian)` and `CompareFiles(pathA, pathB, options)`.

The C library has three functions without a method of their own. `rm_fortranio_format_free`, `rm_fortranio_records_free`
and `rm_fortranio_writer_free` free a handle. They run when you call `Dispose` on a `Format`, `RecordReader` or
`RecordWriter`; a call from your code could free a handle twice.

## Release notes

- 0.1.0: first release. All functions of the C library, `FortranIoException`, handles with `Dispose`.

More: <https://github.com/ricemath/ricemath-fortranio/tree/main/csharp>

Licence: MIT OR Apache-2.0. Copyright (c) 2026 Kevin J. Rice.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
