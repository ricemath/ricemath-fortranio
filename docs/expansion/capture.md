# Expansion of capture

Signatures of `ricemath_fortranio::capture` (module `capture`, file `src/capture.rs`):

```rust
pub struct CaseReader<S: ByteSource> { pub writer: Option<String> }
impl<S: ByteSource> CaseReader<S> {
    pub fn new(src: S) -> Result<Self, CaptureError>;
    pub fn next_call(&mut self) -> Result<Option<Call>, CaptureError>;
}
pub trait ByteSource { fn read_some(&mut self, buf: &mut [u8]) -> usize; }   // impl for &[u8]; IoSource<R: Read> with `std`
pub fn encode_header() -> Vec<u8>;
pub fn encode_call(c: &Call) -> Vec<u8>;
pub fn replay<S, F>(cases: &mut CaseReader<S>, tol: &Tolerances, port: F) -> Result<ReplayReport, CaptureError>
    where F: FnMut(&Call) -> Vec<(String, Data)>;
pub fn reduce(report: &ReplayReport, n: usize) -> Vec<u32>;
pub fn extract<S>(cases: &mut CaseReader<S>, keep: &[u32]) -> Result<Vec<u8>, CaptureError>;
```

Not done in this task (named here as the task text asks):
- `fortran-capture/rm_capture.h`, the C header (the second part of the task): not written.
- The reader supports the byte order `little` only; a header with `big` is an error. The Fortran module writes the order of its host.
- `reduce` takes the report of a replay, not the cases: the differences are known only after a replay.
  `extract` writes the reduced case file.
- No writer type that appends to a file: `encode_header` and `encode_call` give bytes.
- A Fortran recorder for `Out` arguments needs the user to call `rmc_out` after the call; the module does not
  keep pointers to the user variables (no `target` attribute is needed in the old program).
