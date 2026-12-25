# list and read: signatures

```rust
// src/list.rs
pub struct ListOptions { pub decimal_comma: bool }
pub fn read_list(text: &str, kinds: &[Kind], out: &mut [Value]) -> Result<Vec<bool>, Error>;
pub fn read_list_with(text: &str, kinds: &[Kind], out: &mut [Value], options: &ListOptions) -> Result<Vec<bool>, Error>;
pub fn write_list(values: &[ValueRef<'_>], line_length: usize) -> Vec<String>;
// src/format/read.rs
pub struct ReadOptions { pub pad: bool }
pub fn read_formatted(format: &Format, records: &[&str], kinds: &[Kind], out: &mut Vec<Value>) -> Result<(), Error>;
pub fn read_formatted_with(format: &Format, records: &[&str], kinds: &[Kind], out: &mut Vec<Value>, options: &ReadOptions) -> Result<(), Error>;
// src/fixed.rs
pub fn fixed_columns(line: &str, widths: &[usize], tabs: bool) -> Vec<String>;
pub fn expand_tabs(line: &str) -> String;
```

`value::Kind` and `ErrorKind::EndOfInput` are new.

Not done in this task: a wrapped output that gfortran would write (gfortran does not wrap); `G0` input; text in a
format for input (error `Unsupported`); rounding modes on input (no effect); tests of list-directed input with
`T`/`TL`-like effects (none exist); a comparison of `read_formatted` with an oracle program (the cases are in
`tests/format_read.rs`, written from the standard text and from `number` oracle data).
