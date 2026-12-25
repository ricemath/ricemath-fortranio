# format: signatures (src/format/parse.rs)

```rust
pub struct Format { pub items: Vec<Node> }
pub struct Node { pub repeat: u32, pub item: Item }
pub enum Item { Int, Real, G0, Logical, Char, Text, X, T, TL, TR, Slash, Colon, Sign, Scale, Blank, Decimal,
                Round, Group, Unlimited }
impl Format { pub fn parse(text: &str) -> Result<Format, Error>; }   // and Display: the normal form
pub const MAX_NUMBER: u32 = 100_000;
pub const MAX_DEPTH: usize = 8;
```

Also in `src/value.rs`: `Value`, `ValueRef`, `Error { kind, position, reason }`, `ErrorKind`.

Not done in this task: writing and reading records with a Format (tasks FORTRANIO-FORMATTED-WRITE-RS and
FORTRANIO-FORMATTED-READ-AND-LIST-DIRECTED-RS); a check of the parser against gfortran's own acceptance of each format.

# format: writing (src/format/write.rs)

```rust
pub fn write_formatted(format: &Format, values: &[ValueRef<'_>]) -> Result<Vec<String>, Error>;
pub fn write_formatted_to(format: &Format, values: &[ValueRef<'_>], out: &mut impl core::fmt::Write) -> Result<(), Error>;
pub const MAX_WORK: usize = 20_000_000;
```

`ValueRef::Int4(i32)` and `Value::Int4` are new; `ErrorKind` has `Mismatch`, `NoData`, `Unsupported`.

Not done in this task: `EX`; `BN`/`BZ` and `DP`/`DC` read effects (reading is another task); the G choice for the
case 9.9995 with `G12.4E3` (gfortran writes `10.00`, the same rule as for `Ew.d` in `G` without `Ee` is used here, but
that one value with `Ee` was not compared); directed rounding in E, EN, ES for values with more than 20 digits below
the last digit; A with an integer or a logical value (gfortran writes the bytes); L with text.
