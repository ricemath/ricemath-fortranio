# Worker notes: FORTRANIO-PYTHON-PACKAGE

Plan:
1. Inspect repository layout, Rust public API (`src/`), C API (`capi/`), fixtures (`tests/fixtures/`), and `tools/gate.sh`.
2. Build `python/` package `pyrmathfortranio` wrapping `capi/` via `ctypes`, with full coverage of Rust public functions, `read_unformatted`, `Namelist`, `compare_files`, CLI `python -m pyrmathfortranio compare`, error hierarchy (`ValueError`/`OverflowError` with `kind`, `name`, `reason`), type hints, docstrings, `py.typed`, `pyproject.toml`, and `python/README.md`.
3. Add comprehensive tests (API coverage, fixture replay, error fields, 4-thread concurrency, high-level helpers & CLI), integrate into `tools/gate.sh`, update `README.md`/`CHANGELOG.md` as appropriate, and verify `tools/gate.sh` ends with `GATE GREEN`.
- 2026-12-26T00:56:26Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .zenodo.json, CHANGELOG.md, README.md, docs/pages/examples.md, docs/pages/functions.md, docs/validation-report.json, docs/worker-notes/demand-7b79e8cc151f4d1087bf3f7ea8e42df8.md, tests/pages.rs, tools/check_release.py, tools/gate.sh, tools/validation_report.py.
- Explored src/ (29 top-level pub fn), capi/ (cdylib already configured in capi/Cargo.toml), tests/data/ fixtures, and tools/gate.sh. Starting python/ package implementation.
- 2026-12-26T00:58:31Z launcher: no commit for 61 s; 275 s elapsed. Files changed so far: .zenodo.json, CHANGELOG.md, README.md, docs/pages/examples.md, docs/pages/functions.md, docs/validation-report.json, docs/worker-notes/demand-7b79e8cc151f4d1087bf3f7ea8e42df8.md, python/pyproject.toml, python/pyrmathfortranio/_lib.py, python/pyrmathfortranio/py.typed, tests/pages.rs, tools/check_release.py.
- Created python/ package (pyproject.toml, py.typed, _lib.py, _core.py, _high.py, __init__.py, __main__.py, README.md) and 5 test modules (coverage, replay, errors, threads, highlevel). Building capi and running focused tests + ruff.
