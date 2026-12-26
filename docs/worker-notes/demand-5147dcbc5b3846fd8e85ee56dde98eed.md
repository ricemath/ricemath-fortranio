start: read AGENTS.md, add lint standard v1 files, fix clippy w/ expect
tables+lib done; next: allow->expect, clippy
clippy: 592 findings, mostly indexing_slicing; writing per-file expect via script
allow->expect done, indexing expects added; fixing remaining
fixing capi/wasm lints (Debug, core::, file-level expects)
looping clippy autofix scripts (/tmp); after: fmt, ruff baseline, baseline.txt, gate step, AGENTS.md
clippy green; doing baseline, ruff, gate, AGENTS
- 2026-12-26T19:34:06Z launcher: no commit for 60 s; 396 s elapsed. Files changed so far: .cargo/config.toml, AGENTS.md, CHANGELOG.md, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, capi/tests/coverage.rs, capi/tests/fixtures.rs, cli/Cargo.toml, cli/src/main.rs, cli/tests/cli.rs, docs/worker-notes/demand-5147dcbc5b3846fd8e85ee56dde98eed.md.
all done; tests+clippy green
