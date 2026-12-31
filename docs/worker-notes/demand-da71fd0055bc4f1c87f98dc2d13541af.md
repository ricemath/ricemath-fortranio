# FORTRANIO-NUMBER-TYPES worker notes
- Plan: add exact input types (ExactNumber, Fraction re-export) from the task text, using vendored num-core.
- Found: src/number.rs already exists (Fortran number reading, public). Task text wants that path; overwriting would break public API, so I keep it and use a new module file.
- Found: eslint missing, so tools/gate.sh cannot reach GATE GREEN here; report it.
- Added src/exact_number.rs (not number.rs), Cargo patch, gate package --config. Lint ok. Next: full cargo tests.
