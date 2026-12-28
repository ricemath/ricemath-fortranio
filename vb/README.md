# Fortranio for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

Read and write the text and binary files of Fortran programs from Visual Basic. The library reads and writes numbers in
Fortran form (`1.5D-3`, `Fw.d` fields), records with a `FORMAT`, list-directed text, unformatted sequential files, and
compares two outputs by their numbers. A Visual Basic program calls the .NET assembly `RiceMath.FortranIo` of this
repository, which calls the compiled C library of the Rust crate `ricemath-fortranio`.

This page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: for Excel, use the page [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md).

## Install

1. Build the C library from the repository:

   ```sh
   cargo build --release -p ricemath-fortranio-capi
   ```

2. Add a project reference to the assembly in your `.vbproj` file:

   ```xml
   <ItemGroup>
     <ProjectReference Include="csharp/src/RiceMath.FortranIo.csproj" />
   </ItemGroup>
   ```

3. Set the environment variable `RICEMATH_FORTRANIO_LIB` to the full path of the built library, for example
   `target/release/libricemath_fortranio_capi.so` (Linux), `libricemath_fortranio_capi.dylib` (macOS) or
   `ricemath_fortranio_capi.dll` (Windows).

## Example

```vb
Imports System
Imports RiceMath.FortranIo

Module Demo
    Sub Main()
        Console.WriteLine(FortranIo.ParseRealFree("1.5D-3").ToString(Globalization.CultureInfo.InvariantCulture))
        Using format As Format = FortranIo.FormatParse("(I5,F8.3,A)")
            Dim values As FortranValue() = {FortranValue.Int4(42), FortranValue.Real8(3.14159), FortranValue.Character("pi")}
            Console.Write(FortranIo.FormatWrite(format, values))
        End Using
        Try
            FortranIo.ParseRealFree("abc")
        Catch e As FortranIoException
            Console.WriteLine($"{e.Kind} {e.Argument} {e.Position}")
        End Try
    End Sub
End Module
```

Output:

```text
0.0015
   42   3.142pi
InvalidInput text 0
```

## Errors

When the C library rejects an input, a `FortranIoException` is thrown. The process does not stop. Use `Try` and `Catch`.
The exception has:

- `Kind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`.
- `Argument`: the name of the input that was rejected, such as `text`.
- `Reason`: a short reason in plain words.
- `Position`: the byte offset in the input, or 0 when it does not apply.

## Results with a standard deviation

This library measures nothing. No function gives a result with a standard deviation or a note.

## Functions

All functions are shared methods of `FortranIo`. Text is UTF-8. Numbers have no units. A function with a single-precision
form has a `F32` name. Every function can throw `FortranIoException`.

| Function | Input | Result |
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

Handles (`Format`, `RecordReader`, `RecordWriter`) are freed by `Dispose`. In Visual Basic, use `Using`.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
