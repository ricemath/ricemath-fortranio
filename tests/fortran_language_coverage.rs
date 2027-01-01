//! Coverage of the Fortran omissions documented on the language page.

use std::fs;
use std::path::Path;

const OMITTED: &[&str] = &[
    "digits_exp",
    "digits_fixed",
    "expand_tabs",
    "format_free",
    "format_parse",
    "format_read",
    "format_write",
    "list_read",
    "list_write",
    "parse_int_field",
    "parse_logical_field",
    "parse_radix_field",
    "parse_real_field",
    "parse_real_free",
    "records_free",
    "records_new",
    "records_next",
    "writer_bytes",
    "writer_free",
    "writer_new",
    "writer_write",
];

#[test]
fn native_fortran_io_omissions_have_technical_reasons() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("fortran/README.md").is_file() {
        println!("Fortran coverage check skipped: language folder absent from package");
        return;
    }
    let page = fs::read_to_string(root.join("fortran/README.md")).unwrap();
    assert!(page.contains("Fortran has `FORMAT`, `NAMELIST` and unformatted files itself"));
    let coverage = fs::read_to_string(root.join("docs/language-coverage.md")).unwrap();
    for name in OMITTED {
        let prefix = format!("| fortran | {name} | ");
        let rows: Vec<_> = coverage
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "expected one technical reason for {name}");
        let reason = rows[0].strip_prefix(&prefix).unwrap();
        assert!(reason.starts_with("Fortran "), "{name}: {reason}");
        assert!(
            !reason.contains("later") && !reason.contains("not yet") && !reason.contains("to do")
        );
    }
}

#[test]
fn fortran_gaps_retain_only_the_out_of_scope_single_precision_forms() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("fortran/README.md").is_file() {
        println!("Fortran gap check skipped: language folder absent from package");
        return;
    }
    let gaps = fs::read_to_string(root.join("tools/language_gaps/fortran.txt")).unwrap();
    let names: Vec<_> = gaps
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .collect();
    assert_eq!(names, ["parse_real_field_f32", "parse_real_free_f32"]);
}
