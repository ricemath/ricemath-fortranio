# ricemath-fortranio

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

Read and write the files of Fortran programs from another language: numbers in Fortran form, records with a FORMAT,
NAMELIST groups and unformatted binary files. Compare two outputs by their numbers, and replay recorded calls of an old
routine on the new one.

## Install

```text
cargo add ricemath-fortranio
```

This installs version 0.1.0 from crates.io. The other languages are listed at the top of this page; each page says how to install the package for that language.

The crate has no dependency and works without `std`. Its default `alloc` feature enables the public APIs and
requires an allocator. Use `default-features = false` to build without allocation; the public APIs are then unavailable.
Add the feature `std` to read and write files. Both `std` and `datcom` enable `alloc`.

### Install for each language

After the release of 0.1.0, install the package of your language like this. Each language page has the details and an example.

| Language | Install | Page |
| --- | --- | --- |
| Rust | `cargo add ricemath-fortranio` | this page |
| Python | `pip install pyrmathfortranio` | [python/README.md](python/README.md) |
| JavaScript and TypeScript | `npm install @ricemath/fortranio` | [wasm/js/README.md](wasm/js/README.md) |
| Excel add-in | `npm install @ricemath/fortranio-excel` | [excel/README.md](excel/README.md) |
| C | download the archive for your system from the release page, and read the C page | [docs/c-api.md](docs/c-api.md) |
| Go | `go get ricemath.com/fortranio` | [go/README.md](go/README.md) |

The other languages (R, Perl, Java, Ada, Fortran, COBOL, MATLAB and Octave, C#, Excel XLL, Kotlin, PHP, Swift, Visual Basic) are not in a package registry in version 0.1.0. Their pages say how to use them from the downloaded files.

## Quick start

```rust
use ricemath_fortranio::number::parse_real_free;

fn main() {
    let x = parse_real_free("1.5-3").unwrap();
    println!("{x}");
}
```

Output:

```text
0.0015
```

The function reads the number as a Fortran program reads it. A bad number gives an error with its position.

## Functions

### Number types

Real-number functions that return numbers may have `name_f32` and `name_ratio` forms. The former takes `f32` and rounds once; the latter takes integers and exact ratios. Text results such as `digits_fixed` and `digits_exp` have no numeric forms. This library does not measure numbers, so it has no `name_u` forms. An integer that `f64` cannot hold is an error. The list of forms is in `docs/number-forms.tsv`.

For example, `number::parse_real_free("1.5")` returns `Ok(1.5)`; `number::parse_real_free_f32("0.1")` returns `Ok(0.1f32)`; `ExactNumber::to_f64(7_u32)` returns `Some(7.0)`; and `ExactNumber::to_f64((1_i64, 3_i64))` returns the nearest `f64` to one third. A ratio result is exact for a function whose list gives an exact formula.

[Task guides](docs/guide/index.md) show how to read numbers, use a FORMAT, and read NAMELIST settings. [Numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md) says why no call takes a `std_dev`.

[docs/pages/functions.md](docs/pages/functions.md) lists each function with its limits and errors. The other pages in `docs/pages/` show worked examples.

To replace an old Fortran routine one step at a time, read [docs/replace-old-fortran.md](docs/replace-old-fortran.md).

The [bibliography](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/bibliography/README.md) names the source of each function.

Licensed under MIT OR Apache-2.0, at your option; see LICENSE-MIT and LICENSE-APACHE.
Copyright (c) 2026 Kevin J. Rice.

## C

A C interface is in `capi/`. Build it with `cargo build --release -p ricemath-fortranio-capi`, include `capi/include/ricemath_fortranio.h` and link `libricemath_fortranio_capi.a`. See `docs/c-api.md` for each function and a complete example.

## MATLAB and Octave

A MATLAB and Octave package is in `matlab/`. See `matlab/README.md` for how to install it, one complete example, and each function.

## Excel

An Excel add-in (XLL, 64-bit Windows) is in `excel-xll/`. Its page `excel-xll/README.md` has the install steps, an example and each function.

## Go

A Go package (`ricemath.com/fortranio`, standard library only) is in `go/`. See `go/README.md` for each function and an example.

## npm

An npm package for web pages and Node (`@ricemath/fortranio`, WebAssembly) is in `wasm/`. Build it with `cargo build --release -p ricemath-fortranio-wasm --target wasm32-unknown-unknown`, copy the `.wasm` file to `wasm/js/fortranio.wasm`, and see `wasm/js/README.md` for each function and an example.
Excel custom functions (Office.js, namespace `RICEMATH.FORTRANIO`) are in `excel/`; see `excel/README.md` for each function and an example.

## Python

A Python package (`pyrmathfortranio`, Python 3.10+, no runtime dependencies) is in `python/`. It calls the C shared library (`libricemath_fortranio_capi`) through `ctypes`, adds `read_unformatted` (with gfortran subrecords, 8-byte markers, layout detection, and optional NumPy arrays), `Namelist`, `compare_files`, and `python -m pyrmathfortranio compare`. See `python/README.md` for installation, examples, and the full API.

A Perl package (`Math::RiceMath::FortranIo`, FFI::Platypus over the C library) is in `perl/`. Build the C library as above, set `RICEMATH_FORTRANIO_LIB` to the path of the shared library, and see `perl/README.md` for each function and an example.

A Java package (`com.ricemath.fortranio`, Java 22 or later, Foreign Function and Memory API, no other package) is in `java/`. Build the C library as above, set the system property `ricemath.fortranio.lib` or `RICEMATH_FORTRANIO_LIB` to the path of the shared library, and see `java/README.md` for each function and an example.

An Ada package (`ricemath_fortranio`, Ada 2022, native Ada, no C code) is in `ada/`. See `ada/README.md` for each function and an example.
A Fortran package (fpm, `iso_c_binding`) is in `fortran/`. It binds compare and replay of the C library and includes the capture module `rm_capture`. See `fortran/README.md`.

## Release notes

- 0.1.0: first release, not yet published. It reads and writes Fortran numbers, FORMAT text, list-directed text, NAMELIST groups and unformatted files, compares two outputs by their numbers, and replays recorded calls. The C interface and the ports for Go, Python, JavaScript, R, Perl, Java, Ada, Fortran, COBOL, MATLAB and Octave, C# and Excel are in this repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
