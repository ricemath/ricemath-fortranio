I will inspect the repository rules and documentation example test harness.
I will reproduce the reported crate lookup failure with focused tests.
I will make a scoped harness fix and verify the guide tests without running the full gate.
The harness searches recursively for the newest rlib but gives rustc only the test executable folder as its dependency search path. The first mw-test invocation tried pytest collection against Cargo; I am selecting the explicit Cargo command next.
Added a regression that runs a Rust guide with a simulated test executable in build/.../out. mw-test unconditionally adds pytest's --collect-only to Cargo here, so I am using the equivalent focused Cargo command to obtain the failing regression before the fix.
Focused Cargo tests reproduced E0463 in both original Rust guide checks and the new relocated-executable regression. Changed rustc's dependency path to the selected rlib's parent, leaving generated example output beside the test executable; rerunning the focused tests now.
