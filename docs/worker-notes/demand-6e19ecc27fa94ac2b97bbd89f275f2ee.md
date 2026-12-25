# Worker notes
- Plan: value.rs (Value, Error), number.rs (readers + exact digits with own big ints), format/parse.rs (Format::parse + Display), gfortran oracle numread.f90 + data, tests, docs.
- Reason: tie-to-even digits need exact arithmetic; core::fmt is only used in tests as a cross-check.
- oracle numread.f90 written, data generated; adding Rust tests next; gfortran reads '.' and '+' as 0 and radix accepts sign
- number tests pass vs gfortran data; next: format parser tests, check_oracle.sh, docs
- gate green; final commit done
