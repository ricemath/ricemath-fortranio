# Methods of capture.rs

The file form `rmcase 1` is defined in spec/rmcase.md. It was checked against the output of the Fortran module
fortran-capture/rm_capture.f90 compiled with gfortran 15.2 (tests/data/capture.out, program tests/oracle/capture.f90).
All sections are definitions; no number comes from outside this repository.

## CaseReader new

Calculates: the reader of a case file. Steps: read lines up to the line `data`; the first must be `rmcase 1`, a line
`byte-order little` must exist (big is refused), `writer <text>` is kept, other lines are skipped. A line is at most 256
bytes. Errors: bad first line, other byte order, missing header end; the position is the byte offset of the line.

## CaseReader next_call

Calculates: the next call, or `None` at the end. Steps: tag `CALL`, name, call number, argument count (at most 4096),
then each argument as in spec/rmcase.md. The byte counts must be 0 or elements times element size, and fit the
direction. Values are read in chunks of 64 KiB, so a false length cannot allocate more than the file holds.
Errors: bad tag, unknown kind or direction, rank above 3, sizes that disagree, file that ends too soon; the position is
the byte offset of the field.

## Arg before_data

Calculates: the values before the call as `Data`: integers widen to `i64`, `r4` and `c8` widen to `f64` (exact),
`l4` is true for any non-zero value, text gives one byte string for each element. Error: byte count not a multiple
of the element size.

## Arg after_data

Calculates: as `before_data` for the bytes after the call.

## Arg count

Calculates: the product of the extents (1 for a scalar).

## Data to_bytes

Calculates: the little-endian bytes of the values for a kind; the inverse of the decoding (`r4` values are narrowed).
Error: the variant does not fit the kind.

## Kind size

Calculates: 4 for `i4 r4 l4`, 8 for `i8 r8 c8`, 16 for `c16`, none for text.

## encode_header

Calculates: the header text of spec/rmcase.md as bytes.

## encode_call

Calculates: the bytes of one call in the form of spec/rmcase.md; names are cut at 256 bytes.

## replay

Calculates: for each call in the file the closure gets the call and gives the outputs. For each argument with
direction `out` or `inout`, the recorded value after the call `a` and the given value `b` are compared with
`compare_arrays` (`abs_tol` and `rel_tol` of the argument; NaN equals NaN): two numbers agree when `a = b`, or
`|a-b| <= abs`, or `|a-b| <= rel * max(|a|,|b|)`. Complex values are compared as two real arrays. Text must be equal
byte by byte. A missing output, a type or a length that does not fit counts as a bad output. For each argument the
report keeps the count of calls, the largest absolute and relative difference with call number and subscript (from
the recorded lower bounds), the count outside, and whether all bits were equal. Errors: a bad case file.

## ReplayReport equal

Calculates: true when no argument has a value outside its tolerance or a bad output.

## ArgReport equal

Calculates: the same for one argument.

## ReplayReport to_text

Calculates: the text of the report: the result line and one line for each argument.

## reduce

Calculates: a set of call numbers: the `n` calls with the largest absolute difference (ties: smaller number first), and
for each numeric input the call with its smallest and the call with its largest value. Output sorted without repeats.

## extract

Calculates: a new case file with the header and the calls whose numbers are in the list, in file order.
