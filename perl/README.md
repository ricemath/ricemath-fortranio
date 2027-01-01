# Math::RiceMath::FortranIo

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

Read and write numbers and records as a Fortran program does, from Perl.
The code is the Rust library `ricemath-fortranio`, called through its C library with FFI::Platypus.

## What it does

- Reads a number from Fortran text: `1.5D3`, `1.5+3`, `inf`, and fixed fields with blanks, scale factor and `BN`/`BZ`.
- Gives the digits of a number, rounded as gfortran rounds (ties go to the even digit).
- Reads and writes records with a FORMAT such as `(I5,F8.3,A)`, and in list-directed form.
- Reads and writes the records of unformatted sequential files (4 or 8 byte markers, both byte orders).
- Compares two texts or two arrays by their numbers, with a tolerance.
- Replays recorded calls of an old routine against their recorded results.

## Install

You need Perl 5.20 or newer, the module FFI::Platypus, and the shared C library `ricemath_fortranio_capi`
(`libricemath_fortranio_capi.so` on Linux).

```sh
cpanm Math::RiceMath::FortranIo
```

To install from a source folder instead: `cpanm --installdeps .`, then `perl Makefile.PL && make && make test && make install`.

### Get the C library

The Perl package does not contain the C library. Get it in one of these ways:

- Download the C archive of your platform from the release page of
  [ricemath-fortranio](https://github.com/ricemath/ricemath-fortranio/releases) and unpack it.
- Or build it from the source: `cargo build --release -p ricemath-fortranio-capi`. The file is in `target/release/`.
- Or install the module `Alien::RiceMath`, when it is available for your system.

The module looks for the library in this order:

1. The environment variable `RICEMATH_FORTRANIO_LIB`: the full path of the library file.
2. The module `Alien::RiceMath`, when it is installed (it is not required).
3. The library folders of the system, through FFI::CheckLib.
4. The `target/release` and `target/debug` folders of the repository.

The file is `libricemath_fortranio_capi.so` on Linux, `libricemath_fortranio_capi.dylib` on macOS and
`ricemath_fortranio_capi.dll` on Windows. When the module finds nothing, it dies with one error that says what to
install and which variable to set.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::FortranIo qw(parse_real_free digits_fixed compare_text);

print parse_real_free('1.5D3'), "\n";
print digits_fixed( 0.125, 2 ), "\n";

my $format = Math::RiceMath::FortranIo::Format->parse('(I5,F8.3,A)');
my ($record) = $format->write( [ [ i4 => 42 ], [ r8 => 3.14159 ], [ a => 'pi' ] ] );
print "$record\n";

my ( $equal, $report ) = compare_text( "1.0\n", "1.0000001\n", { rel_tol => 1e-3 } );
print $equal ? "equal\n" : "different\n";

eval { parse_real_free('abc') };
if ( ref $@ ) {
    print join( ' ', $@->kind, $@->name, $@->position ), "\n";
}
```

Output:

```text
1500
0.12
   42   3.142pi
equal
invalid-input text 0
```

## Errors

A function that gets input that the library rejects dies with an object of the class
`Math::RiceMath::FortranIo::Error`. It has these methods:

- `kind`: `invalid-input`, `length`, `overflow`, `null-pointer` or `internal`.
- `name`: the name of the argument, for example `text`, `w`, `values`.
- `reason`: a sentence.
- `position`: the byte offset in the input text (0 when there is no place).

Print the object to get one line: `invalid-input: argument 'text': unknown word, expected inf, infinity or nan`.
Use `eval { ... }` and look at `$@`.

## Values

Text is Perl text. The library gets it as UTF-8. Records of a file are byte strings.
A value for a FORMAT or a list is `[ type, value ]`. Types: `i4`, `i8` (integers), `r4`, `r8` (reals),
`c4`, `c8` (complex, value `[ re, im ]`), `l` (logical), `a` (text).
To read, give a list of types; a text has its width: `a10`.
Fields have a width `w` in characters. Numbers have no physical unit: the library does not measure anything.

## Functions

Import the functions you need, or all of them with `:all`.

| Function | Inputs | Result |
|---|---|---|
| `parse_real_free` | text | real number (double) |
| `parse_real_free_f32` | text | real number rounded to single |
| `parse_real_field` | text, w, d, scale (0), blanks (`'null'` or `'zero'`) | real number (double) |
| `parse_real_field_f32` | same | real number rounded to single |
| `parse_int_field` | text, w, blanks | 64-bit integer |
| `parse_radix_field` | text, w, radix (2, 8 or 16), blanks | unsigned 64-bit integer |
| `parse_logical_field` | text, w | 1 or 0 |
| `digits_fixed` | x, d (places after the point) | text of the exact digits |
| `digits_exp` | x, n (significant digits) | digits as text, decimal exponent |
| `expand_tabs` | text | text with tabs changed to blanks (stops every 8 columns) |
| `trim` | text | text without the blanks at its end |
| `list_read` | text, types, `decimal_comma => 1` (optional) | array reference of values, array reference of 1/0 (value left unset) |
| `list_write` | values, line length (80) | text; each record ends with a newline |
| `compare_text` | a, b, options | 1 or 0 for equal, report text |
| `compare_arrays` | a, b (array references of numbers), shape, options | 1 or 0 for equal, report text |
| `compare_arrays_f32` | same, as single numbers | 1 or 0 for equal, report text |
| `replay_report` | bytes of a case file, abs_tol, rel_tol | 1 or 0 for equal, report text |
| `Format->DESTROY` | called automatically when the object is destroyed | releases the C FORMAT handle |
| `Format->parse` | text of the FORMAT | a Format object |
| `Format->read` | records (text with newlines), types | list of values |
| `Format->write` | values | list of records |
| `Records->DESTROY` | called automatically when the object is destroyed | releases the C reader handle |
| `Records->new` | bytes, `marker => 4 or 8`, `endian => 'little' or 'big'` | a reader object |
| `Records->next` | none | the next record as bytes, or `undef` at the end |
| `Writer->DESTROY` | called automatically when the object is destroyed | releases the C writer handle |
| `Writer->new` | `marker`, `endian` | a writer object |
| `Writer->write` | bytes of one record | the writer |
| `Writer->bytes` | none | the bytes written so far |

The options of a comparison are `abs_tol`, `rel_tol` (the largest allowed difference), `printed_digits`,
`nan_equal` and `exact_blanks`. Without options the numbers must be equal. The shape of an array is the list of its
sizes, column-major. The functions `fixed_columns`, `detect_layout`, `parse_layout`, `DirectFile` and the
capture writers of the Rust library are not in the C library yet, so they are not in this package.

## Release notes

v0.1.0: first version. All functions of the C library have a Perl function. The tests replay the gfortran fixtures of
the library and check each result bit for bit.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
