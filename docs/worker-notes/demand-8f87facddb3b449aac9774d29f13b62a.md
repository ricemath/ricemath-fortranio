Plan: new workspace member excel-xll/ (cdylib+rlib) with own XLOPER12 ABI structs, registers RM.FORTRANIO.* via MdCallBack12.
Functions call the capi exports (and root crate for fixed_columns); errors -> #VALUE!/#NUM!, catch_unwind, LAST_ERROR text function.
Tests: native harness replays tests/data fixtures through the exported functions; registration table test; coverage test vs README.
Gate: add xll build/test + x86_64-pc-windows-gnu build; README.md user page.
- code written (abi, funcs, lib) builds; next: tests (replay, registration, coverage), README, gate.sh, docs; then run gate
- tests+README+gate edits done; running gate
