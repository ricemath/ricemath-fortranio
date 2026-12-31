Will read the repository rules and number-form generator before editing the seven assigned modules.
Will complete generated-form lists from the existing function implementations and preserve plain APIs and fixtures.
Will check generated-source readers and run focused Rust tests and lint checks; the full gate is reserved for merge tests.
Generated the seven module lists; compare_arrays is the only generated numeric API candidate. Its existing f32 API must stay, so the generated duplicate will be disabled with a reason. Added a citation-reader regression before fixing the reader.
Focused generated tests failed compilation: crate::Error and number::{fill,widen,rounded,refused} are unavailable. Following task step 3, disabled compare_arrays generated forms with explicit reasons and kept its existing f32 API; generator unchanged.
Generator check and bibliography check pass. Added generated-folder exclusions to bibliography, C coverage, Go coverage and formatted documentation readers; handwritten names remain checked. Focused Rust/C/Go checks are running; formatting adjusted for the new regression.
