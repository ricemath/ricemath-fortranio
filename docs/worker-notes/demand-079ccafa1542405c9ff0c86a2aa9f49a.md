plan: add wasm/ crate (safe Rust, thread_local buffers, no unsafe), wasm/js ES module + d.ts + node tests, gate step. Subset of fns: number parsers, digits, trim, expand_tabs.
wasm crate, js, tests, gate step written; running gate
- 2026-12-26T00:42:11Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.lock, Cargo.toml, README.md, docs/worker-notes/demand-079ccafa1542405c9ff0c86a2aa9f49a.md, tools/gate.sh, wasm/Cargo.toml, wasm/js/.gitignore, wasm/js/LICENSE-APACHE, wasm/js/LICENSE-MIT, wasm/js/README.md.
gate green; done
