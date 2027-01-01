# Functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

## In plain words

### Number types

Real-number functions that return numbers may have `name_f32` and `name_ratio` forms. The former takes `f32` and rounds once; the latter takes integers and exact ratios. Text results such as `digits_fixed` and `digits_exp` have no numeric forms. This library does not measure numbers, so it has no `name_u` forms. An integer that `f64` cannot hold is an error. The list of forms is in `docs/number-forms.tsv`. No function takes an uncertainty: see [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

For example, `number::parse_real_free("1.5")` returns `Ok(1.5)`; `number::parse_real_free_f32("0.1")` returns `Ok(0.1f32)`; `ExactNumber::to_f64(7_u32)` returns `Some(7.0)`; and `ExactNumber::to_f64((1_i64, 3_i64))` returns the nearest `f64` to one third. A ratio result is exact for a function whose list gives an exact formula.

**How it fits:** the number forms are read by [`parse_real_free`](#parse-real-free) and the other readers. Each form uses the [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) type named in its list entry.

This library reads and writes files used by [Fortran](https://en.wikipedia.org/wiki/Fortran) programs.
It also compares numerical outputs and replays recorded calls to help you replace an old routine.

**What you can do with it:**

- Read a number with [`parse_real_free`](#parse-real-free).
- Read or write text with a layout through [`Format::parse`](#format-parse), [`read_formatted`](#read-formatted) and [`write_formatted`](#write-formatted).
- Read values without a layout through [`read_list`](#read-list).
- Read named settings through [`Namelist::parse`](#namelist-parse).
- Read [binary files](https://en.wikipedia.org/wiki/Binary_file) through [`Records::new`](#records-new).
- Compare numerical outputs through [`compare_text`](#compare-text) or [`compare_arrays`](#compare-arrays).
- Test a replacement routine through [`replay`](#replay).
- Read [USAF Digital DATCOM](https://en.wikipedia.org/wiki/USAF_Digital_DATCOM) input and output through [`DatcomDeck::parse`](#datcom-deck) and [`DatcomOutput::parse`](#datcom-output).

**Who uses it:**

- Software engineers compare an old routine's recorded outputs with a replacement's outputs.
- Scientific programmers read text and binary results from Fortran programs.
- Aerospace engineers check DATCOM input cards and export output tables.

**Main topics:**

- [Parsing](https://en.wikipedia.org/wiki/Parsing): turn number text and layout text into values the program can use.
- [Input and output](https://en.wikipedia.org/wiki/Input/output): read and write Fortran text <abbr title="A record is a unit of data handled together, such as a text line.">records</abbr> and named groups.
- [Binary files](https://en.wikipedia.org/wiki/Binary_file): read and write records with an explicit <abbr title="A byte is a unit of storage used to hold file data.">byte</abbr> layout.
- [Regression testing](https://en.wikipedia.org/wiki/Regression_testing): compare outputs and replay calls after a routine changes.
- [USAF Digital DATCOM](https://en.wikipedia.org/wiki/USAF_Digital_DATCOM): read input cards and output tables for aerodynamic work.

## Words to know

These links explain words; the Sources lines below give the sources of the functions.

- [Fortran](https://en.wikipedia.org/wiki/Fortran) is a programming language used for scientific programs.
- [Parsing](https://en.wikipedia.org/wiki/Parsing) means reading text according to rules to recover its parts and values.
- [Input and output](https://en.wikipedia.org/wiki/Input/output) mean the data a program reads and writes.
- [FORMAT](https://en.wikipedia.org/wiki/Fortran) describes how Fortran places values in text fields.
- [List-directed input and output](https://en.wikipedia.org/wiki/Fortran) let Fortran read or write values without an explicit FORMAT.
- [NAMELIST](https://en.wikipedia.org/wiki/Fortran) is a Fortran text form that assigns values by name within a named group.
- [Record](https://en.wikipedia.org/wiki/Record_(computer_science)) means a unit of data handled together, such as a text line or a binary payload.
- [Field](https://en.wikipedia.org/wiki/Field_(computer_science)) means one part of a record that holds a value.
- [Descriptor](https://en.wikipedia.org/wiki/Fortran) means a FORMAT instruction for a value or a change of position or mode.
- [Reversion](https://en.wikipedia.org/wiki/Fortran) means using part of a FORMAT again when values remain.
- [Scale factor](https://en.wikipedia.org/wiki/Scientific_notation) changes the power of ten used to read or print a number.
- [Radix](https://en.wikipedia.org/wiki/Radix) means the base of a number system.
- [Exponent](https://en.wikipedia.org/wiki/Scientific_notation) tells how many powers of the base multiply a number.
- [Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic) stores a finite set of significant digits with an exponent.
- [Rounding](https://en.wikipedia.org/wiki/Rounding) replaces a value with a nearby value that fits the available digits.
- [Ties to even](https://en.wikipedia.org/wiki/Rounding) choose the result whose last digit is even when the value lies halfway between results.
- [Infinity](https://en.wikipedia.org/wiki/IEEE_754) is a special floating-point value used beyond the finite range.
- [NaN](https://en.wikipedia.org/wiki/NaN) means a floating-point value that is not a number.
- [Overflow](https://en.wikipedia.org/wiki/Arithmetic_overflow) means a result exceeds the range its representation can hold.
- [Integer](https://en.wikipedia.org/wiki/Integer) means a whole number.
- [Logical value](https://en.wikipedia.org/wiki/Boolean_data_type) means true or false.
- [Complex number](https://en.wikipedia.org/wiki/Complex_number) has a real part and an imaginary part.
- [Byte](https://en.wikipedia.org/wiki/Byte) means a unit of storage used to hold file data.
- [Binary file](https://en.wikipedia.org/wiki/Binary_file) stores bytes that need a layout to interpret them as values.
- [Endianness](https://en.wikipedia.org/wiki/Endianness) means the order of bytes within a stored number.
- [Record marker](https://en.wikipedia.org/wiki/Fortran) means a length stored beside an unformatted sequential record.
- [Subrecord](https://en.wikipedia.org/wiki/Fortran) means a stored piece of a larger unformatted record.
- [Sequential access](https://en.wikipedia.org/wiki/Sequential_access) reads records in their stored order.
- [Direct access](https://en.wikipedia.org/wiki/Random_access) finds a record by its number and fixed length.
- [Stream](https://en.wikipedia.org/wiki/Stream_(computing)) means data read or written as a sequence without record markers.
- [Iterator](https://en.wikipedia.org/wiki/Iterator) provides the next item each time you ask for it.
- [Array](https://en.wikipedia.org/wiki/Array_(data_structure)) holds values selected by their positions, called subscripts.
- [Column-major order](https://en.wikipedia.org/wiki/Row-_and_column-major_order) stores adjacent rows of a column before moving to the next column.
- [Rank](https://en.wikipedia.org/wiki/Array_(data_structure)) means the number of dimensions in an array.
- [Schema](https://en.wikipedia.org/wiki/Data_model) describes the allowed names, types and shapes of data.
- [Edit distance](https://en.wikipedia.org/wiki/Edit_distance) measures how many edits turn one name into another.
- [Absolute and relative difference](https://en.wikipedia.org/wiki/Approximation_error) compare a gap directly or in relation to the values being compared.
- [Tolerance](https://en.wikipedia.org/wiki/Approximation_error) means an allowed difference when comparing numerical results.
- [Unit in the last place](https://en.wikipedia.org/wiki/Unit_in_the_last_place) measures the spacing of nearby floating-point values.
- [Regression testing](https://en.wikipedia.org/wiki/Regression_testing) checks whether a change alters behavior that should stay the same.
- [Closure](https://en.wikipedia.org/wiki/Closure_(computer_programming)) is a callable piece of code that can use values from its surrounding scope.
- [Serialization](https://en.wikipedia.org/wiki/Serialization) turns structured values into bytes or text that can be stored and read back.
- [CSV](https://en.wikipedia.org/wiki/Comma-separated_values) stores table rows as text fields separated by commas.
- [JSON](https://en.wikipedia.org/wiki/JSON) stores structured values as text with named fields and lists.
- [DATCOM](https://en.wikipedia.org/wiki/USAF_Digital_DATCOM) is a program for estimating aircraft stability and control characteristics.
- [Control card](https://en.wikipedia.org/wiki/Punched_card) means a line of instructions in the card-based input form.
- [Aerodynamics](https://en.wikipedia.org/wiki/Aerodynamics) studies air motion and the forces it produces.
- [Derivative](https://en.wikipedia.org/wiki/Derivative) describes how a quantity changes as another quantity changes.
- [Owned and borrowed values](https://en.wikipedia.org/wiki/Rust_(programming_language)) distinguish values held by the caller from references to values held elsewhere.

- [Scientific notation](https://en.wikipedia.org/wiki/Scientific_notation) writes a number as significant digits multiplied by a power of ten.
- [Fixed-point form](https://en.wikipedia.org/wiki/Fixed-point_arithmetic) places a set number of digits after the point.
- [Null value](https://en.wikipedia.org/wiki/Fortran) in list-directed input leaves the corresponding destination value unchanged.
- [Padding](https://en.wikipedia.org/wiki/Padding_(computing)) fills unused positions with extra characters such as blanks.
- [Offset](https://en.wikipedia.org/wiki/Offset_(computer_science)) means a position counted from the start of some data.
- [Shape and bounds](https://en.wikipedia.org/wiki/Array_(data_structure)) give an array's dimension lengths and allowed subscript ranges.
- [Kind](https://en.wikipedia.org/wiki/Data_type) identifies how a value is represented, such as a real number or an integer of a chosen storage size.
- [Allocation](https://en.wikipedia.org/wiki/Memory_management) reserves memory to hold values while a program runs.
- [Trait](https://en.wikipedia.org/wiki/Trait_(computer_programming)) describes operations a type provides, such as writing text.
- [Feature](https://en.wikipedia.org/wiki/Rust_(programming_language)) means a build option that enables part of this crate, such as file access through `std`.
- [gfortran](https://en.wikipedia.org/wiki/GNU_Fortran) is the Fortran compiler used as the text-output reference for this library.
- [Tab stop](https://en.wikipedia.org/wiki/Tab_key) is a column position where text resumes after a tab.

## How the parts fit together

- Numbers: use [`parse_real_free`](#parse-real-free) for standalone text or [`parse_real_field`](#parse-real-field) for a field with FORMAT rules; use [`digits_fixed` or `digits_exp`](#digits) for digit text.
- Formatted records: call [`Format::parse`](#format-parse), then pass the result to [`read_formatted`](#read-formatted) or [`write_formatted`](#write-formatted); use [`fixed_columns`](#fixed-columns) when you only need to split a line.
- Lists and named groups: use [`read_list`](#read-list) and [`write_list`](#write-list) without a FORMAT; for named values, call [`Namelist::parse`](#namelist-parse), [`Namelist::check`](#namelist-check), then the [typed getters](#namelist-getters) or [`Namelist::write`](#namelist-write).
- Binary records: call [`detect_layout`](#detect-layout) when the record-marker layout is unknown, choose a confirmed layout, then use [`Records::new`](#records-new) and [`RecordReader`](#record-codec); use [`DirectFile` or `StreamCursor`](#direct-stream) for files without sequential record markers.
- Binary output: fill a [`RecordEncoder`](#record-codec), then pass its bytes to [`RecordWriter`](#records-new) for sequential records; [`parse_layout`](#parse-layout) instead describes the fields inside a record for `read_fields`.
- Comparisons: optionally call [`Rules::parse`](#rules-parse), then [`compare_text`](#compare-text); use [`compare_arrays`](#compare-arrays) when the values are already arrays.
- Recorded calls: create a [`CaseReader`](#case-reader), pass it to [`replay`](#replay), then use [`reduce` and `extract`](#reduce-extract) to keep selected calls for later tests; the [encoding helpers](#case-codec) create case files from Rust.
- DATCOM: parse a deck with [`DatcomDeck::parse`](#datcom-deck) before checking or writing it; parse result text with [`DatcomOutput::parse`](#datcom-output) before exporting tables.

![Call paths for formatted text, sequential binary records, and recorded-call replay](../images/fortranio-call-map.svg)

## Reading numbers (`ricemath_fortranio::number`)

<a id="parse-real-free"></a>

### `parse_real_free`
```rust
let x = ricemath_fortranio::number::parse_real_free("1.5-3").unwrap(); // 0.0015
```
Reads `1.5`, `.5`, `5.`, `1E3`, `1D3`, `1.5Q2`, `1.5+3`, `inf`, `nan`. Errors: kind `BadNumber`, position of the first bad
byte. Limits: too large gives infinity; any length. `parse_real_free_f32` rounds to `f32`.

**How it fits:** Use this parser for a standalone [floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic). Use [`parse_real_field`](#parse-real-field) when a field has FORMAT rules, or [`read_list`](#read-list) for a sequence of values.

<a id="parse-real-field"></a>
Sources: `parse_real_free`: algorithm, docs/methods/number.md#parse_real_free. <!-- bibliography -->

### `parse_real_field`
```rust
use ricemath_fortranio::number::{parse_real_field, Blanks};
let x = parse_real_field("  1234", 6, 2, 0, Blanks::Null).unwrap(); // 12.34
```
Rules of F, E, D, G input: no point means the last `d` digits are the fraction; `BZ` (`Blanks::Zero`) reads blanks as zeros;
the scale factor applies only without an exponent. Errors: `BadNumber`.

**How it fits:** Use this parser after [`fixed_columns`](#fixed-columns) when you already know the field settings. Use [`read_formatted`](#read-formatted) to apply a whole FORMAT; both support [scientific notation](https://en.wikipedia.org/wiki/Scientific_notation).

<a id="parse-other-fields"></a>
Sources: `parse_real_field`: algorithm, docs/methods/number.md#parse_real_field. <!-- bibliography -->

### `parse_int_field`, `parse_radix_field`, `parse_logical_field`
```rust
use ricemath_fortranio::number::*;
assert_eq!(parse_int_field(" -12", 4, Blanks::Null).unwrap(), -12);
assert_eq!(parse_radix_field("ff", 2, 16, Blanks::Null).unwrap(), 255);
assert_eq!(parse_logical_field(".false.", 7), Ok(false));
```
Errors: `BadNumber`, `Overflow` (integer above `i64`, radix above 64 bits), `BadLogical`.

**How it fits:** These functions read individual [fields](https://en.wikipedia.org/wiki/Field_(computer_science)) after [`fixed_columns`](#fixed-columns) splits a line. Use [`read_formatted`](#read-formatted) when a FORMAT describes the whole record.
Sources: `parse_int_field`: algorithm, docs/methods/number.md#parse_int_field; `parse_radix_field`: algorithm, docs/methods/number.md#parse_radix_field; `parse_logical_field`: algorithm, docs/methods/number.md#parse_logical_field. <!-- bibliography -->

## Writing digits

<a id="digits"></a>

### `digits_fixed`, `digits_exp`
```rust
use ricemath_fortranio::number::{digits_fixed, digits_exp};
assert_eq!(digits_fixed(0.25, 1), "0.2");           // a tie goes to the even digit
assert_eq!(digits_exp(12345.0, 3), ("123".into(), 4));
```
Exact digits from the binary value. Not a number or infinity: empty result. Work grows with `d`, `n` and the size of `x`.

**How it fits:** Use these helpers when you need digit text with explicit [rounding](https://en.wikipedia.org/wiki/Rounding). Use [`write_formatted`](#write-formatted) when you also need field widths and FORMAT descriptors.
Sources: `digits_fixed`: derived, docs/methods/number.md#digits_fixed; `digits_exp`: derived, docs/methods/number.md#digits_exp. <!-- bibliography -->

## FORMAT (`ricemath_fortranio::format`)

<a id="format-parse"></a>

### `Format::parse`
```rust
let f = ricemath_fortranio::format::Format::parse("(I5,2(F8.3,1X),A)").unwrap();
assert_eq!(f.to_string(), "(I5,2(F8.3,1X),A)");
```
Errors: `BadFormat` with position and the missing part; `Limit` for more than 8 nested groups or a number above 100000.

**How it fits:** This [parsing](https://en.wikipedia.org/wiki/Parsing) step produces the layout used by [`write_formatted`](#write-formatted) and [`read_formatted`](#read-formatted). Parse a layout before passing it to either function.

<a id="write-formatted"></a>
Sources: `Format::parse` is a source gap: only a paid standard; closed by the owner's decision of 2026-12-25. <!-- bibliography -->

### `write_formatted`, `write_formatted_to`
```rust
use ricemath_fortranio::format::{write::write_formatted, Format};
use ricemath_fortranio::value::ValueRef;
let f = Format::parse("(I3,F7.2)").unwrap();
let records = write_formatted(&f, &[ValueRef::Int(5), ValueRef::Real8(0.5)]).unwrap();
assert_eq!(records, ["  5   0.50"]);
```
Returns the records as text, without line ends. `write_formatted_to(&f, &values, &mut out)` writes each record and a
line feed to anything that implements `core::fmt::Write`. `ValueRef::Int` is an integer of 8 bytes, `ValueRef::Int4` one
of 4 bytes (it matters for `B`, `O`, `Z` of negative numbers); a complex value takes two real descriptors.
A `/` ends a record. When the format ends and values are left, a new record starts and control goes back to the last
group of the first level with its repeat count (or to the start). Errors: `Mismatch` (a value that does not agree with the
descriptor; `G` agrees with all types), `NoData` (values left and no data descriptor in the part that is used again),
`BadFormat` (`Iw.m` with `m > w`; `E`, `D`, `G` of a real with `d = 0` and no positive scale factor), `Unsupported` (`EX`),
`Limit` (more than 20 000 000 characters and items in one call). Output of trailing `X` or `T` is not padded.

Ten formats and what gfortran 15 writes for them (only gfortran was compared; no other compiler was run, and no source in
this repository describes another compiler for these rules):

| Format | Value | Output (between bars) |
|---|---|---|
| `F8.2` | 1e10 | `|********|` |
| `F4.3` | 0.5 | `|.500|` |
| `F3.2` | -0.5 | `|***|` |
| `F8.2` | -2.25E-101 | `|   -0.00|` |
| `E12.4` | 0.05 | `|  0.5000E-01|` |
| `1PE13.4` | -2.25E-101 | `|  -2.2500-101|` |
| `EN14.3` | -2.25E-101 | `|   -22.500-102|` |
| `2PF8.2` | 1.234 | `|  123.40|` |
| `G12.4` | 1.5 | `|   1.500    |` |
| `G12.4` | 1e10 | `|  0.1000E+11|` |

**How it fits:** Pass the result of [`Format::parse`](#format-parse) here to produce [Fortran](https://en.wikipedia.org/wiki/Fortran) text records. Use `write_formatted_to` for a text sink, or [`write_list`](#write-list) when no explicit FORMAT is needed.
Sources: `write_formatted`: algorithm, docs/methods/format.md#write_formatted; `write_formatted_to`: same-as. <!-- bibliography -->

## Unformatted files (`ricemath_fortranio::unformatted`)

Files from gfortran. Sequential files have a length marker before and after each record (4 or 8 bytes, little or
big endian). A record longer than `-fmax-subrecord-length` is in subrecords: the marker before the data is negative
when more subrecords of the record follow; the marker after the data is negative when a subrecord came before. With
a limit of 16 and 20 bytes of data the markers are `-16`, 16 bytes, `16`, `4`, 4 bytes, `-4`.

<a id="records-new"></a>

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

**How it fits:** Choose the record-marker layout first, using [`detect_layout`](#detect-layout) when needed. Pass each payload to [`RecordReader`](#record-codec), or pass bytes from `RecordEncoder` to `RecordWriter` for [serialization](https://en.wikipedia.org/wiki/Serialization).

<a id="detect-layout"></a>
Sources: `Records::new`: definition, docs/methods/unformatted.md#records-accessors. <!-- bibliography -->

### `detect_layout`
```rust
use ricemath_fortranio::unformatted::*;
let data = [2, 0, 0, 0, 7, 8, 2, 0, 0, 0];
assert!(matches!(detect_layout(&data, 10), Detection::One(_)));
```
Tries the 4 layouts on the first bytes; a layout fits when each marker fits in the file and each second marker
agrees. Answers `One`, `Several` (for example a file of empty records) or `NoMatch`. Limit: only the bytes given are checked.

**How it fits:** Use this check before [`Records::new`](#records-new) when marker size and [endianness](https://en.wikipedia.org/wiki/Endianness) are unknown. Resolve a `Several` result before choosing a layout; use [`DirectFile` or `StreamCursor`](#direct-stream) for files without these markers.

<a id="direct-stream"></a>
Sources: `detect_layout`: algorithm, docs/methods/unformatted.md#detect_layout. <!-- bibliography -->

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

**How it fits:** Use `DirectFile` for fixed-length [random access](https://en.wikipedia.org/wiki/Random_access), or `StreamCursor` for a stream without markers. Use [`Records::new`](#records-new) instead for sequential records, and [`RecordReader`](#record-codec) to decode their payloads.

<a id="record-codec"></a>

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

**How it fits:** Use these helpers to decode or encode values with explicit [endianness](https://en.wikipedia.org/wiki/Endianness). Read payloads from [`Records::new`](#records-new), or give encoded bytes to `RecordWriter`; [`parse_layout`](#parse-layout) supplies field descriptions for `read_fields`.

<a id="parse-layout"></a>

### `parse_layout`
```rust
use ricemath_fortranio::unformatted::*;
let specs = parse_layout("i4, 3*r8").unwrap();
assert_eq!(specs.len(), 2);
```
Items `i1 i2 i4 i8`, `r4 r8`, `c4 c8`, `l1 l2 l4 l8`, `aN`, with a repeat count. Errors: `BadLayout` (byte offset), `Limit`.
The example `examples/unformatted_records.rs` prints the records of a file with such a layout.

**How it fits:** This [parsing](https://en.wikipedia.org/wiki/Parsing) step describes the values inside a binary record for [`RecordReader::read_fields`](#record-codec). It serves a different layer from [`detect_layout`](#detect-layout), which checks record markers.
Sources: `parse_layout`: definition, docs/methods/unformatted.md#parse_layout. <!-- bibliography -->

## Reading with a FORMAT, and list-directed input and output

<a id="read-formatted"></a>

### `read_formatted`
```rust
use ricemath_fortranio::format::{read::read_formatted, Format};
use ricemath_fortranio::value::{Kind, Value};
let f = Format::parse("(F6.2/F5.0)").unwrap();
let mut out = Vec::new();
read_formatted(&f, &["1234", "12+3"], &[Kind::Real8, Kind::Real8], &mut out).unwrap();
assert_eq!(out, [Value::Real8(12.34), Value::Real8(12000.0)]);
```
`kinds` gives the type of each wanted value; the values are appended to `out`. Short records are filled with blanks
(`read_formatted_with` and `ReadOptions { pad: false }` make it an error). `T`, `TL`, `TR`, `X`, `/`, `BN`, `BZ`, `DC`, `kP`, `:`
and reversion work as for output. Errors name the record, the column and the descriptor (`position` is the column).
Kinds: `BadNumber`, `BadLogical`, `Overflow`, `EndOfInput`, `Mismatch`, `NoData`, `Unsupported` (text in the format, `G0`,
width 0), `Limit`. Limits: 5 million items per call; a field wider than 4096 must lie inside the record.

**How it fits:** Call [`Format::parse`](#format-parse) first, then read records using that layout. Use [`read_list`](#read-list) for [Fortran](https://en.wikipedia.org/wiki/Fortran) list-directed input without a FORMAT, or [`write_formatted`](#write-formatted) for output.

<a id="read-list"></a>
Sources: `read_formatted` is a source gap: no entry yet; the part of the register for this module is not written. <!-- bibliography -->

### `read_list`
```rust
use ricemath_fortranio::list::read_list;
use ricemath_fortranio::value::{Kind, Value};
let mut out = [Value::Real8(-99.0); 3];
let set = read_list("2*4,/", &[Kind::Real8; 3], &mut out).unwrap();
assert_eq!(set, [true, true, false]); // the third keeps its old value
```
Blanks, commas, line ends, `r*c`, `r*` and `,,` (null values), `/`, complex `(1.0, 2.0)`, text with or without quotes (also over
lines), logicals. `read_list_with` and `ListOptions { decimal_comma: true }` read `1,5; 2,5`. Errors: `BadNumber`,
`Overflow`, `BadLogical`, `EndOfInput` (values read before stay), `Mismatch`. Repeat counts up to 1000000000.

**How it fits:** Use this reader for [Fortran](https://en.wikipedia.org/wiki/Fortran) values without an explicit layout. Use [`read_formatted`](#read-formatted) when field positions matter, or [`Namelist::parse`](#namelist-parse) when values have names.

<a id="write-list"></a>
Sources: `read_list` is a source gap: no entry yet; the part of the register for this module is not written. <!-- bibliography -->

### `write_list`
```rust
use ricemath_fortranio::list::write_list;
use ricemath_fortranio::value::ValueRef;
assert_eq!(write_list(&[ValueRef::Real8(1.5)], 0), ["   1.5000000000000000     "]);
assert_eq!(write_list(&[ValueRef::Real4(0.1)], 0), ["  0.100000001    "]);
```
Writes the form of `PRINT *` of gfortran. List-directed output is the choice of each compiler: this function copies
gfortran, and a comparison with the output of another compiler needs the number-aware compare tool. `line_length = 0`
is the gfortran form (no new record); with 80 a new record starts before an item that does not fit. No errors.

**How it fits:** Use this writer for [Fortran](https://en.wikipedia.org/wiki/Fortran) list-directed text. Use [`write_formatted`](#write-formatted) for an explicit layout, and [`compare_text`](#compare-text) to compare numerical output across text forms.

<a id="fixed-columns"></a>
Sources: `write_list` is a source gap: no entry yet; the part of the register for this module is not written. <!-- bibliography -->

### `fixed_columns`
```rust
use ricemath_fortranio::fixed::fixed_columns;
assert_eq!(fixed_columns("  12  3.5abc", &[4, 2, 3], false), ["  12", "  ", "3.5"]);
```
Cuts a card image into fields; `true` as third argument expands tabs to stops of 8. No errors; short lines give empty fields.

**How it fits:** Use this helper to split a [record](https://en.wikipedia.org/wiki/Record_(computer_science)) before calling [`parse_real_field`](#parse-real-field) or the [other field parsers](#parse-other-fields). Use [`read_formatted`](#read-formatted) when a FORMAT should control the reading.
Sources: `fixed_columns` is a source gap: no entry yet; the part of the register for this module is not written. <!-- bibliography -->

## Comparing outputs (`ricemath_fortranio::compare`)

<a id="compare-text"></a>

### `compare_text`
```rust
use ricemath_fortranio::compare::{compare_text, Options};
let r = compare_text("x = 0.1000E+01\n", "x = 1.00000\n", &Options::default());
assert!(r.equal);
```
Cuts each line into numbers (`D` exponent, no exponent letter, `3*1.5`, `***`, `Inf`, `NaN`) and other text; the text must be
equal after blanks are joined. Options: `abs_tol`, `rel_tol`, `printed_digits`, `nan_equal`, `exact_blanks`, `rules`.
The report has the counts, the largest differences with line, column and number index, the first 20 differences, `to_text()`
and `to_json()`. Errors: none. Limits: the line alignment has at most `work_limit` cells, then the lines are compared in order and the
report has a note. Rules: see spec/compare.md. Command line: `fortranio-compare old.txt new.txt --abs 1e-12 --rel 1e-9 --rules file --json`
(result 0 equal, 1 different, 2 error).

**How it fits:** Load optional rules with [`Rules::parse`](#rules-parse) before comparing text for [regression testing](https://en.wikipedia.org/wiki/Regression_testing). Use [`compare_arrays`](#compare-arrays) when the values are already decoded.

<a id="compare-arrays"></a>
Sources: `compare_text`: definition, docs/methods/compare.md#compare_text. <!-- bibliography -->

### `compare_arrays`, `compare_arrays_f32`
```rust
use ricemath_fortranio::compare::{compare_arrays, Options};
let r = compare_arrays(&[1.0, 2.0], &[1.0, 2.0], &[2], &Options::default()).unwrap();
assert!(r.equal);
```
The same report for arrays; subscripts from 1, column-major; differences also in units in the last place. Errors: `Mismatch`
(length and shape do not agree), `Limit` (shape too large).

**How it fits:** Use these functions after a reader has produced numerical [arrays](https://en.wikipedia.org/wiki/Array_(data_structure)). Use [`compare_text`](#compare-text) when you need to compare numbers within text, or [`replay`](#replay) to compare recorded routine calls.

<a id="rules-parse"></a>
Sources: `compare_arrays`: definition, docs/methods/compare.md#compare_arrays; `compare_arrays_f32`: same-as. <!-- bibliography -->

### `Rules::parse`
```rust
let rules = ricemath_fortranio::compare::Rules::parse("ignore line Date:*\n").unwrap();
```
Reads the rules file. Errors: `Mismatch`, `BadNumber`, with the position of the bad line.

**How it fits:** Put the parsed rules into the options passed to [`compare_text`](#compare-text). Rules select which text matters during [regression testing](https://en.wikipedia.org/wiki/Regression_testing).
Sources: `Rules::parse`: definition, docs/methods/compare.md#rules-parse. <!-- bibliography -->

## Recorded calls (`ricemath_fortranio::capture`)

The file form is in spec/rmcase.md; the Fortran module that writes it is fortran-capture/rm_capture.f90.

<a id="replay"></a>

### `replay`
```rust
use ricemath_fortranio::capture::*;
let a = Arg { name: "Y".into(), kind: Kind::R8, dir: Dir::Out, elem_len: 8, lower: vec![], shape: vec![],
    before: vec![], after: 2.0f64.to_le_bytes().to_vec() };
let mut file = encode_header();
file.extend(encode_call(&Call { name: "F".into(), number: 1, args: vec![a] }));
let mut r = CaseReader::new(&file[..]).unwrap();
let rep = replay(&mut r, &Tolerances::default(), |_| vec![("Y".to_string(), Data::Real(vec![2.0]))]).unwrap();
assert!(rep.equal());
```
Gives each call to the closure, takes its outputs by name, and compares them with the recorded values after the call. The report
has, for each argument: calls, largest absolute and relative difference with call number and subscript, and equal bits.
Errors: a bad case file (byte position and reason). Limits: one small summary is kept for each call; text has no tolerance.

**How it fits:** Create a [`CaseReader`](#case-reader) first, then supply the replacement routine as a [closure](https://en.wikipedia.org/wiki/Closure_(computer_programming)). Pass the report to [`reduce`](#reduce-extract) when you want a smaller selection of calls.

<a id="case-reader"></a>
Sources: `replay`: definition, docs/methods/capture.md#replay. <!-- bibliography -->

### `CaseReader::new`, `CaseReader::next_call`
```rust
use ricemath_fortranio::capture::*;
let file = encode_header();
let mut r = CaseReader::new(&file[..]).unwrap();
assert!(r.next_call().unwrap().is_none());
```
Read the header, then one call at a time; with the feature `std`, `IoSource` reads a file without loading it.
Errors: bad header, other byte order, bad call data. Limits: names 256 bytes, 4096 arguments, rank 3.

**How it fits:** Use these readers to recover calls from the [serialized](https://en.wikipedia.org/wiki/Serialization) case file. Pass a reader to [`replay`](#replay), or process calls individually with `next_call`; the [encoding helpers](#case-codec) write the corresponding file form.

<a id="reduce-extract"></a>
Sources: `CaseReader::new`: definition, docs/methods/capture.md#casereader-new; `CaseReader::next_call`: definition, docs/methods/capture.md#casereader-next_call. <!-- bibliography -->

### `reduce`, `extract`
```rust
use ricemath_fortranio::capture::*;
let rep = ReplayReport::default();
assert!(reduce(&rep, 3).is_empty());
```
`reduce` gives the numbers of the `n` calls with the largest differences and of the calls that hold the smallest and the largest value of each
input; `extract` writes a case file with these calls. Errors (`extract`): a bad case file.

**How it fits:** Call `reduce` after [`replay`](#replay), then give the selected call numbers and the original case file to `extract`. Replay the extracted file for a smaller [regression test](https://en.wikipedia.org/wiki/Regression_testing).

<a id="case-codec"></a>
Sources: `reduce`: definition, docs/methods/capture.md#reduce; `extract`: definition, docs/methods/capture.md#extract. <!-- bibliography -->

### `encode_header`, `encode_call`, `Data::to_bytes`, `Arg::before_data`, `Arg::after_data`
```rust
use ricemath_fortranio::capture::*;
assert_eq!(Data::Int(vec![1]).to_bytes(Kind::I4).unwrap(), vec![1, 0, 0, 0]);
```
Write a case file from Rust, and decode the bytes of an argument as numbers. Errors: data that does not fit its kind.

**How it fits:** Use these helpers for [serialization](https://en.wikipedia.org/wiki/Serialization) of recorded calls and conversion of argument bytes. Write the header before the calls, then open the result with [`CaseReader::new`](#case-reader) for [`replay`](#replay).
Sources: `encode_header`: definition, docs/methods/capture.md#encode_header; `encode_call`: definition, docs/methods/capture.md#encode_call; `Data::to_bytes`: definition, docs/methods/capture.md#data-to_bytes; `Arg::before_data`: definition, docs/methods/capture.md#arg-before_data; `Arg::after_data`: definition, docs/methods/capture.md#arg-after_data. <!-- bibliography -->

## NAMELIST groups (`ricemath_fortranio::namelist`)

<a id="namelist-parse"></a>

### `Namelist::parse`, `Namelist::parse_with`, `Namelist::select`
```rust
use ricemath_fortranio::namelist::Namelist;
let n = Namelist::parse("&Run a(2)=5, t=.true. /").unwrap();
assert_eq!(n.groups[0].name, "run");
```
Reads `&name ... /`, `$name ... $end` and `&name ... &end`; names have no case; `! comments`; repeat counts, null values, text in
quotes, logicals and complex values as in list-directed input. `parse_with` takes `ParseOptions { dialect: Dialect::Datcom }` for
DATCOM cards. `select` keeps the groups with one name. Errors: kind `BadFormat`, `Overflow`, `Limit` or `EndOfInput` with the byte
offset. Limits: 7 subscripts, 16 components, repeat count up to 1e9 (not expanded).

**How it fits:** Parse named [Fortran](https://en.wikipedia.org/wiki/Fortran) settings before using the [typed getters](#namelist-getters), [`Namelist::check`](#namelist-check) or [`Namelist::write`](#namelist-write). Use [`DatcomDeck::parse`](#datcom-deck) for a deck that also contains control cards.

<a id="namelist-getters"></a>
Sources: `Namelist::parse`: definition, docs/methods/namelist.md#namelist-functions; `Namelist::parse_with`: definition, docs/methods/namelist.md#namelist-functions; `Namelist::select`: definition, docs/methods/namelist.md#namelist-functions. <!-- bibliography -->

### `get_real`, `get_int`, `get_logical`, `get_text`, `get_complex`, `get_array`, `get_array_from`
```rust
use ricemath_fortranio::namelist::Namelist;
let n = Namelist::parse("&g x=1.5 m(:,2)=1,2 /").unwrap();
assert_eq!(n.get_real("x", 0.0).unwrap(), 1.5);
assert_eq!(n.get_array::<i64>("m", &[2, 2], 0).unwrap(), [0, 0, 1, 2]);
```
Typed values; the last assignment wins, a missing name gives the default. Arrays are column-major; `get_array_from` takes the lower
bounds. Errors: the type is wrong (`BadNumber`, `BadLogical`), or a subscript is out of range or there are too many values
(`Limit`), with the offset of the value. Limits: 2^24 elements.

**How it fits:** Use these getters after [`Namelist::parse`](#namelist-parse) to recover values and [arrays](https://en.wikipedia.org/wiki/Array_(data_structure)). Use [`Namelist::check`](#namelist-check) to report problems across a schema rather than retrieving one value at a time.

<a id="namelist-write"></a>

### `Namelist::write`
```rust
use ricemath_fortranio::namelist::{Form, Namelist, WriteOptions};
let n = Namelist::parse("&g j=1,1,1 /").unwrap();
let o = WriteOptions { form: Form::Gfortran, ..WriteOptions::default() };
assert_eq!(n.write(&o), "&G\n J= 3*1          ,\n /\n");
```
The plain form (the default) keeps the values as read and reads back to the same values; `Form::Gfortran` is the form of gfortran.
Errors: none. Limits: long lines are not broken.

**How it fits:** Call this writer after [`Namelist::parse`](#namelist-parse) to emit named [Fortran](https://en.wikipedia.org/wiki/Fortran) settings. Use [`write_list`](#write-list) for values without names, or [`DatcomDeck::write`](#datcom-deck) for a full deck.

<a id="namelist-check"></a>
Sources: `Namelist::write`: definition, docs/methods/namelist.md#namelist-functions. <!-- bibliography -->

### `Namelist::check`
```rust
use ricemath_fortranio::namelist::{Entry, Namelist, Schema, Type};
let e = Entry { name: "mach".into(), ty: Type::Real, shape: vec![], min: Some(0.0), max: Some(10.0), unit: String::new() };
let f = Namelist::parse("&g mahc=1 /").unwrap().check(&Schema { entries: vec![e] });
assert_eq!(f[0].nearest.as_deref(), Some("mach"));
```
Reports unknown names (with the nearest known name), wrong types, too many values and values outside of the limits in one list, with
line and column. Errors: none. Limits: edit distance against each entry.

**How it fits:** Call this check after [`Namelist::parse`](#namelist-parse) and before the [typed getters](#namelist-getters) when you want all schema findings together. Name suggestions use [edit distance](https://en.wikipedia.org/wiki/Edit_distance).
Sources: `Namelist::check`: definition, docs/methods/namelist.md#namelist-functions. <!-- bibliography -->

## DATCOM input and output (`ricemath_fortranio::datcom`, feature `datcom`)

<a id="datcom-deck"></a>

### `DatcomDeck::parse`, `DatcomDeck::write`, `DatcomDeck::resolved`, `DatcomDeck::check`
```rust
use ricemath_fortranio::datcom::DatcomDeck;
let d = DatcomDeck::parse(" $FLTCON NMACH=1.0, MACH(1)=0.6$\nCASEID A TEST\nNEXT CASE\n").unwrap();
assert_eq!(d.cases.len(), 1);
assert!(DatcomDeck::parse(&d.write()).unwrap() == d);
```
A deck is a list of cases. A case has namelist groups (`$FLTCON ... $`, read in the `Datcom` dialect of `namelist`) and control cards
(`CASEID`, `SAVE`, `DIM`, `DERIV`, `DUMP`, `BUILD`, `PLOT`, `NEXT CASE`, `TRIM`, `PART`, `DAMP`, NACA cards). `write` starts a group in
column 2 and keeps each line to 80 columns. `resolved(i)` gives the groups in force for case `i` (`SAVE` keeps them for the next case).
`check` gives all problems with the card number: unknown names, arrays over the limit of namelist.pdf, counts that do not agree (`NMACH`
and `MACH`, `NALPHA` and `ALSCHD`, `NX` and `X`), a case with no `$FLTCON` or no `$SYNTHS`, and whole numbers with no point.
Errors of `parse`: kind `Mismatch` (unknown card, group that does not end) or `Limit` (over 16 MiB); the position is the line number.
Limits: the groups `WGPLNF`, `WGSCHR`, `HTPLNF`, `HTSCHR`, `VTPLNF`, `VTSCHR` are not in namelist.pdf, so their names are not checked.
Numbers are kept as text, so a deck is written as it was read.
Sources: definition, docs/methods/datcom.md#datcom-functions.

**How it fits:** For [USAF Digital DATCOM](https://en.wikipedia.org/wiki/USAF_Digital_DATCOM), parse the deck before checking, resolving or writing its cases. Use [`Namelist::parse_with`](#namelist-parse) for a group alone, and [`DatcomOutput::parse`](#datcom-output) for result tables.

<a id="datcom-output"></a>
Sources: `DatcomDeck::parse`: definition, docs/methods/datcom.md#datcom-functions; `DatcomDeck::write`: definition, docs/methods/datcom.md#datcom-functions; `DatcomDeck::resolved`: definition, docs/methods/datcom.md#datcom-functions; `DatcomDeck::check`: definition, docs/methods/datcom.md#datcom-functions. <!-- bibliography -->

### `DatcomOutput::parse`, `DatcomOutput::case_titles`, `DatcomOutput::to_csv`, `DatcomOutput::to_json`
```rust
use ricemath_fortranio::datcom::{Cell, DatcomOutput};
let o = DatcomOutput::parse("1   AUTOMATED STABILITY AND CONTROL METHODS\n  X\n  Y\n  Z\n0 ALPHA     CD\n0\n    1.0    0.5\n    NDM    0.5\n").unwrap();
assert_eq!(o.pages[0].tables[0].rows[1][0], Cell::Ndm);
```
Reads the printer text: a page for each `1` in column 1 (or title line), with the title lines, the flight condition and reference
dimensions with units, and the tables by column name (`ALPHA`, `CD`, `CL`, `CM`, `CN`, `CA`, `XCP`, `CLA`, `CMA`, `CYB`, `CNB`, `CLB`, the
control and hypersonic flap tables). A cell is `Cell::Num`, `Ndm`, `Na`, `Stars`, `Blank` (no value), `Same` (a derivative column
that is blank under a printed value: the derivative of the row above) or `Text`; never a 0 that the text did not have. Pages that the
reader does not know (the echo of the cards, the `BD(` and `IOM(` dumps) are in `unknown` with their first and last line.
`to_csv` and `to_json` write the tables. Errors: kind `Limit` for more than 2 million lines; other text never fails. No aerodynamics is
calculated. Sources: definition, docs/methods/datcom.md#datcom-functions.

**How it fits:** Parse [USAF Digital DATCOM](https://en.wikipedia.org/wiki/USAF_Digital_DATCOM) result text before selecting titles or exporting tables to CSV or JSON. Use [`DatcomDeck::parse`](#datcom-deck) for input cards, or [`compare_text`](#compare-text) for numerical comparisons of result text.
Sources: `DatcomOutput::parse`: definition, docs/methods/datcom.md#datcom-functions; `DatcomOutput::case_titles`: definition, docs/methods/datcom.md#datcom-functions; `DatcomOutput::to_csv`: definition, docs/methods/datcom.md#datcom-functions; `DatcomOutput::to_json`: definition, docs/methods/datcom.md#datcom-functions. <!-- bibliography -->

## Small helpers

These functions are short. Each has an example in its documentation comment that the tests run. None of them can panic.

| Function | What it does | Limits and errors |
|---|---|---|
| `trim(text)` | Removes the blanks at the end of the text, as Fortran `TRIM`. | None. |
| `fixed::expand_tabs(line)` | Replaces each tab by blanks up to the next tab stop (columns 9, 17, 25, ...). | None. |
| `number::parse_real_field_f32(text, w, d, k, blanks)` | Same as `parse_real_field`, rounded to `f32`. | Error `BadNumber`. |
| `Value::as_ref()`, `ValueRef::to_value()` | Change between an owned value and a borrowed value. | None. |
| `compare::Report::difference_count()` | Number of differences of all kinds in a report. | None. |
| `unformatted::DirectFile::record_bytes()` | Bytes in one record (`record_length` times `unit_bytes`). | `None` when the product does not fit in `usize`. |
| `unformatted::DirectFile::record_count(file_len)` | Whole records in a file of `file_len` bytes. | `0` when the record length is zero. |
| `unformatted::DirectFile::read_from(reader, n)` | Reads record `n` from a reader that can seek (feature `std`). | Same errors as `DirectFile::record`. |
| `unformatted::RecordWriter::flush_to(writer)` | Writes the finished records to a `std::io::Write` (feature `std`). | The error of the writer. |
| `unformatted::RecordReader::remaining()`, `for_record(n)` | Bytes not yet read; set the record number that errors report. | None. |
| `unformatted::RecordReader::read_fields(specs, max)` | Reads the values of a layout, at most `max` values. | Errors with the record number and byte position. |
| `unformatted::RecordEncoder::put_complex(re, im)` | Writes a complex number as two reals. | None. |
| `unformatted::RecordEncoder::put_logical(kind, v)` | Writes a logical of kind 1, 2, 4 or 8. | Error for another kind. |
| `unformatted::RecordEncoder::put_text(text, width)` | Writes text cut or padded with blanks to `width` bytes. | None. |

**How it fits:** These helpers support the larger [input and output](https://en.wikipedia.org/wiki/Input/output) calls. Use the binary helpers with [`Records::new`](#records-new) and [`RecordReader`](#record-codec), or inspect a report after [`compare_text`](#compare-text).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
