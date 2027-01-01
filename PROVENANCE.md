# Provenance

No external source was read for the seed.
Before using a source, record its licence, use and citation here.
Every citation needs a source, locator and read value (`direct`, `via` or `none`).
Write `missing` for a locator that was not read.

## Sources of the task FORTRANIO-NUMBERS-AND-FORMAT-PARSER-RS

| Rule | Source | Locator | Read |
|---|---|---|---|
| Text form of numbers: D, Q and missing exponent letter, BN, BZ, scale factor, ties to even, `.` and sign-only fields, signed B/O/Z input, blank logical | output of `tests/oracle/numread.f90` compiled with gfortran 15.2 (data in tests/data/numread.out) | missing | direct (program output only; no library source) |
| Syntax of FORMAT items, optional commas, repeat counts, groups | the Fortran standard text, rule names: format specification, data edit descriptor, control edit descriptor, character string edit descriptor, `*( )` unlimited group | missing | none |
| Round to nearest, ties to even, of decimal text | IEEE 754 round-to-nearest-even; `core` string parsing of `f64`/`f32` is used for the single rounding | missing | none |

The file docs/sources/datcom/namelist.pdf is not in git. Fetch it from https://www.pdas.com/packages/datcom.zip (SHA-256 of the zip: 32c4a87fe5b1311b8136cccca33d17f692878503b1f42be116389cb3912a7042). SHA-256 of the PDF: 66a8c356eabe238d3ec8a626044df3072302b0facc037804178eb549622a9ad6. Check the file with `sha256sum` before you run tools/gen_datcom_schema.py; the checked-in src/datcom/schema.rs holds the names that it made.

## Sources of the task FORTRANIO-FORMATTED-WRITE-RS

| Rule | Source | Locator | Read |
|---|---|---|---|
| Text written by F, E, D, EN, ES, G, G0, I, B, O, Z, L, A, T, X, `/`, `:`, SP, SS, kP, DC, rounding modes, reversion | output of `tests/oracle/fmtwrite.f90` compiled with gfortran 15.2 (data in tests/data/fmtwrite.out) | missing | direct (program output only; no library source) |
| Meaning of the descriptors, scale factor, reversion rule (last group of the first level), `:` | the Fortran standard text, rule names: data edit descriptors, control edit descriptors, format reversion | missing | none |

## Sources of the unformatted files

| Rule | Source | Locator | Read |
|---|---|---|---|
| Sequential record markers, subrecords, direct and stream files, byte orders | output of `tests/oracle/unfmt.f90` compiled with gfortran 15.2 for 4 layouts (data in tests/data/unfmt_*.out); the crate output is read back by `tests/oracle/rw/unfread.f90` | missing | direct (program output only; no library source) |
| Default longest subrecord 2147483639; unit of the direct record length (bytes or words) | gfortran manual, option -fmax-subrecord-length; the standard text, rule name: RECL specifier | missing | none |

## Sources of the task FORTRANIO-FORMATTED-READ-AND-LIST-DIRECTED-RS

| Rule | Source | Locator | Read |
|---|---|---|---|
| Text written by `PRINT *`: widths, F and E choice, complex form, blanks between items | output of `tests/oracle/listout.f90` compiled with gfortran 15.2 (data in tests/data/listout.out) | missing | direct (program output only; no library source) |
| List-directed input: separators, null values, repeat counts, `/`, complex, text, decimal comma | output of `tests/oracle/listin.f90` compiled with gfortran 15.2 (data in tests/data/listin.out) | missing | direct (program output only; no library source) |
| Rules of formatted input: positions, PAD, BN, BZ, reversion, `:` | the Fortran standard text, rule names: input editing, position editing, format reversion | missing | none |
| Card columns and tab expansion | the Fortran standard text, rule name: fixed source form columns (the tab stop of 8 is a convention) | missing | none |

## Owner decision of 2026-12-25

Rows above with the Fortran standard text and `read: none` stay `none`: a paid standard is not read. A function whose only named source is a paid standard stays in docs/missing-citations.txt (`Format::parse`).

## Sources of the task FORTRANIO-NUMBER-AWARE-COMPARE-RS

| Rule | Source | Locator | Read |
|---|---|---|---|
| One value in list-directed, ES, D, E and F text, as the compare must read it | output of `tests/oracle/compare.f90` compiled with gfortran 15.2 (data in tests/data/compare.out) | missing | direct (program output only; no library source) |
| Longest common subsequence of lines | textbook dynamic programming; the code is written from the recurrence | missing | none |
| Units in the last place of a float | IEEE 754 binary formats: the bit order of positive floats is the order of their values | missing | none |
| Agreement by printed digits, rules language, repeat counts and `no value` | rules of this repository (spec/compare.md); hand-made pairs in tests/data/compare/ | missing | none |


## Sources of the task FORTRANIO-CAPTURE-AND-REPLAY-RS

| Rule | Source | Locator | Read |
|---|---|---|---|
| File form `rmcase 1`, kinds, shapes, lower bounds, the limits every n and at most m | output of `tests/oracle/capture.f90` compiled with gfortran 15.2 (data in tests/data/capture.out) | missing | direct (program output only; no library source) |
| Stream access writes the bytes of values with no record marker | output of `tests/oracle/capture.f90` compiled with gfortran 15.2 | missing | direct (program output only; no library source) |
| Rules of the Fortran 2003 module (generic interfaces, `transfer`, assumed-shape arrays, SAVE) | the Fortran standard text, rule names: generic interface, intrinsic TRANSFER, assumed-shape array | missing | none |
| Replay and reduce: comparing values and choosing calls | rules of this repository (spec/rmcase.md, docs/methods/capture.md) | missing | none |
| Groups, names with subscripts and components, values, repeat counts, null values, `get_array` order and errors | output of `tests/oracle/namelist.f90` compiled with gfortran 15.2 (data in tests/data/namelist.out) | missing | direct (program output only; no library source) |
| NAMELIST output: widths, repeat counts, quotes | output of `tests/oracle/namelist_write.f90` compiled with gfortran 15.2 (data in tests/data/namelist_write.out) | missing | direct (program output only; no library source) |
| Group end forms `$end`, `&end`; DATCOM `$NAME ... $` cards; schema check and edit distance | rules of this repository (spec/namelist.md), the Fortran standard text rule name: namelist group | missing | none |
| DATCOM deck: cards, groups, `SAVE`, limits; output pages, flight conditions, tables, cells `NDM`, `NA`, asterisks, blank | the files in docs/sources/datcom/ (namelist.pdf and the 11 samples of AFFDL-TR-79-3032), spec/datcom.md; no other DATCOM reader or port was read | missing | direct (the sample text and the PDF only) |
| https://www.pdas.com/packages/datcom.zip | 2026-12-26 | 32c4a87fe5b1311b8136cccca33d17f692878503b1f42be116389cb3912a7042 | docs/sources/datcom/namelist.pdf and ex1.inp to ex11.out (only these files of the zip are kept; `datcom.f`, the Windows samples and readme.txt are not in the repository; the distributor names the program public domain; the report AFFDL-TR-79-3032 has the mark `Approved for public release; distribution unlimited`) |
