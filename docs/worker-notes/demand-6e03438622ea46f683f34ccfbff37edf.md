Plan: read AGENTS/PLAN, add src/capture.rs, fortran-capture/rm_capture.f90, spec, example, tests. Commit often.
- 2026-12-25T23:13:06Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-6e03438622ea46f683f34ccfbff37edf.md.
t1: writing src/capture.rs (reader/writer/replay/reduce); next fortran module, tests, example, docs
t2: capture.rs compiles; rm_capture.f90 generated (gen in /tmp, compiles -std=f2003). next: example (examples/replay), oracle tests/oracle/capture.f90, tests, docs, gate
t3: example, oracle, tests/capture.rs pass. next: docs/spec/bibliography/PLAN/CHANGELOG, run gate
- 2026-12-25T23:19:39Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, PLAN.md, PROVENANCE.md, README.md, docs/bibliography/functions.toml, docs/expansion/capture.md, docs/methods/capture.md, docs/pages/bibliography.md, docs/pages/functions.md, docs/pages/port-a-routine.md, docs/worker-notes/demand-6e03438622ea46f683f34ccfbff37edf.md.
t4: gate green; done except rm_capture.h (left out, named in docs/expansion/capture.md)
