# Read fixed-width records

Use `read_formatted` when a Fortran FORMAT describes the columns.
Give each input line as a separate record.
Give the type of each result.

## Rust

The example reads two times in seconds.
A field without a decimal point uses the FORMAT's decimal places.

```rust
use ricemath_fortranio::format::{Format, read::read_formatted};
use ricemath_fortranio::value::{Kind, Value};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let format = Format::parse("(F6.2/F5.0)")?;
    let values = read_formatted(&format, &["1234", "12+3"], &[Kind::Real8, Kind::Real8])?;
    for value in values {
        if let Value::Real8(seconds) = value {
            println!("{seconds}");
        }
    }
    Ok(())
}
```

## Python

```python
import pyrmathfortranio as fio

for seconds in fio.read_formatted("(F6.2/F5.0)", ["1234", "12+3"], ["r8", "r8"]):
    print(f"{seconds:g}")
```

Both examples print seconds:

```text
12.34
12000
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `format` | none | [Supported input descriptors](../../spec/format.md#reading-read_formatted); positive input widths | A zero width gives `Unsupported` |
| `records` | characters | One string per line; short fields are padded by default | Missing records give `EndOfInput` |
| `kinds` | caller's units | Types that match the descriptors | A mismatch gives an error |

## Errors

Use the error's reason to find the record, column, and descriptor.
The position is the column offset counted from zero.
Fix the field or the FORMAT before retrying.
Python raises `FortranioError` with position and reason.
Use `read_formatted_with` and `ReadOptions { pad: false }` to reject short fields.

## Pitfalls

Units come from the file's description.
`F6.2` supplies decimal places when the field has no point.
Blank fields become zero under the numeric input rules.
`BZ` makes embedded blanks zeros; `BN` ignores them.
A scale factor divides only when there is no exponent.
Use `Kind::Real4` and Python kind `r4` for `f32` results.

## Related

[Functions](../pages/functions.md#format) · [Number rules](../../spec/number.md) · [Write formatted records](write-formatted-records.md) · [Python setup](../../python/README.md) · [Guide index](index.md)
