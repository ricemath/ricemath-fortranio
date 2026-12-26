//! Replays the cases recorded from the old routine TINTERP on its Rust port and prints the report.
#![expect(
    clippy::expect_used,
    clippy::print_stdout,
    reason = "test code: unwrap, indexing and casts stop a failing test at once"
)]
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]
//! Run: `cargo run --example replay`. The text of the report is in examples/replay/report.txt.
mod port;

use ricemath_fortranio::capture::{CaseReader, Tolerances, replay};
use ricemath_fortranio::compare::Tolerance;

const CASES: &[u8] = include_bytes!("cases.rmcase");

/// The tolerance of the example. Reason: the port and gfortran both use IEEE double arithmetic in the same order,
/// so the values are expected to be equal; the relative tolerance 1e-14 only allows for a compiler that
/// fuses multiply and add.
pub fn tolerances() -> Tolerances {
    Tolerances {
        default: Tolerance {
            abs: None,
            rel: Some(1e-14),
        },
        args: vec![],
    }
}

fn main() {
    let mut reader = CaseReader::new(CASES).expect("the cases file is good");
    let mut p = port::Port::new(false);
    let report = replay(&mut reader, &tolerances(), |c| p.call(c)).expect("the cases file is good");
    print!("{}", report.to_text());
}
