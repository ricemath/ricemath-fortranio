# C interface

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

The crate `ricemath-fortranio-capi` (folder `capi/`) exports the library to C. The header is
`capi/include/ricemath_fortranio.h`; `tools/gen_capi.py` writes it from the exports, and the gate fails when the
committed header differs.

## Build and link

```sh
cargo build --release -p ricemath-fortranio-capi
cc -std=c99 -Icapi/include example.c target/release/libricemath_fortranio_capi.a -lpthread -ldl -lm -o example
```

The crate builds a static library (`libricemath_fortranio_capi.a`), a shared library and a Rust library. Use the shared
library with `-Ltarget/release -lricemath_fortranio_capi`.

## Conventions

- Each export is `rm_fortranio_<name>`. Each returns an `int32_t` status. The last argument of each function (except
  the `*_free` functions) is an optional `rm_fortranio_detail *`; pass `NULL` to ignore it.
- Status: `RM_FORTRANIO_OK` (0), `RM_FORTRANIO_INVALID_INPUT` (1, Rust rejected the input),
  `RM_FORTRANIO_LENGTH` (2, a length is wrong or a buffer is too small), `RM_FORTRANIO_OVERFLOW` (3, a value does not
  fit), `RM_FORTRANIO_NULL_POINTER` (4), `RM_FORTRANIO_INTERNAL` (5, a panic was caught).
- The detail struct holds the kind, the byte position, the name of the argument and the reason (zero ended).
- On an error the output arguments keep their values. Two things are written on an error: the detail, and `*needed`
  when a buffer is too small.
- Text is a pointer and a length in bytes (UTF-8, no zero byte needed). A null pointer with length 0 is empty text.
  Text output goes to a caller buffer `out` of `cap` bytes; the text is zero ended; `*needed` receives the size
  with the zero byte. If `cap < *needed` the status is `RM_FORTRANIO_LENGTH`. Call with `cap = 0` to get the size.
  Bytes of unformatted records have no zero byte.
- Rust `usize` is `size_t`, `i64` is `int64_t`, `u64` is `uint64_t`, `i32` is `int32_t`, `f32` is `float`.
  The Rust crate has no 128-bit integer in its interface, so none is in the C header.
- There is no thread-local state; calls may run on many threads. Handles are not shared between threads without a lock.
- A panic never crosses the boundary. Functions may allocate inside (the Rust crate builds strings); the caller
  never frees memory except handles.
- Mixed values go through `rm_fortranio_value`: `kind` (`RM_FORTRANIO_KIND_INT4`, `INT8`, `REAL4`, `REAL8`,
  `COMPLEX4`, `COMPLEX8`, `LOGICAL`, `TEXT`), `i` (integers and logical), `re` and `im` (reals and complex),
  `text` and `text_len`. For a read the kind and the text width are inputs; the caller owns the text buffer.
- Namelist and the DATCOM module do not exist in the Rust crate yet, so they have no export.
  The functions that the Rust crate has and this interface does not export are listed, with reasons, in
  `capi/tests/coverage.rs`.

## Functions

| Function | Inputs | Result |
| --- | --- | --- |
| `parse_real_free`, `parse_real_free_f32` | text | `double` or `float` |
| `parse_real_field`, `parse_real_field_f32` | text, field width `w`, digits `d`, scale factor, blanks (0 null, else zero) | `double` or `float` |
| `parse_int_field` | text, width, blanks | `int64_t` |
| `parse_radix_field` | text, width, radix 2, 8 or 16, blanks | `uint64_t` |
| `parse_logical_field` | text, width | `int32_t` 1 or 0 |
| `digits_fixed`, `digits_exp` | `double`, places or digits | digit text; `digits_exp` also the exponent |
| `expand_tabs`, `trim` | text | text |
| `format_parse` / `format_free` | FORMAT text | opaque `rm_fortranio_format *` |
| `format_read` | handle, input records (each ended by a newline), values | values set |
| `format_write` | handle, values | records, each ended by a newline |
| `list_read` | text, `decimal_comma`, values, optional `defaulted` flags | values set |
| `list_write` | values, line length (0 for the default) | records, each ended by a newline |
| `records_new` / `records_next` / `records_free` | bytes, marker size 4 or 8, endian 0 little or 1 big | one record per call; `has_record` is 0 at the end |
| `writer_new` / `writer_write` / `writer_bytes` / `writer_free` | marker, endian, record bytes | the file bytes |
| `compare_text`, `compare_arrays`, `compare_arrays_f32` | texts or arrays with a shape, options (or `NULL` for exact) | report text, `equal` |
| `replay_report` | bytes of a recorded case file, tolerances | report text, `equal` |

`replay_report` replays each recorded call against its own recorded outputs; a port written in C is not supported yet.

## Example

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_fortranio.h"

int main(void) {
    rm_fortranio_format *fmt = NULL;
    rm_fortranio_value v[2];
    char out[128];
    size_t need = 0;
    double x = 0;
    memset(v, 0, sizeof v);
    v[0].kind = RM_FORTRANIO_KIND_INT4;
    v[0].i = 42;
    v[1].kind = RM_FORTRANIO_KIND_REAL8;
    v[1].re = 3.14159;
    if (rm_fortranio_format_parse("(I6,F10.3)", 10, &fmt, NULL) != 0) return 1;
    if (rm_fortranio_format_write(fmt, v, 2, out, sizeof out, &need, NULL) != 0) return 1;
    printf("%s", out);
    rm_fortranio_format_free(fmt);
    if (rm_fortranio_parse_real_free("1.25e2", 6, &x, NULL) != 0) return 1;
    printf("%.1f\n", x);
    return 0;
}
```

Output:

```text
    42     3.142
125.0
```

## Use a prebuilt archive

The workflow builds ten archives. The normal archive of a target has no level in its name and is the recommended one.
Every other archive ends its name with `-<level>`, was built with `-C target-cpu=<level> -C target-feature=-fma` (never
`native`), and gives the same result bits as the normal one: the workflow replays the fixtures on it before it packs it.
A build machine without the level builds the archive but does not run it; the release text says so.

| Archive | Level | Use |
| --- | --- | --- |
| Linux x86-64 | baseline | normal, recommended |
| Linux aarch64 | baseline | normal, recommended |
| macOS x86-64, macOS arm64 | baseline | normal, recommended |
| Windows x86-64 | baseline | normal, recommended |
| Windows on ARM (aarch64) | baseline | normal, recommended |
| Linux x86-64 `-x86-64-v3` | v3 (AVX2) | processors from about 2015 on |
| Linux x86-64 `-x86-64-v4` | v4 (AVX-512) | processors with AVX-512 |
| Windows x86-64 `-x86-64-v3` | v3 (AVX2) | processors from about 2015 on |
| Windows x86-64 `-x86-64-v4` | v4 (AVX-512) | processors with AVX-512 |

To see the level of a processor on Linux, run `python3 tools/cpu_level.py x86-64-v3` (or `x86-64-v4`); exit status 0
means the processor can run that level. Or look for `avx2` and `avx512f` in `/proc/cpuinfo`. On Windows, call
`IsProcessorFeaturePresent` with 40 (AVX2) or 41 (AVX-512F). When in doubt, take the normal archive.

A tag that starts with `v` makes the workflow `c-release.yml` build one archive for each of five targets (Linux x86-64 and
aarch64, macOS x86-64 and arm64, Windows x86-64). Each archive is named
`ricemath-fortranio-capi-<version>-<target>` (`.tar.gz`, or `.zip` for Windows). The release also holds
`SHA256SUMS.txt`.

1. Download the archive for your target and `SHA256SUMS.txt`, then check it: `sha256sum -c SHA256SUMS.txt --ignore-missing`.
2. Unpack it. The folder `include/` has `ricemath_fortranio.h`; the folder `lib/` has the static and the shared library.
3. Compile and link (Linux; add `-ldl -lpthread -lm` for the static library):

```sh
cc -std=c99 -I ricemath-fortranio-capi-0.1.0-x86_64-unknown-linux-gnu/include prog.c \
   ricemath-fortranio-capi-0.1.0-x86_64-unknown-linux-gnu/lib/libricemath_fortranio_capi.a -ldl -lpthread -lm -o prog
```

A program finds the shared library through its standard install name (`lib<name>.so` on Linux, `@rpath/lib<name>.dylib` on macOS), so it runs from any folder once the library is installed or its folder is set by an rpath. For the shared library use `-L .../lib -lricemath_fortranio_capi` and put the `lib/` folder in `LD_LIBRARY_PATH`
(`DYLD_LIBRARY_PATH` on macOS). On Windows link `ricemath_fortranio_capi.dll.lib` and keep the `.dll` next to the program.

## Release notes

- 0.1.0: first release. There is no published package yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
