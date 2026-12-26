# ricemath-fortranio

Read and write the files of Fortran programs from another language: numbers in Fortran form, records with a FORMAT,
NAMELIST groups and unformatted binary files. Compare two outputs by their numbers, and replay recorded calls of an old
routine on the new one.

## Example

```rust
use ricemath_fortranio::number::parse_real_free;

fn main() {
    let x = parse_real_free("1.5-3").unwrap();
    println!("{x}"); // 0.0015
}
```

The function reads the number as a Fortran program reads it. A bad number gives an error with its position.

## Use

The crate has no dependency and works without `std`. Add the feature `std` to read and write files. The pages in
`docs/pages/` list each function with its limits and errors, and show worked examples.

<!-- bibliography:begin -->
Sources: 98 of 106 public functions show a complete source and method; the others are listed as gaps. See [the bibliography](docs/pages/bibliography.md).
<!-- bibliography:end -->

Licensed under MIT OR Apache-2.0, at your option; see LICENSE-MIT and LICENSE-APACHE.
Copyright (c) 2026 Kevin J. Rice.

## C

A C interface is in `capi/`. Build it with `cargo build --release -p ricemath-fortranio-capi`, include `capi/include/ricemath_fortranio.h` and link `libricemath_fortranio_capi.a`. See `docs/c-api.md` for each function and a complete example.

## MATLAB and Octave

A MATLAB and Octave package is in `matlab/`. See `matlab/README.md` for how to install it, one complete example, and each function.

## Excel

An Excel add-in (XLL, 64-bit Windows) is in `excel-xll/`. Its page `excel-xll/README.md` has the install steps, an example and each function.

## Go

A Go package (`github.com/ricemath/ricemath-fortranio/go`, standard library only) is in `go/`. See `go/README.md` for each function and an example.

## npm

An npm package for web pages and Node (`@ricemath/fortranio`, WebAssembly) is in `wasm/`. Build it with `cargo build --release -p ricemath-fortranio-wasm --target wasm32-unknown-unknown`, copy the `.wasm` file to `wasm/js/fortranio.wasm`, and see `wasm/js/README.md` for each function and an example.
Excel custom functions (Office.js, namespace `RICEMATH.FORTRANIO`) are in `excel/`; see `excel/README.md` for each function and an example.

## Python

A Python package (`pyrmathfortranio`, Python 3.10+, no runtime dependencies) is in `python/`. It calls the C shared library (`libricemath_fortranio_capi`) through `ctypes`, adds `read_unformatted` (with gfortran subrecords, 8-byte markers, layout detection, and optional NumPy arrays), `Namelist`, `compare_files`, and `python -m pyrmathfortranio compare`. See `python/README.md` for installation, examples, and the full API.

A Perl package (`Math::RiceMath::FortranIo`, FFI::Platypus over the C library) is in `perl/`. Build the C library as above, set `RICEMATH_FORTRANIO_LIB` to the path of the shared library, and see `perl/README.md` for each function and an example.

A Java package (`com.ricemath.fortranio`, Java 22 or later, Foreign Function and Memory API, no other package) is in `java/`. Build the C library as above, set the system property `ricemath.fortranio.lib` or `RICEMATH_FORTRANIO_LIB` to the path of the shared library, and see `java/README.md` for each function and an example.

An Ada package (`ricemath_fortranio`, Ada 2022, native Ada, no C code) is in `ada/`. See `ada/README.md` for each function and an example.
A Fortran package (fpm, `iso_c_binding`) is in `fortran/`. It binds compare and replay of the C library and includes the capture module `rm_capture`. See `fortran/README.md`.
