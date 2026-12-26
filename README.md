# ricemath-fortranio

Read and write the files of Fortran programs from another language: numbers in Fortran form, records with a FORMAT,
NAMELIST groups and unformatted binary files. Compare two outputs by their numbers, and replay recorded calls of an old
routine on the new one.

Status: not released. The functions are being written.

<!-- bibliography:begin -->
Sources: 78 of 86 public functions show a complete source and method; the others are listed as gaps. See [the bibliography](docs/pages/bibliography.md).
<!-- bibliography:end -->

Licensed under MIT OR Apache-2.0, at your option; see LICENSE-MIT and LICENSE-APACHE.
Copyright (c) 2026 Kevin J. Rice.

## C

A C interface is in `capi/`. Build it with `cargo build --release -p ricemath-fortranio-capi`, include `capi/include/ricemath_fortranio.h` and link `libricemath_fortranio_capi.a`. See `docs/c-api.md` for each function and a complete example.

An npm package for web pages and Node (`@ricemath/fortranio`, WebAssembly) is in `wasm/`. Build it with `cargo build --release -p ricemath-fortranio-wasm --target wasm32-unknown-unknown`, copy the `.wasm` file to `wasm/js/fortranio.wasm`, and see `wasm/js/README.md` for each function and an example.
