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
