# Numbers with an uncertainty

Use `parse_real_free` to read a number. This library has no call that takes an uncertainty.
The plain call is the only call, and it is unchanged.

## Without uncertainty nothing changes

An uncertainty is a `std_dev`: one standard deviation, the size of the error that a measured number may have.
A `std_dev` of 0 means an exact number. This library reads and writes numbers and computes nothing else, so it measures nothing.
It has no `_u` form, no array of standard deviations, no warning and no first-order method.
Read a number with this library, then keep its `std_dev` in your own code.
The example reads a time in seconds. The result is the same with or without a `std_dev`.

```rust
use ricemath_fortranio::number::parse_real_free;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let seconds = parse_real_free("1.5-3")?;
    println!("{seconds:.4}");
    Ok(())
}
```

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
| `text` | none; seconds here | A real token in [the number rules](../../spec/number.md) | Bad text gives `BadNumber` |

There is no `std_dev` input. The library keeps no exact or measured setting.

## Errors

A bad token gives an error with a kind, a byte position and a reason.
No function gives a warning or an unavailable result for an uncertainty.

## Pitfalls

- Do not look for a `_u` call or an array of standard deviations: none exists.
- Text that has a value and its uncertainty, such as `1.5(2)`, is not one number. Split it before you read it.
- Inputs that depend on each other need a tool that measures; this library does not.

## Related

- [Read Fortran numbers](read-fortran-numbers.md)
- [Function list](../pages/functions.md)
