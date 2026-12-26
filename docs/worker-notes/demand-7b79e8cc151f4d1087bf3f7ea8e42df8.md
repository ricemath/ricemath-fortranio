# Worker notes: FORTRANIO-PYTHON-PACKAGE

Plan:
1. Inspect repository layout, Rust public API (`src/`), C API (`capi/`), fixtures (`tests/fixtures/`), and `tools/gate.sh`.
2. Build `python/` package `pyrmathfortranio` wrapping `capi/` via `ctypes`, with full coverage of Rust public functions, `read_unformatted`, `Namelist`, `compare_files`, CLI `python -m pyrmathfortranio compare`, error hierarchy (`ValueError`/`OverflowError` with `kind`, `name`, `reason`), type hints, docstrings, `py.typed`, `pyproject.toml`, and `python/README.md`.
3. Add comprehensive tests (API coverage, fixture replay, error fields, 4-thread concurrency, high-level helpers & CLI), integrate into `tools/gate.sh`, update `README.md`/`CHANGELOG.md` as appropriate, and verify `tools/gate.sh` ends with `GATE GREEN`.
