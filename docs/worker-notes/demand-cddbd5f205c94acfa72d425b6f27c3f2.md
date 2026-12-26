Plan: port number + FORMAT parse/write to Ada (ada/), replay program over tests/data numread/fmtwrite, generator tools/gen_ada_tables.py from spec/, gate step.
Using Ada.Numerics.Big_Numbers for exact digits. FORMAT read deferred if line budget requires.
- read number.rs, spec; next read format/parse.rs and write.rs
- 2026-12-26T00:38:07Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-cddbd5f205c94acfa72d425b6f27c3f2.md.
- wrote generator, gprs; next number.adb, format.adb, tests
- 2026-12-26T00:40:09Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: ada/.gitignore, ada/alire.toml, ada/ricemath_fortranio.gpr, ada/src/ricemath_fortranio-errors.adb, ada/src/ricemath_fortranio-errors.ads, ada/src/ricemath_fortranio-number.ads, ada/src/ricemath_fortranio-tables.ads, ada/src/ricemath_fortranio.ads, ada/switches.gpr, ada/tests/negative.gpr, ada/tests/negative/unused_variable.adb, ada/tests/ricemath_fortranio_tests.gpr.
- number.adb compiles; writing format.adb (parse, image, write)
- all Ada units compile; errors test passes; debugging replay mismatches
- replay: numbers 1562/0 failed, format 19717/0 failed; gate step added; docs written; running full gate
- 2026-12-26T00:46:41Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, PLAN.md, ada/.gitignore, ada/README.md, ada/alire.toml, ada/ricemath_fortranio.gpr, ada/src/ricemath_fortranio-errors.adb, ada/src/ricemath_fortranio-errors.ads, ada/src/ricemath_fortranio-format.adb, ada/src/ricemath_fortranio-format.ads, ada/src/ricemath_fortranio-number.adb.
- full gate green (GATE GREEN); done
