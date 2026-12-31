//! Prints the pages and tables of one DATCOM sample output: `datcom_stats docs/sources/datcom/ex11.out`.
use ricemath_fortranio::datcom::DatcomOutput;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    use std::io::Write;
    let mut output = std::io::stdout().lock();
    let path = std::env::args().nth(1).ok_or("path of an output file")?;
    let o = DatcomOutput::parse(&std::fs::read_to_string(path)?)?;
    for p in &o.pages {
        writeln!(
            output,
            "{} {:?} {:?} tables {}",
            p.line,
            p.kind,
            p.title,
            p.tables.len()
        )?;
        for t in &p.tables {
            writeln!(output, "  {} {} rows {:?}", t.line, t.rows.len(), t.caption)?;
        }
    }
    writeln!(
        output,
        "{:?}",
        o.unknown
            .iter()
            .map(|u| (u.first_line, u.last_line))
            .collect::<Vec<_>>()
    )?;
    Ok(())
}
