# Methods of unformatted.rs

A sequential file is a series of records. A record is one or more subrecords; a subrecord is `[marker][data][marker]`.
A marker is a signed integer of 4 or 8 bytes, little or big endian, that holds the data length `L`. A record of one
subrecord has `L` in both markers. A record of several subrecords has, in each subrecord but the last, `-L` in the
first marker; in each subrecord but the first, `-L` in the second marker. The layout was read from the output of
gfortran 15.2 programs (tests/data/unfmt_m4le.out, m4be, m8le, m8be).

## MarkerSize bytes

Calculates: 4 for `Four`, 8 for `Eight`. Source: a definition. No error.

## Layout new

Calculates: a `Layout` from a marker size and a byte order. It stores both. Source: a definition. No error.

## Records accessors

`Records::new` stores the data, the layout and the start state (position 0, record 0). `Records::position` gives the
byte offset of the next record. Source: definitions. No error. (The iteration itself is `Iterator::next`, not a public
function of its own.)

## RecordWriter accessors

`RecordWriter::new` makes a writer with the empty buffer and the longest subrecord of gfortran, 2 147 483 639 bytes.
`as_bytes` borrows the buffer; `into_bytes` gives it away. Source: definitions. No error.

## RecordWriter with_max_subrecord

Calculates: the writer with a new longest subrecord `s`. Equation: `s' = clamp(s, 1, top)` where `top` is `i32::MAX`
for 4-byte markers and `i64::MAX` for 8-byte markers. Units: bytes. A value of 0 becomes 1. Source: a definition; the
name of the option `-fmax-subrecord-length` is from the gfortran manual (not read).

## RecordWriter write_record

Calculates: the bytes of one record, appended to the buffer.

Steps: an empty record is two zero markers. Else the data is cut in `c = ceil(len / s)` chunks of at most `s` bytes.
For chunk `i` (from 0) with length `L`: the first marker is `-L` when `i + 1 < c`, else `L`; the second marker is `L`
when `i = 0`, else `-L`. The chunk is written between its markers. A 4-byte marker with a length above `i32::MAX` is
written as `i32::MAX`, but `with_max_subrecord` makes that impossible.

Errors: none. Source: tests/data/unfmt_*.out (gfortran 15.2 output).

## RecordWriter flush_to

Calculates: nothing; it writes the buffer to a `std::io::Write` and empties the buffer. Error: that of the writer.
Source: a definition. Only with the feature `std`.

## detect_layout

Calculates: which of the four layouts fit the first bytes of a file of a known length.

Steps: for each layout, walk the bytes in `first`. At each position read a marker, take `L = |marker|`; reject when `L`
is larger than the file or the subrecord would end after the file. When the closing marker is in `first`, it must be
`L` for the first subrecord of a record and `-L` for a later one (`check_after`); the sign of the first marker says if
another subrecord follows. A subrecord that goes past `first` ends the walk with success. When `first` ends exactly at
the end of the file, a record may not end open. At least one marker must be checked. One fitting layout gives
`Detection::One`; several give `Several` (empty records fit all layouts); none gives `NoMatch`.

Errors: none. Source: the four layouts of tests/data/unfmt_*.out; the acceptance test is this crate's rule.

## DirectFile accessors

`DirectFile::new(n)` makes a file of records of `n` units (1 unit = 1 byte). `record_bytes` is `n × unit` or `None`
on overflow. Source: definitions.

## DirectFile offset

Calculates: the byte offset of record `n`. Equation: `offset = (n - 1) × size`, with `n ≥ 1` and `size` in bytes. The
product is checked. Error: `BadRecordNumber` for `n = 0` or an overflow. Source: a definition of direct access: the
records follow each other with no marker.

## DirectFile record

Calculates: the slice of record `n` in a file in memory. Steps: `offset`, then `[offset, offset + size)`. Errors:
`BadRecordNumber`; `Truncated` when the file ends before the end of the record. Source: a definition.

## DirectFile record_count

Calculates: the whole records of a file. Equation: `floor(file_len / size)`; 0 when `size` is 0 or overflows.
Source: a definition.

## DirectFile write_record

Calculates: record `n` in a buffer. Steps: `offset`; the data may not be longer than the record (`Limit`); the buffer
grows with zero bytes up to the end of the record; the data is copied and the rest of the record is set to zero.
Errors: `BadRecordNumber`, `Limit`. Source: a definition.

## FileRecords accessors

`FileRecords::new` finds the file length by a seek to the end and then goes back to the start. It reads no record.
Error: the error of the reader. Source: a definition.

## RecordReader accessors

`new` stores the data, the byte order and position 0. `for_record` sets the record number that errors carry.
`position` is the offset of the next byte; `remaining` is `len - position`. Source: definitions. No error.

## RecordReader seek

Calculates: sets the position to `pos`. Error: `EndOfRecord` when `pos` is above the length. Source: a definition.

## RecordReader bytes

Calculates: the next `n` bytes and moves on. Error: `EndOfRecord` when fewer than `n` bytes are left. Source: a
definition.

## RecordReader get

Calculates: one `i8`, `i16`, `i32`, `i64`, `f32` or `f64` from the next `T::SIZE` bytes, with the byte order of the
reader (`from_le_bytes` or `from_be_bytes`; a real is the IEEE binary layout, bit for bit). Error: `EndOfRecord`.
`get_array` and `complex` repeat it (`get_array` checks `count × size` before it uses memory).
Source: tests/data/unfmt_*.out (gfortran 15.2 output).

## RecordReader logical

Calculates: a logical of 1, 2, 4 or 8 bytes. Rule: false when all bytes are 0, else true. Errors: `BadValue` for another
size, `EndOfRecord`. Source: a definition.

## RecordReader text

Calculates: `n` bytes as UTF-8 text. Errors: `EndOfRecord`; `BadValue` when the bytes are not UTF-8. Source: a definition.

## RecordReader finish

Calculates: success when no byte is left, else `BytesLeft` with the position of the first unused byte. Source: a
definition.

## RecordReader read_fields

Calculates: the values of a layout (`parse_layout`) in order. Steps: for each item and each repeat, stop when
`max_values` is reached; else read it with `get`, `complex`, `logical` or `bytes` and make a `Value` (integers of 1, 2, 4
bytes widen to `i64`; text uses a lossy UTF-8 conversion). Error: `EndOfRecord`. Source: a definition.

## RecordEncoder accessors

`new` makes an empty record with a byte order. `as_bytes` borrows the bytes; `into_bytes` gives them away.
Source: definitions. No error.

## RecordEncoder put

Calculates: appends the bytes of a number in the byte order of the encoder (`to_le_bytes` or `to_be_bytes`); the
inverse of `RecordReader::get`. `put_slice` and `put_complex` call it for each item. Source: tests/data/unfmt_*.out
(gfortran 15.2 output; the crate output is read back by a compiled program).

## RecordEncoder put_logical

Calculates: a logical of 1, 2, 4 or 8 bytes: all zero bytes, and the byte of the least significant position is 1 for
true (the first byte for little endian, the last for big endian). Error: `BadValue` for another size. Source: a
definition.

## RecordEncoder put_text

Calculates: exactly `width` bytes: the text cut at `width` bytes, or filled with blanks (0x20), as a Fortran
assignment to `CHARACTER(width)`. A cut may split a multi-byte character. Source: a definition.

## parse_layout

Calculates: the list of items of a layout text such as `i4, 3*r8`.

Steps: split at commas; for each item an optional `n*` repeat count (1 to 1 000 000), then a letter and a size: `i`
1, 2, 4, 8; `r` 4, 8; `c` 4, 8; `l` 1, 2, 4, 8; `a` any size above 0. Case is not significant. Errors: `BadLayout` with the
byte offset; `Limit` for more than 4096 items or a repeat count above 1 000 000. Source: a definition; the notation is
this crate's.
