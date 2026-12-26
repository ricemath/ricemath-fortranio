//! Prints the number of cases, conditions and table rows of the DATCOM samples.
use ricemath_fortranio::datcom::{DatcomDeck, DatcomOutput};
fn main() {
    for i in 1..=11 {
        let o = std::fs::read_to_string(format!("docs/sources/datcom/ex{i}.out")).unwrap();
        let o = DatcomOutput::parse(&o).unwrap();
        let rows: usize = o.pages.iter().flat_map(|p| &p.tables).map(|t| t.rows.len()).sum();
        let tabs: usize = o.pages.iter().map(|p| p.tables.len()).sum();
        let conds = o.pages.iter().filter(|p| p.condition.is_some()).count();
        let ser: usize = o.pages.iter().map(|p| p.series.len()).sum();
        let d = DatcomDeck::parse(&std::fs::read_to_string(format!("docs/sources/datcom/ex{i}.inp")).unwrap());
        for u in &o.unknown { println!("   unk {}-{} {}", u.first_line, u.last_line, u.head); }
        println!("ex{i}: pages {} unknown {} cases {} conds {} tables {} rows {} series {} deck {:?}", o.pages.len(), o.unknown.len(), o.case_titles().len(), conds, tabs, rows, ser, d.as_ref().map(|d| (d.cases.len(), d.check().len())).map_err(|e| e.to_string()));
    }
}
#[allow(dead_code)]
fn unused() {}
