Plan: add capi/ crate (single lib.rs, catch_unwind guard, status+detail), exports for numbers, format, list, unformatted, compare, replay report.
Then tools/gen_capi.py header generator, capi/tests (rust fixture replay + 4 threads + coverage), smoke.c, docs/c-api.md, gate additions.
Namelist not in crate: not exported (no module). DATCOM: feature absent.
capi/src/lib.rs written; building. next: gen_capi.py, tests, smoke.c, docs, gate
