# unformatted: rules

Source of the rules: the output of `tests/oracle/unfmt.f90` compiled with gfortran 15.2 for four layouts (data in
`tests/data/unfmt_<layout>.out`). Rules taken only from the text of the standard have `read: none` in PROVENANCE.md.

## Sequential records
- A record is one or more subrecords. A subrecord is: marker, data, marker. The marker has 4 or 8 bytes, signed, in
  little or big endian (the byte order of the numbers of the file).
- The first marker has the length of the data, negative when another subrecord of the same record follows.
  The second marker has the length of the data, negative when a subrecord of the same record came before.
  Example with `-fmax-subrecord-length=16` and 20 bytes: `-16`, 16 bytes, `16`, `4`, 4 bytes, `-4`.
  With exactly 32 bytes: `-16`, 16 bytes, `16`, `16`, 16 bytes, `-16` (the last subrecord is full).
- A record of 0 bytes (`write(u)` with no items) is the markers 0 and 0. **Differs from the task text**, which
  asks for an error for a record of 0 bytes: gfortran writes and reads such records, so the crate reads them as a
  record of 0 bytes. A decode that asks for a value from it fails with `EndOfRecord`.
- Errors carry the byte position and the record number from 1: a marker larger than the whole file
  (`MarkerTooLarge`, at the marker), a second marker that differs (`MarkerMismatch`, at the second marker), an end
  of file inside a marker, the data or between subrecords (`Truncated`, at the end of the file).
- The default longest subrecord of the writer is 2147483639 (value in the gfortran documentation of the option;
  not tested here, it needs a 2 GiB record).

## Detection
`detect_layout(first, file_len)` tries the 4 layouts. A layout fits when at least one subrecord is checked, each
marker fits in `file_len`, and each second marker in `first` agrees. When `first` is the whole file, a record that
is not complete does not fit. The answer is `One`, `Several` or `NoMatch`.

## Direct and stream
- Direct: record `n` (from 1) is at byte `(n - 1) * record_length * unit_bytes`. gfortran counts the length in bytes
  (`unit_bytes` 1). Some compilers count 4-byte words (`unit_bytes` 4). No markers.
- Stream: no markers; the bytes of the items are in order. `StreamCursor` is a `RecordReader` with `seek`.

## Items
`i1 i2 i4 i8` two's complement; `r4 r8` IEEE 754; complex is two reals; logical of 1, 2, 4 or 8 bytes (0 is false,
the writer gives 1 for true); text is bytes, blank filled on the right when written. The byte order is a parameter.
