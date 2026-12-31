I will inspect the repository rules and documentation example test harness.
I will reproduce the reported crate lookup failure with focused tests.
I will make a scoped harness fix and verify the guide tests without running the full gate.
The harness searches recursively for the newest rlib but gives rustc only the test executable folder as its dependency search path. The first mw-test invocation tried pytest collection against Cargo; I am selecting the explicit Cargo command next.
Added a regression that runs a Rust guide with a simulated test executable in build/.../out. mw-test unconditionally adds pytest's --collect-only to Cargo here, so I am using the equivalent focused Cargo command to obtain the failing regression before the fix.
Focused Cargo tests reproduced E0463 in both original Rust guide checks and the new relocated-executable regression. Changed rustc's dependency path to the selected rlib's parent, leaving generated example output beside the test executable; rerunning the focused tests now.
The first fix still failed because this Cargo runner places every crate's rlib in its own build/.../out folder. The harness now collects all rlib parent folders during its existing artifact scan and passes each to rustc, covering the shared number crate and its dependencies.
All five focused doc_examples tests pass after the complete dependency-folder fix (1.15 seconds total); focused Clippy passes with warnings denied. Building the existing C library so the Python guide checks execute rather than skip, then checking the std/datcom feature variants.
