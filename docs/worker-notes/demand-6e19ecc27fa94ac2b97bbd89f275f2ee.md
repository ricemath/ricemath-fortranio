# Worker notes
- Plan: value.rs (Value, Error), number.rs (readers + exact digits with own big ints), format/parse.rs (Format::parse + Display), gfortran oracle numread.f90 + data, tests, docs.
- Reason: tie-to-even digits need exact arithmetic; core::fmt is only used in tests as a cross-check.
