# Write formatted records

Use `Format::parse` and `write_formatted` to write columns with a Fortran FORMAT.
The result is a list of records.
Each record is a string without a line ending.

## Rust

The example writes a count without a unit and a time in seconds.

```rust
use ricemath_fortranio::format::{Format, write::write_formatted};
use ricemath_fortranio::value::ValueRef;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let format = Format::parse("(I3,F7.2)")?;
    let records = write_formatted(&format, &[ValueRef::Int(5), ValueRef::Real8(0.5)])?;
    for record in records {
        println!("{record}");
    }
    Ok(())
}
```

## Python

```python
import pyrmathfortranio as fio

for record in fio.write_formatted("(I3,F7.2)", [5, 0.5], ["i4", "r8"]):
    print(record)
```

Both examples print the count and seconds:

```text
  5   0.50
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| FORMAT text | none | [Supported descriptors](../../spec/format.md); each number at most 100000; at most 8 nested groups | Parse error with position |
| `values` | caller's units | Types that match the descriptors | A type error |
| Field width | characters | A result must fit in its field | Asterisks replace a number that does not fit |

## Errors

Fix the FORMAT at the byte position reported by the parser.
Match integer and real values to their descriptors.
`EX` parses but writing it gives `Unsupported`.
A work limit gives `Limit`; split a large write into smaller calls.
Python reports rejected inputs with `FortranioError`.

## Pitfalls

No unit conversion occurs.
Widths include signs and decimal points.
Asterisks are output data, not a returned error.
Negative zero keeps its sign.
Use `ValueRef::Real4` and Python kind `r4` for `f32` data.
More values can make the FORMAT start again on a new record.
See [the writing rules](../../spec/format.md#format-rules-of-writing-srcformatwriters) for rounding.

## Related

[Functions](../pages/functions.md#formatparse) · [Read fixed-width records](read-fixed-width-records.md) · [Python setup](../../python/README.md) · [Guide index](index.md)
