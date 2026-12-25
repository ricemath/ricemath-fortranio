# The case file `rmcase 1`

A case file holds recorded calls of a routine: what each argument was before the call and after it. A reader can be
written from this page in a day. Both the Fortran module `fortran-capture/rm_capture.f90` and `src/capture.rs` follow it.

## Header

Text lines, each ended by byte 10 (a byte 13 before it is ignored by the Rust reader):

```
rmcase 1
byte-order little
writer rm_capture.f90
data
```

- The first line is exactly `rmcase 1`.
- `byte-order little` or `byte-order big`: the order of all numbers of the data, as of the machine that wrote it.
  The writer does not change the order. `src/capture.rs` reads `little` only.
- `writer <text>` is free text. Unknown lines are skipped. A line is at most 256 bytes.
- The line `data` ends the header. The data follows at the next byte, up to the end of the file.

## Data: calls one after the other

All integers are 32-bit unsigned (`u32`, the lower bound is signed) in the byte order of the header.
A *name* is `u32 length` (at most 256) and that many bytes.

```
call     = "CALL" (4 bytes) | name routine | u32 call number | u32 argument count | argument*
argument = name | u32 kind | u32 direction | u32 element size | u32 rank
           | (i32 lower bound, u32 extent) * rank | u32 n_before | n_before bytes | u32 n_after | n_after bytes
```

- Call number: counted from 1 in the recording program, also for calls that were not recorded.
- Kind: 1 `i4`, 2 `i8`, 3 `r4`, 4 `r8`, 5 `c8` (two `r4`), 6 `c16` (two `r8`), 7 `l4` (0 false, other true), 8 `text`.
- Direction: 1 `in` (n_after is 0), 2 `out` (n_before is 0), 3 `inout` (both).
- Element size: 4, 8, 8, 8, 8, 16, 4 for the kinds 1 to 7; the text length for kind 8.
- Rank: 0 for a scalar, up to 3. Values are in Fortran order (the first subscript runs fastest). A lower bound is
  the first subscript (1 if the program did not say another).
- n_before and n_after are 0 or the product of the extents times the element size. Text is not terminated and not
  padded by the writer; the bytes are those of the Fortran variable.
- COMMON variables are arguments like others; the recording program names them, for example `/TSTAT/NCALL`.

## Errors of a reader

A reader reports a byte position and a reason for: bad first line, other byte order, header without `data`, a tag that is
not `CALL`, unknown kind or direction, rank above 3, sizes that disagree, a file that ends inside a call. It must not
allocate more than the file holds: read values in chunks.

## Recording rules of the Fortran module

`rmc_in` stores the value before the call; `rmc_out` the value after it. The same name in both gives `inout`. A call
is written at `rmc_end`. `rmc_open(file, every_n, max_calls)` records each `every_n`-th call and at most `max_calls` calls.
Checked against gfortran 15.2: tests/oracle/capture.f90, tests/data/capture.out.
