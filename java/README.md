# Fortranio for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

Read and write numbers and records as a Fortran program does, from Java. The package `com.ricemath.fortranio` reads
numbers in Fortran form (`1.5D-3`, `1.5+3`, fixed-width fields), reads and writes records with a `FORMAT`, reads and
writes list-directed text, reads and writes unformatted sequential files, and compares texts and arrays by their
numbers. The code is the Rust library `ricemath-fortranio`, called through its C library with the Foreign Function and
Memory API. There is no JNI and no other package to install.

Languages: [C](../docs/c-api.md) · [Python](../python/README.md) · [Perl](../perl/README.md) · [JavaScript](../wasm/js/README.md) · Java · [Excel](../excel-xll/README.md)


## Install

You need Java 22 or later. The jar holds the C library for each platform, so there is nothing else to install.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-fortranio</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle:

```text
implementation("com.ricemath:ricemath-fortranio:0.1.0")
```

Run with `--enable-native-access=ALL-UNNAMED`.

Platforms in the jar: linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64. The library is read from
`native/<os>-<arch>/<file>` in the jar, written to a private temporary folder, loaded, and removed at the end.

To use your own build (`cargo build --release -p ricemath-fortranio-capi`), set the property or the variable below.

The library is found in this order:

1. the file named by the system property `ricemath.fortranio.lib`;
2. the file named by the environment variable `RICEMATH_FORTRANIO_LIB`;
3. the library packed in the jar, under `/native/<os>-<arch>/`;
4. the system library path.

When none works, the error message names the platform, the property `ricemath.fortranio.lib` and the expected file name.

## Example

```java
import com.ricemath.fortranio.Fortranio;
import com.ricemath.fortranio.FortranioException;
import com.ricemath.fortranio.Value;

public class Example {
    public static void main(String[] args) {
        System.out.println(Fortranio.parseRealFree("1.5D-3"));
        try (Fortranio.Format f = Fortranio.Format.parse("(I5,F8.3)")) {
            System.out.print(f.write(Value.int4(42), Value.real8(3.14159)));
        }
        try {
            Fortranio.parseRealFree("abc");
        } catch (FortranioException e) {
            System.out.println(e.kind() + " " + e.arg() + " " + e.position());
        }
    }
}
```

Output:

```text
0.0015
   42   3.142
INVALID_INPUT text 0
```

## Errors

When the library rejects an input, a `FortranioException` (unchecked) is thrown. The process goes on. It has:

- `kind()`: an `ErrorKind`: `INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER`, `INTERNAL`, or `LIBRARY` when the C
  library cannot be loaded;
- `arg()`: the name of the argument at fault, for example `text`;
- `position()`: the byte offset in the input, 0 when it does not apply;
- `reason()`: a short explanation.

A status code of the C library is never given back as a number.

## Threads and memory

Each call uses its own confined arena and keeps no memory after it returns. All static methods can be called from
several threads at the same time. A `Format`, `RecordReader` or `RecordWriter` holds a C object: close it with
`try`-with-resources, and use one object from one thread at a time.

## Functions

All static methods are in the class `Fortranio`. A value is a `Value`; make one with `Value.int4`, `int8`, `real4`,
`real8`, `complex4`, `complex8`, `logical` or `text`. To read, give placeholders made with `Value.expect(Kind)` or
`Value.expectText(width)`. Each C function has one Java method:

| C function | Java method | Inputs and result |
| --- | --- | --- |
| `rm_fortranio_parse_real_free` | `parseRealFree(String)` | Reads a real in list-directed form (`1.5D-3`, `1.5+3`, `inf`). Returns `double`. |
| `rm_fortranio_parse_real_free_f32` | `parseRealFreeF32(String)` | The same, rounded once to `float`. |
| `rm_fortranio_parse_real_field` | `parseRealField(text, w, d, scale, Blanks)` | Reads an `Fw.d` field of width `w`. No point means the last `d` digits are the fraction. `scale` is the `P` factor. Returns `double`. |
| `rm_fortranio_parse_real_field_f32` | `parseRealFieldF32(text, w, d, scale, Blanks)` | The same, returns `float`. |
| `rm_fortranio_parse_int_field` | `parseIntField(text, w, Blanks)` | Reads an `Iw` field. Returns `long`. |
| `rm_fortranio_parse_radix_field` | `parseRadixField(text, w, radix, Blanks)` | Reads a `Bw`, `Ow` or `Zw` field (`radix` 2, 8 or 16). Returns an unsigned 64-bit number in a `long`. |
| `rm_fortranio_parse_logical_field` | `parseLogicalField(text, w)` | Reads an `Lw` field. Returns `boolean`. |
| `rm_fortranio_digits_fixed` | `digitsFixed(x, d)` | Exact digits of `x` with `d` places after the point, ties to even. Returns `String`. |
| `rm_fortranio_digits_exp` | `digitsExp(x, n)` | `n` significant digits of `x` and the decimal exponent. Returns a `DigitsExp` record. |
| `rm_fortranio_expand_tabs` | `expandTabs(text)` | Replaces tabs by blanks to the next multiple of 8 columns. |
| `rm_fortranio_trim` | `trim(text)` | Removes the blanks at the end, as Fortran `TRIM`. |
| `rm_fortranio_format_parse` | `Format.parse(text)` | Parses a `FORMAT` such as `(I5,F8.3)`. Close it when done. |
| `rm_fortranio_format_free` | `Format.close()` | Frees the parsed `FORMAT`. |
| `rm_fortranio_format_read` | `Format.read(records, Value...)` | Reads values from records joined by newlines. Returns `Value[]`. |
| `rm_fortranio_format_write` | `Format.write(Value...)` | Writes values. Returns the records, each ended by a newline. |
| `rm_fortranio_list_read` | `listRead(text, decimalComma, Value...)` | Reads list-directed text. Returns a `ListResult` with the values and a flag for each value left unset by a null item. |
| `rm_fortranio_list_write` | `listWrite(lineLength, Value...)` | Writes list-directed text as gfortran does. Returns `String`. |
| `rm_fortranio_records_new` | `new RecordReader(data, marker, Endian)` | Opens a reader on the bytes of an unformatted file. `marker` is 4 or 8. |
| `rm_fortranio_records_free` | `RecordReader.close()` | Frees the reader. |
| `rm_fortranio_records_next` | `RecordReader.next()` | Returns the next record as `byte[]`, or `null` at the end. |
| `rm_fortranio_writer_new` | `new RecordWriter(marker, Endian)` | Opens a writer. |
| `rm_fortranio_writer_free` | `RecordWriter.close()` | Frees the writer. |
| `rm_fortranio_writer_write` | `RecordWriter.write(byte[])` | Appends one record. |
| `rm_fortranio_writer_bytes` | `RecordWriter.bytes()` | Returns the bytes written so far. |
| `rm_fortranio_compare_text` | `compareText(a, b, CompareOptions)` | Compares two texts by their numbers. Pass `null` for exact numbers. Returns a `CompareReport` record (`equal`, `text`). |
| `rm_fortranio_compare_arrays` | `compareArrays(double[], double[], long[] shape, options)` | Compares two column-major arrays. Returns a `CompareReport`. |
| `rm_fortranio_compare_arrays_f32` | `compareArrays(float[], float[], long[] shape, options)` | The same for `float`. |
| `rm_fortranio_replay_report` | `replayReport(byte[] cases, absTol, relTol)` | Replays recorded calls against their own recorded outputs. Returns a `CompareReport`. |

`CompareOptions` holds `absTol`, `relTol`, `printedDigits`, `nanEqual` and `exactBlanks`; `CompareOptions.tolerance(abs, rel)`
makes options with only the two tolerances. `Fortranio.readUnformatted(Path, marker, Endian)` reads all the records of a file.

No function of the C library is left out. The C library has no callback, so no function takes a functional interface.
The `NAMELIST` groups, the capture writers and the fixed-column splitter of the Rust library are not in the C library,
so they are not in this package.

## Release notes

0.1.0: first version. All functions of the C library have a Java method. The tests replay the gfortran fixtures of the
library bit for bit and run the library from 4 threads.

More: <https://github.com/ricemath/ricemath-fortranio/tree/main/java>

---
Part of ricemath-fortranio. Licence: MIT OR Apache-2.0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
