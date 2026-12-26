# Functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

## Reading numbers (`ricemath_fortranio::number`)

### `parse_real_free`
```rust
let x = ricemath_fortranio::number::parse_real_free("1.5-3").unwrap(); // 0.0015
```
Reads `1.5`, `.5`, `5.`, `1E3`, `1D3`, `1.5Q2`, `1.5+3`, `inf`, `nan`. Errors: kind `BadNumber`, position of the first bad
byte. Limits: too large gives infinity; any length. `parse_real_free_f32` rounds to `f32`.
Sources: `parse_real_free`: algorithm, docs/methods/number.md#parse_real_free. <!-- bibliography -->

### `parse_real_field`
```rust
use ricemath_fortranio::number::{parse_real_field, Blanks};
let x = parse_real_field("  1234", 6, 2, 0, Blanks::Null).unwrap(); // 12.34
```
Rules of F, E, D, G input: no point means the last `d` digits are the fraction; `BZ` (`Blanks::Zero`) reads blanks as zeros;
the scale factor applies only without an exponent. Errors: `BadNumber`.
Sources: `parse_real_field`: algorithm, docs/methods/number.md#parse_real_field. <!-- bibliography -->

### `parse_int_field`, `parse_radix_field`, `parse_logical_field`
```rust
use ricemath_fortranio::number::*;
assert_eq!(parse_int_field(" -12", 4, Blanks::Null).unwrap(), -12);
assert_eq!(parse_radix_field("ff", 2, 16, Blanks::Null).unwrap(), 255);
assert_eq!(parse_logical_field(".false.", 7), Ok(false));
```
Errors: `BadNumber`, `Overflow` (integer above `i64`, radix above 64 bits), `BadLogical`.
Sources: `parse_int_field`: algorithm, docs/methods/number.md#parse_int_field; `parse_radix_field`: algorithm, docs/methods/number.md#parse_radix_field; `parse_logical_field`: algorithm, docs/methods/number.md#parse_logical_field. <!-- bibliography -->

## Writing digits

### `digits_fixed`, `digits_exp`
```rust
use ricemath_fortranio::number::{digits_fixed, digits_exp};
assert_eq!(digits_fixed(0.25, 1), "0.2");           // a tie goes to the even digit
assert_eq!(digits_exp(12345.0, 3), ("123".into(), 4));
```
Exact digits from the binary value. Not a number or infinity: empty result. Work grows with `d`, `n` and the size of `x`.
Sources: `digits_fixed`: derived, docs/methods/number.md#digits_fixed; `digits_exp`: derived, docs/methods/number.md#digits_exp. <!-- bibliography -->

## FORMAT (`ricemath_fortranio::format`)

### `Format::parse`
```rust
let f = ricemath_fortranio::format::Format::parse("(I5,2(F8.3,1X),A)").unwrap();
assert_eq!(f.to_string(), "(I5,2(F8.3,1X),A)");
```
Errors: `BadFormat` with position and the missing part; `Limit` for more than 8 nested groups or a number above 100000.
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
Sources: `write_formatted`: algorithm, docs/methods/format.md#write_formatted; `write_formatted_to`: same-as. <!-- bibliography -->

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
Sources: `Records::new`: definition, docs/methods/unformatted.md#records-accessors. <!-- bibliography -->

### `detect_layout`
```rust
use ricemath_fortranio::unformatted::*;
let data = [2, 0, 0, 0, 7, 8, 2, 0, 0, 0];
assert!(matches!(detect_layout(&data, 10), Detection::One(_)));
```
Tries the 4 layouts on the first bytes; a layout fits when each marker fits in the file and each second marker
agrees. Answers `One`, `Several` (for example a file of empty records) or `NoMatch`. Limit: only the bytes given are checked.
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
Sources: `parse_layout`: definition, docs/methods/unformatted.md#parse_layout. <!-- bibliography -->

## Reading with a FORMAT, and list-directed input and output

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
Sources: `write_list` is a source gap: no entry yet; the part of the register for this module is not written. <!-- bibliography -->

### `fixed_columns`
```rust
use ricemath_fortranio::fixed::fixed_columns;
assert_eq!(fixed_columns("  12  3.5abc", &[4, 2, 3], false), ["  12", "  ", "3.5"]);
```
Cuts a card image into fields; `true` as third argument expands tabs to stops of 8. No errors; short lines give empty fields.
Sources: `fixed_columns` is a source gap: no entry yet; the part of the register for this module is not written. <!-- bibliography -->

## Comparing outputs (`ricemath_fortranio::compare`)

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
Sources: `compare_text`: definition, docs/methods/compare.md#compare_text. <!-- bibliography -->

### `compare_arrays`, `compare_arrays_f32`
```rust
use ricemath_fortranio::compare::{compare_arrays, Options};
let r = compare_arrays(&[1.0, 2.0], &[1.0, 2.0], &[2], &Options::default()).unwrap();
assert!(r.equal);
```
The same report for arrays; subscripts from 1, column-major; differences also in units in the last place. Errors: `Mismatch`
(length and shape do not agree), `Limit` (shape too large).
Sources: `compare_arrays`: definition, docs/methods/compare.md#compare_arrays; `compare_arrays_f32`: same-as. <!-- bibliography -->

### `Rules::parse`
```rust
let rules = ricemath_fortranio::compare::Rules::parse("ignore line Date:*\n").unwrap();
```
Reads the rules file. Errors: `Mismatch`, `BadNumber`, with the position of the bad line.
Sources: `Rules::parse`: definition, docs/methods/compare.md#rules-parse. <!-- bibliography -->

## Recorded calls (`ricemath_fortranio::capture`)

The file form is in spec/rmcase.md; the Fortran module that writes it is fortran-capture/rm_capture.f90.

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
Sources: `CaseReader::new`: definition, docs/methods/capture.md#casereader-new; `CaseReader::next_call`: definition, docs/methods/capture.md#casereader-next_call. <!-- bibliography -->

### `reduce`, `extract`
```rust
use ricemath_fortranio::capture::*;
let rep = ReplayReport::default();
assert!(reduce(&rep, 3).is_empty());
```
`reduce` gives the numbers of the `n` calls with the largest differences and of the calls that hold the smallest and the largest value of each
input; `extract` writes a case file with these calls. Errors (`extract`): a bad case file.
Sources: `reduce`: definition, docs/methods/capture.md#reduce; `extract`: definition, docs/methods/capture.md#extract. <!-- bibliography -->

### `encode_header`, `encode_call`, `Data::to_bytes`, `Arg::before_data`, `Arg::after_data`
```rust
use ricemath_fortranio::capture::*;
assert_eq!(Data::Int(vec![1]).to_bytes(Kind::I4).unwrap(), vec![1, 0, 0, 0]);
```
Write a case file from Rust, and decode the bytes of an argument as numbers. Errors: data that does not fit its kind.
Sources: `encode_header`: definition, docs/methods/capture.md#encode_header; `encode_call`: definition, docs/methods/capture.md#encode_call; `Data::to_bytes`: definition, docs/methods/capture.md#data-to_bytes; `Arg::before_data`: definition, docs/methods/capture.md#arg-before_data; `Arg::after_data`: definition, docs/methods/capture.md#arg-after_data. <!-- bibliography -->

## NAMELIST groups (`ricemath_fortranio::namelist`)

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

### `Namelist::write`
```rust
use ricemath_fortranio::namelist::{Form, Namelist, WriteOptions};
let n = Namelist::parse("&g j=1,1,1 /").unwrap();
let o = WriteOptions { form: Form::Gfortran, ..WriteOptions::default() };
assert_eq!(n.write(&o), "&G\n J= 3*1          ,\n /\n");
```
The plain form (the default) keeps the values as read and reads back to the same values; `Form::Gfortran` is the form of gfortran.
Errors: none. Limits: long lines are not broken.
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
Sources: `Namelist::check`: definition, docs/methods/namelist.md#namelist-functions. <!-- bibliography -->

## DATCOM input and output (`ricemath_fortranio::datcom`, feature `datcom`)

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
