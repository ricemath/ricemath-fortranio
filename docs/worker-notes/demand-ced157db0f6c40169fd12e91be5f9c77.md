I will inspect the repository rules and documentation example test harness.
I will reproduce the reported crate lookup failure with focused tests.
I will make a scoped harness fix and verify the guide tests without running the full gate.
The harness searches recursively for the newest rlib but gives rustc only the test executable folder as its dependency search path. The first mw-test invocation tried pytest collection against Cargo; I am selecting the explicit Cargo command next.
