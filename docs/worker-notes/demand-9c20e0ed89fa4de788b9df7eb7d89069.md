I will read the repository rules and the named function sources.
I will write short, distinct plain-language entries grounded in those sources.
I will remove the completed todo list and run the focused plain-words check.
The full project gate is reserved for the merge tests by the run instructions.
Read the named source comments and implementations; shared names need text covering their related uses. Removed the todo exemption to check the missing entries before writing.
Wrote all 41 entries; the plain-words checker passes for 83 pages and every new paragraph is within 45 words. The first mw-test selection collected no tests; running tests/user_pages.rs exposes a stale test that requires the deleted todo file.
The mw-test wrapper failed on unsupported collection arguments; the direct focused Rust run confirmed six passes and one stale-todo test failure. Verified all 41 names and text limits. Stopping with an owner question requesting permission to update tests/user_pages.rs; the full gate was not run.
