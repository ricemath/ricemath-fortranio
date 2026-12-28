# Fortranio for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

Read and write numbers and records as a Fortran program does, from PHP. The package `ricemath/fortranio`
(namespace `RiceMath\FortranIo`) reads numbers in Fortran form (`1.5D-3`, `1.5+3`, fixed-width fields), reads and writes
records with a `FORMAT`, reads and writes list-directed text, reads and writes unformatted sequential files, and
compares texts and arrays by their numbers. The code is the Rust library `ricemath-fortranio`, called through its C
library with the FFI extension of PHP. The package has no other dependency.

## Install

You need PHP 8.2 or later with the extension `ffi`, Rust with `cargo`, and Composer (optional).

1. Copy the folder `php/` of this repository to your project, for example to `libs/fortranio/php`.
2. Build the C library: `cargo build --release -p ricemath-fortranio-capi`. The file is
   `target/release/libricemath_fortranio_capi.so` (Linux), `libricemath_fortranio_capi.dylib` (macOS) or
   `ricemath_fortranio_capi.dll` (Windows).
3. Tell Composer about the folder with a path repository in the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "libs/fortranio/php"}],
    "require": {"ricemath/fortranio": "*@dev"}
}
```

4. Run `composer update`, then `require 'vendor/autoload.php';` in your code.

The library is found in this order:

1. the file named by the environment variable `RICEMATH_FORTRANIO_LIB`;
2. the folder `php/lib/` of the package (copy the library file there);
3. the system search of the operating system.

When none works, the exception names each place that was tried.

### FFI and a web server

The package calls `FFI::cdef`. The default setting `ffi.enable=preload` allows this only in the command line. For a web
server set `ffi.enable=1` in `php.ini`, and do this only for code that you trust. With `opcache.preload` you can load
the class files of the package at server start, but `ffi.enable` must still be `1`, because the package declares the C
functions when it loads the library. A command line program needs `php -d ffi.enable=1 script.php`.

## Example

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\FortranIo\Format;
use RiceMath\FortranIo\Fortranio;
use RiceMath\FortranIo\FortranIoException;
use RiceMath\FortranIo\Value;

echo Fortranio::parseRealFree('1.5D-3'), "\n";
$format = Format::parse('(I5,F8.3)');
echo $format->write([Value::int4(42), Value::real8(3.14159)]);
$format->close();
try {
    Fortranio::parseRealFree('abc');
} catch (FortranIoException $e) {
    echo $e->kind->name, ' ', $e->arg, ' ', $e->position, "\n";
}
```

Output:

```text
0.0015
   42   3.142
InvalidInput text 0
```

## Errors

When the library rejects an input, it throws a `FortranIoException`. The program goes on. The exception has:

- `kind`: an `ErrorKind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer`, `Internal`, or `Library` when the C
  library cannot be loaded or a handle is closed;
- `arg`: the name of the argument at fault, for example `text`;
- `position`: the byte offset in the input, 0 when it does not apply;
- `reason`: a short explanation.

A status code of the C library is never given back as a number. The package gives no PHP warning or notice.

## Results with a standard deviation

This library reads and writes numbers. It measures nothing, so no function gives a result with a standard deviation or
a note about one. Each result is the exact number that the text states, rounded once to the type of the result.

## Handles and memory

A `Format`, a `RecordReader` and a `RecordWriter` hold a C object. Call `close()` when you are done; the destructor
does it too. A call on a closed object throws an exception of kind `Library`. Each call allocates its buffers and frees
them when it returns.

## Functions

All static methods are in the class `Fortranio`; the other methods are in the class of their name. A value is a
`Value`; make one with `Value::int4`, `int8`, `real4`, `real8`, `complex4`, `complex8`, `logical` or `text`. To read,
give placeholders made with `Value::expect(Kind::Real8)` or `Value::expectText($width)`. No function has a physical
unit: values are numbers, bytes and text, and a width is in characters. The package has no call for a whole column
(no `bulk` or `batch` call): the C library has none. Each C function has one PHP method:

| C function | PHP method | Inputs and result |
| --- | --- | --- |
| `rm_fortranio_parse_real_free` | `Fortranio::parseRealFree(string $text): float` | `$text`: a number as text (`1.5D-3`, `1.5+3`, `inf`). Result: `float` (a PHP `float`, 64 bits). |
| `rm_fortranio_parse_real_free_f32` | `Fortranio::parseRealFreeF32(string $text): float` | Same input. The result is rounded once to a 32-bit value; the PHP `float` holds it exactly. |
| `rm_fortranio_parse_real_field` | `Fortranio::parseRealField(string $text, int $w, int $d, int $scale = 0, Blanks $blanks = Blanks::Null): float` | Reads an `Fw.d` field. `$w`: width in characters. `$d`: digits of the fraction when the text has no point. `$scale`: the `P` factor. Result: `float`. |
| `rm_fortranio_parse_real_field_f32` | `Fortranio::parseRealFieldF32(...)` | Same inputs. Result rounded once to a 32-bit value. |
| `rm_fortranio_parse_int_field` | `Fortranio::parseIntField(string $text, int $w, Blanks $blanks = Blanks::Null): int` | Reads an `Iw` field. Result: `int` (64 bits). |
| `rm_fortranio_parse_radix_field` | `Fortranio::parseRadixField(string $text, int $w, int $radix, Blanks $blanks = Blanks::Null): int` | Reads a `Bw`, `Ow` or `Zw` field (`$radix` is 2, 8 or 16). The 64 bits are in a signed PHP `int`. |
| `rm_fortranio_parse_logical_field` | `Fortranio::parseLogicalField(string $text, int $w): bool` | Reads an `Lw` field. Result: `bool`. |
| `rm_fortranio_digits_fixed` | `Fortranio::digitsFixed(float $x, int $d): string` | Exact digits of `$x` with `$d` places after the point; ties go to even. Result: text. |
| `rm_fortranio_digits_exp` | `Fortranio::digitsExp(float $x, int $n): DigitsExp` | `$n` significant digits of `$x`. Result: `digits` (text) and `exponent` (decimal power of ten). |
| `rm_fortranio_expand_tabs` | `Fortranio::expandTabs(string $text): string` | Replaces tabs by blanks to the next multiple of 8 columns. |
| `rm_fortranio_trim` | `Fortranio::trim(string $text): string` | Removes the blanks at the end, as Fortran `TRIM` does. |
| `rm_fortranio_format_parse` | `Format::parse(string $text): Format` | Parses a `FORMAT` such as `(I5,F8.3)`. |
| `rm_fortranio_format_free` | `Format::close(): void` | Frees the parsed `FORMAT`. The destructor does it too. |
| `rm_fortranio_format_read` | `Format->read(string $records, array $start): array` | Reads values from records joined by newlines. `$start`: one `Value` placeholder for each value. Result: list of `Value`. |
| `rm_fortranio_format_write` | `Format->write(array $values): string` | Writes values. Result: the records, each ended by a newline. |
| `rm_fortranio_list_read` | `Fortranio::listRead(string $text, bool $decimalComma, array $start): ListResult` | Reads list-directed text. Result: `values` and `defaulted` (one `bool` for each value that a null item left unset). |
| `rm_fortranio_list_write` | `Fortranio::listWrite(array $values, int $lineLength = 0): string` | Writes list-directed text as gfortran does. `$lineLength` 0 takes the default. |
| `rm_fortranio_records_new` | `new RecordReader(string $data, int $marker, Endian $endian)` | Opens a reader on the bytes of an unformatted file. `$marker`: 4 or 8 bytes. |
| `rm_fortranio_records_free` | `RecordReader->close(): void` | Frees the reader. |
| `rm_fortranio_records_next` | `RecordReader->next(): ?string` | Result: the next record as bytes, or `null` at the end. |
| `rm_fortranio_writer_new` | `new RecordWriter(int $marker, Endian $endian)` | Opens a writer. |
| `rm_fortranio_writer_free` | `RecordWriter->close(): void` | Frees the writer. |
| `rm_fortranio_writer_write` | `RecordWriter->write(string $record): void` | Appends one record (bytes). |
| `rm_fortranio_writer_bytes` | `RecordWriter->bytes(): string` | Result: the bytes written so far. |
| `rm_fortranio_compare_text` | `Fortranio::compareText(string $a, string $b, ?CompareOptions $options = null): CompareReport` | Compares two texts by their numbers. `null` means exact numbers. Result: `equal` and `text`. |
| `rm_fortranio_compare_arrays` | `Fortranio::compareArrays(array $a, array $b, array $shape, ?CompareOptions $options = null): CompareReport` | Compares two column-major arrays of 64-bit numbers. `$shape`: the size of each dimension. |
| `rm_fortranio_compare_arrays_f32` | `Fortranio::compareArraysF32(...)` | The same for 32-bit numbers. |
| `rm_fortranio_replay_report` | `Fortranio::replayReport(string $cases, float $absTol, float $relTol): CompareReport` | Replays recorded calls against their own recorded outputs. Tolerances: absolute and relative. |

`CompareOptions` holds `absTol`, `relTol`, `printedDigits`, `nanEqual` and `exactBlanks`;
`CompareOptions::tolerance($abs, $rel)` makes options with only the two tolerances.
`Fortranio::readUnformatted($path, $marker, $endian)` reads all the records of a file.

No function of the C library is left out. The `NAMELIST` groups, the capture writers and the fixed-column splitter of
the Rust library are not in the C library, so they are not in this package.

## Release notes

0.1.0: first version. All functions of the C library have a PHP method. The tests replay the gfortran fixtures of the
library bit for bit.

More: <https://github.com/ricemath/ricemath-fortranio/tree/main/php>

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
