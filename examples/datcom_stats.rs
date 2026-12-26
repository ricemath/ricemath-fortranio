//! Prints the pages and tables of one DATCOM sample output: `datcom_stats docs/sources/datcom/ex11.out`.
#![expect(
    clippy::expect_used,
    clippy::print_stdout,
    reason = "test code: unwrap, indexing and casts stop a failing test at once"
)]
use ricemath_fortranio::datcom::DatcomOutput;

fn main() {
    let path = std::env::args().nth(1).expect("path of an output file");
    let o = DatcomOutput::parse(&std::fs::read_to_string(path).expect("read")).expect("parse");
    for p in &o.pages {
        println!(
            "{} {:?} {:?} tables {}",
            p.line,
            p.kind,
            p.title,
            p.tables.len()
        );
        for t in &p.tables {
            println!("  {} {} rows {:?}", t.line, t.rows.len(), t.caption);
        }
    }
    println!(
        "{:?}",
        o.unknown
            .iter()
            .map(|u| (u.first_line, u.last_line))
            .collect::<Vec<_>>()
    );
}
