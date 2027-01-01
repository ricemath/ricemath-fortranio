# Task guides

Choose a guide for the file you need to read or write.
Examples show Rust and Python calls with the same result.
The library keeps the units given by your file.

- [Read Fortran numbers](read-fortran-numbers.md): read D exponents and exponents without a letter.
- [Read fixed-width records](read-fixed-width-records.md): read columns with a FORMAT.
- [Write formatted records](write-formatted-records.md): write aligned columns with a FORMAT.
- [Read NAMELIST settings](read-namelist-settings.md): read named settings and choose their types.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): this library has no call with an uncertainty; the plain call is unchanged.

## Which function do I need?

| Question or other name | Function | Guide |
| --- | --- | --- |
| How do I read a D exponent or a number such as `1.5-3`? | `parse_real_free` | [Read Fortran numbers](read-fortran-numbers.md) |
| How do I read fixed columns, an F field, or an implied decimal point? | `Format::parse`, `read_formatted` | [Read fixed-width records](read-fixed-width-records.md) |
| How do I write a formatted record or align numeric columns? | `Format::parse`, `write_formatted` | [Write formatted records](write-formatted-records.md) |
| How do I read an input deck with `&GROUP` settings? | `Namelist::parse`, `get_real` | [Read NAMELIST settings](read-namelist-settings.md) |

For binary records, comparison, and other calls, see the [function list](../pages/functions.md).
To replace an old routine, see [Replace old Fortran](../replace-old-fortran.md).
