start: read AGENTS.md, add lint standard v1 files, fix clippy w/ expect
tables+lib done; next: allow->expect, clippy
clippy: 592 findings, mostly indexing_slicing; writing per-file expect via script
allow->expect done, indexing expects added; fixing remaining
fixing capi/wasm lints (Debug, core::, file-level expects)
looping clippy autofix scripts (/tmp); after: fmt, ruff baseline, baseline.txt, gate step, AGENTS.md
clippy green; doing baseline, ruff, gate, AGENTS
