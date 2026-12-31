# Read Fortran numbers

Use `parse_real_free` to read a number with a Fortran exponent.
It accepts `D`, `Q`, and an exponent sign without a letter.
The call returns a number without a unit.
Keep the unit from the file's description.

## Rust

The example reads a time in seconds.

```rust
use ricemath_fortranio::number::parse_real_free;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let seconds = parse_real_free("1.5-3")?;
    println!("{seconds:.4}");
    Ok(())
}
```

## Python

Install [the Python package](../../python/README.md) before running this call.

```python
import pyrmathfortranio as fio

seconds = fio.parse_real_free("1.5-3")
print(f"{seconds:.4f}")
```

Both examples print seconds:

```text
0.0015
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `text` | none; seconds here | A real token in [the number rules](../../spec/number.md) | Bad text gives `BadNumber`; overflow gives infinity; underflow may give zero |

## Errors

Rust errors give a kind, a byte position, and a reason.
Fix the token at that position.
Python raises `FortranioError` for bad text.
Check that a result is finite when the file requires a finite number.

## Pitfalls

This call does not convert units.
Leading and trailing blanks are ignored.
`inf` and `nan` are accepted values.
Use `parse_real_free_f32` for a single rounding to `f32`.
Parsing to `f64` and then casting can round twice.
A blank fixed-width field follows different rules.

## Related

[Functions](../pages/functions.md#parse_real_free) · [Read fixed-width records](read-fixed-width-records.md) · [Guide index](index.md)
