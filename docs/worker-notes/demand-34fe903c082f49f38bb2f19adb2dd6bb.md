I will inspect the crate features and allocation use against the audit point.
I will keep the crate no_std and place allocation behind an explicit feature if needed.
I will add focused Rust regression coverage and run the relevant checks offline.
The full gate is reserved for merge tests, as required by this task.
Confirmed all public modules use alloc; will preserve default API compatibility with a default alloc feature and make std/datcom imply it. Added a compiler regression that denies access to both alloc and std before changing the library.
The regression failed on the original unconditional extern crate alloc (0.11 s). Added the alloc feature guards, compatibility default, implication edges, documentation, changelog part and focused gate step. mw-test is incompatible with Cargo here (--collect-only); using explicit focused Cargo targets instead.
Regression now passes without alloc/std access (0.04 s); workspace Clippy passed with std/datcom. Page checks, lint-standard check and part checks passed. Applied rustfmt and started explicit Rust API and consumer tests plus the feature/embedded build matrix.
All four explicit feature builds passed, as did both thumbv7em-none-eabihf builds (feature-free and alloc). Existing API tests and C/WASM/XLL/CLI consumer tests are running; no full gate was started.
All 18 selected Rust API/page test targets passed, including generated gfortran comparisons, edge inputs and property tests. The feature-free regression also passed under --no-default-features. C interface fixtures/coverage and WASM coverage passed; remaining consumer tests are finishing. Bibliography, basics and shell syntax checks passed.
