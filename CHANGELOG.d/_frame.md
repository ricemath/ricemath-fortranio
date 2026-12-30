# Changelog

## Unreleased

<!-- parts -->
- The Python wheels workflow publishes pyrmathfortranio to PyPI from a py-v tag (trusted publishing, environment pypi); a manual run only builds and tests.
- The release page is shorter: the section about what becomes public with the repository is removed.

## 0.1.0

First release.

- The gate and the platform workflow run the tests of the crate package as a user gets it (unpacked, with no python3, node or git). Tests of the repository itself (`lint_standard`, `pages`, `user_pages`, `workflows`, `datcom`, `ada_io_modules`, `gfortran_unformatted`, `bibliography`, and `tests/oracle/`) are not in the package; they still run in `tools/gate.sh`.

- The R package links the static C library (`libricemath_fortranio_capi.a`), so it loads after the build folder is moved or deleted. The R page has one install block that works in a fresh clone, and a test runs its examples in order.
- Pages for Kotlin, PHP, Swift and Visual Basic say that the package is in preparation; the Languages line links to them, and the gate runs `kotlin/gate.sh`, `php/gate.sh`, `swift/gate.sh` and `vb/gate.sh` when they exist.
- The shared C library names itself by its file name (`libricemath_fortranio_capi.so`, or `@rpath/...dylib` on macOS), so a program linked with it starts on another machine and no longer looks for the build folder.
- `NOTICE` has a section with the licence texts of the crates that a compiled package contains (`tools/third_party_notices.py`); a gate step fails when it is old. The wheel and the npm package carry `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` equal to the root files, and the gate checks the wheel.
- Each user page has a language line, a footer and release notes; a check in the gate fails when a page lacks one. Pages for Kotlin, PHP, Swift and Visual Basic are marked as under construction.
- Lint standard v1: workspace lint tables, `tools/lint/` (Clippy settings, ruff settings, `check_lints.py`, baselines) and a gate step. Each old `allow` is now an `expect` with a reason. No result of a function changes.
- The gate builds the crate for `thumbv7em-none-eabihf` with no default features, so a use of the standard library fails it; the gate fails when that target is not installed.
- Compiled files (`r/src/wrap.o`) are no longer tracked by git; their kinds are in `.gitignore`, the R package build makes them, and the gate fails when git tracks one.
- Ada port (`ada/`): a test fails when a public function of the Rust crate has no Ada function and no reason on `ada/README.md`; the gate builds and runs the example of the page and compares its output; the user page is complete.
- The GitHub gate runs for pushes to `main`, `dev-*`, `release/**` and tags, and for pull requests, not for each task branch; runs of one ref cancel each other, except tags and release branches.

- Go port (`go/`, module `github.com/ricemath/ricemath-fortranio/go`): numbers, card images, exact digits, FORMAT and list-directed text, with a user page.
- The Go port has compare, unformatted records and capture and replay (`go/compare.go`, `go/unformatted.go`, `go/capture.go`); the coverage test no longer lists an exception for them.
- Excel add-in (`excel-xll/`): 11 worksheet functions `RM.FORTRANIO.*` for 64-bit Excel, with a user page.
- Seed: the function `trim`, the rules and the offline gate.
- Numbers in Fortran text (`number`: free and field reading, exact digits with ties to even) and the FORMAT parser (`format`), with a gfortran oracle.
- Writing records with a FORMAT (`format::write`: `write_formatted`, `write_formatted_to`), checked against 20 000 lines of gfortran output.
- Unformatted files (`unformatted`): sequential records with 4 or 8 byte markers and subrecords, layout detection, direct and stream access, record decode and encode, `parse_layout`, with a gfortran oracle.
- Reading records with a FORMAT (`format::read`), list-directed input and output (`list`: `read_list`, `write_list`, as gfortran) and card columns (`fixed_columns`), with gfortran oracles.
- Register of sources and methods (`docs/bibliography/`, `docs/methods/`, `tools/bibliography.py`): each public function shows its method and its source, or its gap.
- Number-aware compare (`compare`: `compare_text`, `compare_arrays`, rules file, text and JSON report) and the command `fortranio-compare` (cli/), with a gfortran oracle.
- Capture and replay (`capture`: case file `rmcase 1`, `CaseReader`, `replay`, `reduce`, `extract`; `fortran-capture/rm_capture.f90`; example in `examples/replay/`; page `docs/pages/port-a-routine.md`), with a gfortran oracle.
- NAMELIST groups (`namelist`: `Namelist::parse`, typed `get_*`, `get_array`, `write` in the form of gfortran and a plain form, `check` against a schema, dialect `Datcom`), with gfortran oracles.
- C interface (capi/, crate ricemath-fortranio-capi): numbers, FORMAT, list-directed, unformatted records, compare and replay report; header capi/include/ricemath_fortranio.h written by tools/gen_capi.py; see docs/c-api.md.
- MATLAB and Octave package (matlab/, namespace `ricemath.fortranio`): one function for each C function, a MEX gateway over capi/, errors with the identifier `ricemath:fortranio:<kind>`; files written by tools/gen_matlab.py; see matlab/README.md.
- Ada port (`ada/`, part 1): numbers, FORMAT parse and write, generated tables, replay program for `tests/data/`, and an Ada step in the gate.
- Ada port (`ada/`, part 2b): unformatted records (`Ricemath_Fortranio.Unformatted`: sequential, direct and stream files, layout detection, record reader and encoder, `Parse_Layout`), `Unformatted_Error_Kind` in the generated tables, and a replay of the `unfmt_*.out` fixtures.
- npm package (wasm/, `@ricemath/fortranio`): WebAssembly build without wasm-bindgen, ES module with types, number readers, digits, FORMAT read and write, errors as `FortranioError`; replayed against the gfortran fixtures under Node. Not published.
- Excel add-in (excel/): Office.js custom functions in the namespace `RICEMATH.FORTRANIO` over the wasm package; `functions.json` and `manifest.xml` are generated by `tools/gen_excel.mjs` and checked in the gate. Not published.
- Python package (python/, `pyrmathfortranio`): `ctypes` binding to `ricemath-fortranio-capi`, full coverage of Rust public functions with type hints and docstrings, `read_unformatted` (subrecords, 8-byte markers, detection, optional NumPy), `Namelist`, `compare_files`, CLI `python -m pyrmathfortranio compare`, `FortranioError`/`FortranioOverflowError`; replayed against all gfortran fixtures and tested across 4 threads. Not published.
- Perl package (perl/, `Math::RiceMath::FortranIo`): FFI::Platypus over the C library, errors as `Math::RiceMath::FortranIo::Error` objects, POD for each function, tests with Test::More that replay the gfortran fixtures bit for bit; see perl/README.md. Not published.
- COBOL binding (cobol/): copybooks for the structs, status codes and constants of the C header; `CALL` of FORMAT write and read, the unformatted record reader and the compare functions with GnuCOBOL 3; tests replay the gfortran fixtures; see cobol/README.md. Not published.
- Java package (java/, `com.ricemath.fortranio`): Foreign Function and Memory API over the C library, `FortranioException` with an `ErrorKind`, records for compare reports, tests that replay the gfortran fixtures bit for bit and run from 4 threads; see java/README.md. Not published.
- DATCOM (feature `datcom`): `DatcomDeck` (parse, write, `SAVE`, check with card numbers) and `DatcomOutput` (pages, flight conditions, tables with `Cell::{Num, Ndm, Na, Stars, Blank, Same}`, CSV and JSON), tested with the 11 samples of AFFDL-TR-79-3032.
- Fortran package (fortran/, fpm, `iso_c_binding`): `rmf_compare_text`, `rmf_compare_arrays`, `rmf_compare_arrays_f32`, `rmf_replay_report` and the module `rm_capture`; tests replay the gfortran fixtures; see fortran/README.md. Not published.
- The GitHub check runs in the shared tool image.
