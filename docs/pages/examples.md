# Examples

Three worked examples. The test `tests/pages.rs` runs each one and compares its output with the text on this page.

## 1. Read a number as Fortran reads it

```rust
use ricemath_fortranio::number::parse_real_free;
let x = parse_real_free("1.5-3").unwrap();
println!("{x}");
```

Output:

```text
0.0015
```

## 2. Write a record with a FORMAT

```rust
use ricemath_fortranio::format::{write::write_formatted, Format};
use ricemath_fortranio::value::ValueRef;
let f = Format::parse("(I3,F7.2)").unwrap();
let records = write_formatted(&f, &[ValueRef::Int(5), ValueRef::Real8(0.5)]).unwrap();
println!("{}", records[0]);
```

Output:

```text
  5   0.50
```

## 3. Write and read an unformatted record

```rust
use ricemath_fortranio::unformatted::{parse_layout, Endian, RecordEncoder, RecordReader};
let mut e = RecordEncoder::new(Endian::Little);
e.put_text("ab", 2);
let specs = parse_layout("2*a1").unwrap();
let mut r = RecordReader::new(e.as_bytes(), Endian::Little);
for v in r.read_fields(&specs, 10).unwrap() {
    println!("{v:?}");
}
```

Output:

```text
Text("a")
Text("b")
```
