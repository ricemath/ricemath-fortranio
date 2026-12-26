# ricemath-fortranio plan

## Purpose
A person who ports a Fortran program, or who reads its files, needs four things: numbers and records in the same text form, the same binary files, a comparison that knows numbers, and recorded calls of the old routine as tests. Parts of this exist under permissive licences (fortranformat and f90nml for Python, fortformat and namelist for Rust, the SciPy reader for simple unformatted files). Not found under a permissive licence: gfortran subrecords in a stand-alone library, a number-aware compare tool, a capture and replay tool, a DATCOM output reader. Demand is not measured.

## Scope of 0.1
| Module | Content | Reference |
|---|---|---|
| `number` | read and write numbers as Fortran text: D and missing exponent letter, BN and BZ, scale factor, ties to even | gfortran output; exact decimal arithmetic |
| `format` | parse FORMAT; write and read records: I B O Z F E D EN ES G G0 L A X T TL TR / : S SP SS kP DC DP, rounding modes, groups, use again | gfortran, at least 3000 lines |
| `list` | list-directed read and write, `fixed_columns` | gfortran |
| `namelist` | parse, typed get, subscripts, components, write, check against a schema, DATCOM dialect | gfortran |
| `unformatted` | sequential records (4 or 8 byte markers, both byte orders, subrecords), direct, stream, detection of the layout, record decode | files written by gfortran, also with -fmax-subrecord-length=16 |
| `compare` + command `fortranio-compare` | numbers in text with absolute, relative and printed-digit tolerance; rules for lines and columns; arrays; largest difference and its place | hand-made pairs |
| `capture` + `fortran-capture/` | file format `rmcase 1`, Fortran module for recording, replay with a report | an example routine compiled with gfortran |
| `datcom` (feature, later in 0.1) | deck write and check, output tables | the 11 samples of AFFDL-TR-79-3032 |

Out of scope: a Fortran compiler or translator, carriage control for printers beyond column 1, EX output, UTF-8 encoding of files, NetCDF and HDF5, VAX and IBM number formats (a later option for old tapes), any calculation of DATCOM.

## Form
- Rust 2024, `no_std` with `alloc`; feature `std` for files; feature `datcom`. No dependency (no `libm` need). No `unsafe` outside capi/. Reading functions never panic; errors have a position.
- Main names: `parse_real_free`, `parse_real_field`, `digits_fixed`, `Format::parse`, `write_formatted`, `read_formatted`, `read_list`, `write_list`, `Namelist::{parse, get_*, write, check}`, `Records`, `RecordWriter`, `detect_layout`, `DirectFile`, `RecordReader`, `compare_text`, `compare_arrays`, `replay`, `DatcomDeck`, `DatcomOutput`.

## Test method
1. A Fortran program of ours in tests/oracle/ is compiled by gfortran; source, output and compiler version are committed; the gate compiles it again and compares.
2. Both directions: gfortran reads what the crate writes.
3. Round trips, and a small random test for each reader.
4. gfortran is the reference for text form. Other compilers print list-directed output in another way; the pages say so.
Seen with gfortran 15.2: ties to even (0.25 with F4.1 is 0.2), `-2.2500-101`, `-0.00`, `.500` for F0.3, `***` for -0.5 with F3.2, four blanks after the F form of G, namelist output with `3*1`, record markers -16 16 4 -4 with subrecords.

## Tasks

| Task | Work |
|---|---|
| `FORTRANIO-NUMBERS-AND-FORMAT-PARSER-RS` | numbers in Fortran text, and the parser for FORMAT (Rust) — done |
| `FORTRANIO-FORMATTED-WRITE-RS` | write a record with a FORMAT, as gfortran does (Rust) — done |
| `FORTRANIO-FORMATTED-READ-AND-LIST-DIRECTED-RS` | read a record with a FORMAT, and list-directed read and write (Rust) — done |
| `FORTRANIO-NAMELIST-READ-AND-WRITE-RS` | read and write NAMELIST groups (Rust) — done |
| `FORTRANIO-UNFORMATTED-FILES-RS` | read and write unformatted sequential, direct and stream files (Rust) — done |
| `FORTRANIO-NUMBER-AWARE-COMPARE-RS` | compare two outputs by their numbers, with tolerances (library and command line) — done |
| `FORTRANIO-CAPTURE-AND-REPLAY-RS` | record the inputs and outputs of an old routine and replay them on the new one — done (C header `rm_capture.h` not written; see docs/expansion/capture.md) |
| `FORTRANIO-DATCOM-INPUT-AND-OUTPUT-RS` | write and check DATCOM input, and read the DATCOM output tables (Rust) — done (see docs/expansion/datcom.md for what is left) |
| `FORTRANIO-ADA-PORT-TESTS-AND-PAGE-1` | Ada port in `ada/`: numbers, FORMAT parse and write, replay program, gate step (part 1 of 3; reading with a FORMAT and complex values follow) |
| `FORTRANIO-ADA-PORT-TESTS-AND-PAGE-3` | Ada port part 3: coverage test of public functions and fixtures (`ada/tests/src/coverage_and_readme.adb`), README example check in the gate, user page `ada/README.md` |
| `FORTRANIO-ADA-PORT-TESTS-AND-PAGE-2-2` | Ada port part 2b: unformatted records, replay of `unfmt_*.out`; compare is not yet ported |

| `FORTRANIO-GO-PORT-TESTS-AND-PAGE-3` | Go port in `go/`: gate steps (`tools/gate_go.sh`), lint config `go/.golangci.yml` and the user page `go/README.md` |

After these: the C library, the Excel add-in (`excel-xll/`), the npm package and the Python package, then the other languages, each in its own folder of
this repository, the user pages and the release files.

Perl (`perl/`): the package `Math-RiceMath-FortranIo` over the C library — done. The gate runs `perl -c`, perlcritic with `perl/.perlcriticrc`, `podchecker` and `prove`; it stops when FFI::Platypus is missing.
