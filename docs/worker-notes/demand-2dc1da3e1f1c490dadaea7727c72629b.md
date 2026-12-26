Plan: port compare, unformatted, capture to go/ from src/; tests replay tests/data; update coverage test, README, CHANGELOG. Start with capture (smallest, binary).
- 2026-12-26T21:16:15Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-2dc1da3e1f1c490dadaea7727c72629b.md.
compare.go written (committed next); next capture.go, unformatted.go, tests
capture.go+test done & committed; now unformatted.go
unformatted.go done+tested+committed; next coverage_test, README, CHANGELOG, gate
Go gate green; running full tools/gate.sh
- 2026-12-26T21:23:20Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-2dc1da3e1f1c490dadaea7727c72629b.md, go/README.md, go/capture.go, go/capture_test.go, go/compare.go, go/compare_test.go, go/coverage_test.go, go/unformatted.go, go/unformatted_test.go.
- 2026-12-26T21:24:20Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-2dc1da3e1f1c490dadaea7727c72629b.md, go/README.md, go/capture.go, go/capture_test.go, go/compare.go, go/compare_test.go, go/coverage_test.go, go/unformatted.go, go/unformatted_test.go.
- 2026-12-26T21:25:22Z launcher: no commit for 60 s; 638 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-2dc1da3e1f1c490dadaea7727c72629b.md, go/README.md, go/capture.go, go/capture_test.go, go/compare.go, go/compare_test.go, go/coverage_test.go, go/unformatted.go, go/unformatted_test.go.
- 2026-12-26T21:26:24Z launcher: no commit for 60 s; 700 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-2dc1da3e1f1c490dadaea7727c72629b.md, go/README.md, go/capture.go, go/capture_test.go, go/compare.go, go/compare_test.go, go/coverage_test.go, go/unformatted.go, go/unformatted_test.go.
Full gate GATE GREEN. Done; DirectFile/FileRecords left unported (not in row list).
