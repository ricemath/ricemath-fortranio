//! Every public free function of the Rust crate has a C export, or is listed here with the reason it has none.
use std::fs;
use std::path::Path;

/// (Rust function, export without the prefix `rm_fortranio_`).
const EXPORTED: &[(&str, &str)] = &[
    ("compare_text", "compare_text"),
    ("compare_arrays", "compare_arrays"),
    ("compare_arrays_f32", "compare_arrays_f32"),
    ("read_formatted", "format_read"),
    ("write_formatted", "format_write"),
    ("expand_tabs", "expand_tabs"),
    ("parse_real_free", "parse_real_free"),
    ("parse_real_free_f32", "parse_real_free_f32"),
    ("parse_real_field", "parse_real_field"),
    ("parse_real_field_f32", "parse_real_field_f32"),
    ("parse_int_field", "parse_int_field"),
    ("parse_radix_field", "parse_radix_field"),
    ("parse_logical_field", "parse_logical_field"),
    ("digits_fixed", "digits_fixed"),
    ("digits_exp", "digits_exp"),
    ("replay", "replay_report"),
    ("read_list", "list_read"),
    ("read_list_with", "list_read"),
    ("write_list", "list_write"),
    ("write_formatted_to", "format_write"),
    ("trim", "trim"),
];

/// (Rust function, reason). A C caller has no use for these, or a later task adds them.
const EXCLUDED: &[(&str, &str)] = &[
    (
        "read_formatted_with",
        "the option PAD=NO is not in the C interface yet",
    ),
    ("detect_layout", "not in the C interface yet"),
    ("parse_layout", "not in the C interface yet"),
    (
        "fixed_columns",
        "returns a list of text; not in the C interface yet",
    ),
    (
        "encode_header",
        "capture file writing is not in the C interface yet",
    ),
    (
        "encode_call",
        "capture file writing is not in the C interface yet",
    ),
    ("reduce", "needs a C callback; not in the C interface yet"),
    ("extract", "needs a C callback; not in the C interface yet"),
];

fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let listing = fs::read_dir(dir);
    assert!(listing.is_ok(), "cannot list {}", dir.display());
    for e in listing.into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            // Generated forms follow the plain function in language port tasks.
            if p.file_name().is_none_or(|name| name != "generated") {
                files(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn each_public_function_has_an_export_or_a_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src");
    let mut fs_ = Vec::new();
    files(&root, &mut fs_);
    let header = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("include/ricemath_fortranio.h"),
    )
    .unwrap_or_default();
    assert!(!header.is_empty(), "the header is missing");
    let mut found = 0;
    for f in fs_ {
        let text = fs::read_to_string(&f).unwrap_or_default();
        for line in text.lines() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            found += 1;
            if let Some((_, ex)) = EXPORTED.iter().find(|(n, _)| *n == name) {
                assert!(
                    header.contains(&format!("rm_fortranio_{ex}(")),
                    "{name}: export {ex} is not in the header"
                );
            } else {
                assert!(
                    EXCLUDED.iter().any(|(n, _)| *n == name),
                    "public function {name} has no C export"
                );
            }
        }
    }
    assert!(found >= 27, "{found}");
}
