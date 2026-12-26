Plan: fortran/ fpm package (iso_c_binding) over capi header: compare_text, compare_arrays(_f32), replay_report; rm_capture copied in.
Test replays tests/data/capture.out fixtures and compares to C results. Gate step added. No check_pages.py / under-construction.md exist: page only.
- layout detection and DATCOM reader are not in the C header: named as left out on the page.
- wrote src, test, README, gate step; running gate
- 2026-12-26T01:51:08Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .gitignore, CHANGELOG.md, README.md, docs/worker-notes/demand-abd5b6da4fef43b996ac066261f838ca.md, fortran/README.md, fortran/fpm.toml, fortran/src/ricemath_fortranio.f90, fortran/src/rm_capture.f90, fortran/test/check.f90, tools/gate.sh.
- 2026-12-26T01:52:09Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .gitignore, CHANGELOG.md, README.md, docs/worker-notes/demand-abd5b6da4fef43b996ac066261f838ca.md, fortran/README.md, fortran/fpm.toml, fortran/src/ricemath_fortranio.f90, fortran/src/rm_capture.f90, fortran/test/check.f90, tools/gate.sh.
- gate green; done
- 2026-12-26T01:53:39Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: .gitignore, CHANGELOG.md, README.md, docs/worker-notes/demand-abd5b6da4fef43b996ac066261f838ca.md, fortran/README.md, fortran/fpm.toml, fortran/src/ricemath_fortranio.f90, fortran/src/rm_capture.f90, fortran/test/check.f90, tools/gate.sh.
