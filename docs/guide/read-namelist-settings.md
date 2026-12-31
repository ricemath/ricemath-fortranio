# Read NAMELIST settings

Use `Namelist::parse` to read named settings from a Fortran group.
Then get each setting with its intended type.
Names are kept in lower case.

## Rust

The example reads a time step in seconds.
The default is zero seconds when the setting is absent.

```rust
use ricemath_fortranio::namelist::Namelist;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Namelist::parse("&sim dt=1.5-3 /")?;
    let seconds = settings.get_real("dt", 0.0)?;
    println!("{seconds:.4}");
    Ok(())
}
```

## Python

```python
import pyrmathfortranio as fio

settings = fio.Namelist.parse("&sim dt=1.5-3 /")
seconds = settings.get("dt", 0.0)
print(f"{seconds:.4f}")
```

Both examples print seconds:

```text
0.0015
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `text` | none | [NAMELIST syntax](../../spec/namelist.md); group and assignments | A syntax error gives position and reason |
| `name` | none | A setting name such as `dt` | An absent value uses the default in this example |
| `default` | seconds here | The type requested by the getter | A present value of the wrong type gives an error |

## Errors

Fix malformed text at the error's position.
Use a getter that matches the setting's type.
Python raises `FortranioError` for rejected Fortran input.
Use `Namelist::check` with a schema to find unknown names and values outside your limits.
A parsed group alone does not validate physical limits or units.

## Pitfalls

The parser does not convert units.
A later assignment replaces an earlier value.
A null value keeps the earlier value.
Arrays use column-major order.
Rust `get_real` returns `f64`; round deliberately if the application needs `f32`.
Python numbers here are binary64 floats.
Quoted text can contain separators.

## Related

[Functions](../pages/functions.md#namelistparse-namelistparse_with-namelistselect) · [Read Fortran numbers](read-fortran-numbers.md) · [Python setup](../../python/README.md) · [Guide index](index.md)
