# Functions

## Reading numbers (`ricemath_fortranio::number`)

### `parse_real_free`
```rust
let x = ricemath_fortranio::number::parse_real_free("1.5-3").unwrap(); // 0.0015
```
Reads `1.5`, `.5`, `5.`, `1E3`, `1D3`, `1.5Q2`, `1.5+3`, `inf`, `nan`. Errors: kind `BadNumber`, position of the first bad
byte. Limits: too large gives infinity; any length. `parse_real_free_f32` rounds to `f32`.

### `parse_real_field`
```rust
use ricemath_fortranio::number::{parse_real_field, Blanks};
let x = parse_real_field("  1234", 6, 2, 0, Blanks::Null).unwrap(); // 12.34
```
Rules of F, E, D, G input: no point means the last `d` digits are the fraction; `BZ` (`Blanks::Zero`) reads blanks as zeros;
the scale factor applies only without an exponent. Errors: `BadNumber`.

### `parse_int_field`, `parse_radix_field`, `parse_logical_field`
```rust
use ricemath_fortranio::number::*;
assert_eq!(parse_int_field(" -12", 4, Blanks::Null).unwrap(), -12);
assert_eq!(parse_radix_field("ff", 2, 16, Blanks::Null).unwrap(), 255);
assert_eq!(parse_logical_field(".false.", 7), Ok(false));
```
Errors: `BadNumber`, `Overflow` (integer above `i64`, radix above 64 bits), `BadLogical`.

## Writing digits

### `digits_fixed`, `digits_exp`
```rust
use ricemath_fortranio::number::{digits_fixed, digits_exp};
assert_eq!(digits_fixed(0.25, 1), "0.2");           // a tie goes to the even digit
assert_eq!(digits_exp(12345.0, 3), ("123".into(), 4));
```
Exact digits from the binary value. Not a number or infinity: empty result. Work grows with `d`, `n` and the size of `x`.

## FORMAT (`ricemath_fortranio::format`)

### `Format::parse`
```rust
let f = ricemath_fortranio::format::Format::parse("(I5,2(F8.3,1X),A)").unwrap();
assert_eq!(f.to_string(), "(I5,2(F8.3,1X),A)");
```
Errors: `BadFormat` with position and the missing part; `Limit` for more than 8 nested groups or a number above 100000.

## Unformatted files (`ricemath_fortranio::unformatted`)

Files from gfortran. Sequential files have a length marker before and after each record (4 or 8 bytes, little or
big endian). A record longer than `-fmax-subrecord-length` is in subrecords: the marker before the data is negative
when more subrecords of the record follow; the marker after the data is negative when a subrecord came before. With
a limit of 16 and 20 bytes of data the markers are `-16`, 16 bytes, `16`, `4`, 4 bytes, `-4`.

### `Records::new`, `RecordWriter`
```rust
use ricemath_fortranio::unformatted::*;
let layout = Layout::new(MarkerSize::Four, Endian::Little);
let mut w = RecordWriter::new(layout).with_max_subrecord(16);
w.write_record(&[7u8; 20]);
let bytes = w.into_bytes();
let rec = Records::new(&bytes, layout).next().unwrap().unwrap();
assert_eq!(&*rec, &[7u8; 20][..]);
```
A record of one part is borrowed; a record of several subrecords is joined. Errors (`UnformattedError`: kind,
byte position, record number from 1, reason): `MarkerTooLarge`, `MarkerMismatch`, `Truncated`. The iterator ends
after an error. A record of 0 bytes is valid (gfortran writes it for `write(u)` with no items). The memory used
is the size of the biggest record. `FileRecords` (feature `std`) reads from `Read + Seek` one record at a time and
checks each marker against the file length before it allocates.

### `detect_layout`
```rust
use ricemath_fortranio::unformatted::*;
let data = [2, 0, 0, 0, 7, 8, 2, 0, 0, 0];
assert!(matches!(detect_layout(&data, 10), Detection::One(_)));
```
Tries the 4 layouts on the first bytes; a layout fits when each marker fits in the file and each second marker
agrees. Answers `One`, `Several` (for example a file of empty records) or `NoMatch`. Limit: only the bytes given are checked.

### `DirectFile`, `StreamCursor`
```rust
use ricemath_fortranio::unformatted::*;
let d = DirectFile::new(16);                 // record length in bytes (gfortran)
assert_eq!(d.offset(3).unwrap(), 32);        // record n starts at (n - 1) * length
let words = DirectFile { record_length: 4, unit_bytes: 4 }; // compilers that count 4-byte words
assert_eq!(words.offset(2).unwrap(), 16);
```
Errors: `BadRecordNumber` (record 0), `Truncated`. A stream file has no markers: use `StreamCursor` (the same type as
`RecordReader`, with `seek`).

### `RecordReader`, `RecordEncoder`
```rust
use ricemath_fortranio::unformatted::*;
let mut e = RecordEncoder::new(Endian::Big);
e.put(42i32).put_slice(&[1.5f64, 2.5]);
let mut r = RecordReader::new(e.as_bytes(), Endian::Big);
assert_eq!(r.get::<i32>().unwrap(), 42);
assert_eq!(r.get_array::<f64>(2).unwrap(), vec![1.5, 2.5]);
r.finish().unwrap();
```
Reads `i8 i16 i32 i64 f32 f64` (generic), `complex`, `logical` (1, 2, 4, 8 bytes; 0 is false), `text(n)`, arrays.
`finish()` fails with `BytesLeft` when bytes remain. Errors: `EndOfRecord`, `BadValue`. The size of an array is checked before
memory is used.

### `parse_layout`
```rust
use ricemath_fortranio::unformatted::*;
let specs = parse_layout("i4, 3*r8").unwrap();
assert_eq!(specs.len(), 2);
```
Items `i1 i2 i4 i8`, `r4 r8`, `c4 c8`, `l1 l2 l4 l8`, `aN`, with a repeat count. Errors: `BadLayout` (byte offset), `Limit`.
The example `examples/unformatted_records.rs` prints the records of a file with such a layout.
