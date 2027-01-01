I will read the repository guidance and the named function sources.
I will write distinct plain-language descriptions grounded in those sources.
I will add the supplied checker, its later-row list, and its gate part.
I will run focused checks; the full gate is reserved for merge tests.
Read the named source comments and implementations; the entries must distinguish capture, comparison, formatting, and settings helpers. Next I will write the supplied checker and the descriptions.
Wrote all requested entries, the exact supplied checker, the later-row list, and the gate part. The checker passes for all 83 pages and the new Python file passes the strict lint settings. Next I will check the text rules and run focused Rust coverage.
Added Rust checks for requested headings, paragraph length and uniqueness, the deferred names, and gate registration. Corrected Rust formatting. The first mw-test call duplicated its configured offline flags; rerunning with the configured flags only. Python and lint checks pass.
Focused mw-test run passed all seven user-page Rust tests in 0.15 seconds after compilation. The checker covers all 83 pages and rejects its missing, empty, copied, and repeated examples. Formatting, strict Python lint, and lint-standard checks pass; the full gate remains reserved for merge tests.
Finished: focused Clippy passed with warnings denied and the final diff has no whitespace errors. All task files are written; criterion five awaits the merge gate, which this run must not execute.
