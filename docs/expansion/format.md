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
