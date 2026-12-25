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
