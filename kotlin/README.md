# Fortranio for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

Read and write numbers and records as a Fortran program does, from Kotlin. The package `com.ricemath.fortranio.kotlin`
is a thin layer over the Java package of this library. It has named and default arguments, and results with field names.
It reads numbers in Fortran form (`1.5D-3`, `1.5+3`, fixed-width fields), reads and writes records with a `FORMAT`,
reads and writes list-directed text, reads and writes unformatted sequential files, and compares texts and arrays by
their numbers. The code is the Rust library `ricemath-fortranio`, called through its C library. Kotlin makes no
calculation and no native call.

This package runs on the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

This package is not on a package index. Build it from the source folder.

1. Build the C library: `cargo build --release -p ricemath-fortranio-capi`.
2. Compile the Java sources: `javac --release 22 -d build/java $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin sources: `kotlinc -jvm-target 22 -cp build/java -d build/kotlin $(find kotlin/src/main/kotlin -name '*.kt')`.
4. Run with `java --enable-native-access=ALL-UNNAMED -Dricemath.fortranio.lib=<path of the C library>` and the class
   path `build/kotlin:build/java:` plus the file `kotlin-stdlib.jar` of your Kotlin compiler.

You need Java 22 or later and Kotlin 2 or later. When the C library cannot be found, the error message names the
property `ricemath.fortranio.lib`.

## Example

```kotlin
import com.ricemath.fortranio.kotlin.Format
import com.ricemath.fortranio.kotlin.Fortranio
import com.ricemath.fortranio.kotlin.FortranioException
import com.ricemath.fortranio.kotlin.Values

fun main() {
    println(Fortranio.parseRealFree("1.5D-3"))
    Format.parse("(I5,F8.3)").use { f ->
        print(f.write(Values.int4(42), Values.real8(3.14159)))
    }
    println(Fortranio.parseRealField("1234", width = 4, decimals = 2))
    val digits = Fortranio.digitsExp(1234.5, digits = 3)
    println("${digits.digits} ${digits.exponent}")
    try {
        Fortranio.parseRealFree("abc")
    } catch (e: FortranioException) {
        println("${e.kind()} ${e.arg()} ${e.position()}")
    }
}
```

Output:

```text
0.0015
   42   3.142
12.34
123 3
INVALID_INPUT text 0
```

## Errors

When the library rejects an input, a `FortranioException` (unchecked) is thrown. The process goes on. Read it with:

- `kind()`: the class of the error: `INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER`, `INTERNAL`, or `LIBRARY` when the C
  library cannot be loaded;
- `arg()`: the name of the argument at fault, for example `text`;
- `position()`: the byte offset in the input, 0 when it does not apply;
- `reason()`: a short explanation.

A status code of the C library is never given back as a number.

## Results with a standard deviation

This version of the C library has no function with an uncertain result, no standard deviation and no note. It also has
no `bulk` call and no `batch` call. A later version adds them to this page.

## Results with field names

`digitsExp` gives a `DigitsExp` with `digits` and `exponent`. `listRead` gives a `ListResult` with `values` and
`defaulted`. The compare functions give a `CompareReport` with `equal` and `text`. A `CompareOptions` has the fields
`absTol`, `relTol`, `printedDigits`, `nanEqual` and `exactBlanks`; each has a default, so `CompareOptions(absTol = 1e-6)` is valid.

## Functions

The functions are in the object `Fortranio`; `Format`, `RecordReader` and `RecordWriter` are classes that hold a C object:
close them with `use`. Make a value with `Values.int4`, `int8`, `real4`, `real8`, `complex4`, `complex8`, `logical` or
`text`. To read, give placeholders made with `Values.expect(Kind)` or `Values.expectText(width)`. A function with a
`float` form (`F32`) has its own line. Each C function has one Kotlin call:

| C function | Kotlin call | Inputs and result |
| --- | --- | --- |
| `rm_fortranio_parse_real_free` | `Fortranio.parseRealFree(text)` | Reads a real in list-directed form (`1.5D-3`, `1.5+3`, `inf`). Returns `double`. |
| `rm_fortranio_parse_real_free_f32` | `Fortranio.parseRealFreeF32(text)` | The same, rounded once to `float`. |
| `rm_fortranio_parse_real_field` | `Fortranio.parseRealField(text, width, decimals, scale, blanks)` | Reads an `Fw.d` field of width `w`. No point means the last `d` digits are the fraction. `scale` is the `P` factor. Returns `double`. |
| `rm_fortranio_parse_real_field_f32` | `Fortranio.parseRealFieldF32(text, width, decimals, scale, blanks)` | The same, returns `float`. |
| `rm_fortranio_parse_int_field` | `Fortranio.parseIntField(text, width, blanks)` | Reads an `Iw` field. Returns `long`. |
| `rm_fortranio_parse_radix_field` | `Fortranio.parseRadixField(text, radix, width, blanks)` | Reads a `Bw`, `Ow` or `Zw` field (`radix` 2, 8 or 16). Returns an unsigned 64-bit number in a `long`. |
| `rm_fortranio_parse_logical_field` | `Fortranio.parseLogicalField(text, width)` | Reads an `Lw` field. Returns `boolean`. |
| `rm_fortranio_digits_fixed` | `Fortranio.digitsFixed(x, places)` | Exact digits of `x` with `d` places after the point, ties to even. Returns `String`. |
| `rm_fortranio_digits_exp` | `Fortranio.digitsExp(x, digits)` | `n` significant digits of `x` and the decimal exponent. Returns a `DigitsExp` record. |
| `rm_fortranio_expand_tabs` | `Fortranio.expandTabs(text)` | Replaces tabs by blanks to the next multiple of 8 columns. |
| `rm_fortranio_trim` | `Fortranio.trim(text)` | Removes the blanks at the end, as Fortran `TRIM`. |
| `rm_fortranio_format_parse` | `Format.parse(text)` | Parses a `FORMAT` such as `(I5,F8.3)`. Close it when done. |
| `rm_fortranio_format_free` | `Format.close()` | Frees the parsed `FORMAT`. |
| `rm_fortranio_format_read` | `Format.read(records, vararg expected)` | Reads values from records joined by newlines. Returns `Value[]`. |
| `rm_fortranio_format_write` | `Format.write(vararg values)` | Writes values. Returns the records, each ended by a newline. |
| `rm_fortranio_list_read` | `Fortranio.listRead(text, vararg expected, decimalComma)` | Reads list-directed text. Returns a `ListResult` with the values and a flag for each value left unset by a null item. |
| `rm_fortranio_list_write` | `Fortranio.listWrite(vararg values, lineLength)` | Writes list-directed text as gfortran does. Returns `String`. |
| `rm_fortranio_records_new` | `RecordReader(data, marker, endian)` | Opens a reader on the bytes of an unformatted file. `marker` is 4 or 8. |
| `rm_fortranio_records_free` | `RecordReader.close()` | Frees the reader. |
| `rm_fortranio_records_next` | `RecordReader.next()` | Returns the next record as `byte[]`, or `null` at the end. |
| `rm_fortranio_writer_new` | `RecordWriter(marker, endian)` | Opens a writer. |
| `rm_fortranio_writer_free` | `RecordWriter.close()` | Frees the writer. |
| `rm_fortranio_writer_write` | `RecordWriter.write(data)` | Appends one record. |
| `rm_fortranio_writer_bytes` | `RecordWriter.bytes()` | Returns the bytes written so far. |
| `rm_fortranio_compare_text` | `Fortranio.compareText(a, b, options)` | Compares two texts by their numbers. Pass `null` for exact numbers. Returns a `CompareReport` record (`equal`, `text`). |
| `rm_fortranio_compare_arrays` | `Fortranio.compareArrays(DoubleArray, DoubleArray, shape, options)` | Compares two column-major arrays. Returns a `CompareReport`. |
| `rm_fortranio_compare_arrays_f32` | `Fortranio.compareArrays(FloatArray, FloatArray, shape, options)` | The same for `float`. |
| `rm_fortranio_replay_report` | `Fortranio.replayReport(cases, absTol, relTol)` | Replays recorded calls against their own recorded outputs. Returns a `CompareReport`. |

`Fortranio.readUnformatted(file, marker, endian)` reads all the records of a file. No function of the C library is
left out: the file `kotlin/not-in-this-package.tsv` has no entry. The `NAMELIST` groups, the capture writers and the
fixed-column splitter of the Rust library are not in the C library, so they are not in this package.

## Release notes

0.1.0: first version. All functions of the C library have a Kotlin call. The tests replay the gfortran fixtures of the
library with the same tolerances as the Java tests.

More: <https://github.com/ricemath/ricemath-fortranio/tree/main/kotlin>

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
