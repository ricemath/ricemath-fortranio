Plan: new workspace member excel-xll/ (cdylib+rlib) with own XLOPER12 ABI structs, registers RM.FORTRANIO.* via MdCallBack12.
Functions call the capi exports (and root crate for fixed_columns); errors -> #VALUE!/#NUM!, catch_unwind, LAST_ERROR text function.
Tests: native harness replays tests/data fixtures through the exported functions; registration table test; coverage test vs README.
Gate: add xll build/test + x86_64-pc-windows-gnu build; README.md user page.
- code written (abi, funcs, lib) builds; next: tests (replay, registration, coverage), README, gate.sh, docs; then run gate
- tests+README+gate edits done; running gate
- 2026-12-26T00:43:56Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: Cargo.lock, Cargo.toml, docs/worker-notes/demand-8f87facddb3b449aac9774d29f13b62a.md, excel-xll/Cargo.toml, excel-xll/README.md, excel-xll/src/abi.rs, excel-xll/src/funcs.rs, excel-xll/src/lib.rs, excel-xll/tests/coverage.rs, excel-xll/tests/replay.rs, tools/gate.sh.
- gate green; CHANGELOG/README/PLAN updated; done
