//! Every public function of the Rust crate has a JavaScript function and a type, or a reason here.
use std::fs;
use std::path::Path;

/// (Rust function, export of the WebAssembly module).
const EXPORTED: &[(&str, &str)] = &[
    ("parse_real_free", "parse_real_free"),
    ("parse_real_free_f32", "parse_real_free_f32"),
    ("parse_real_field", "parse_real_field"),
    ("parse_real_field_f32", "parse_real_field_f32"),
    ("parse_int_field", "parse_int_field"),
    ("parse_radix_field", "parse_radix_field"),
    ("parse_logical_field", "parse_logical_field"),
    ("digits_fixed", "digits_fixed"),
    ("digits_exp", "digits_exp"),
    ("expand_tabs", "expand_tabs"),
    ("trim", "trim"),
    ("read_formatted", "format_read"),
    ("write_formatted", "format_write"),
];

/// Exports for memory and results; the JavaScript module uses them and does not show them.
const INTERNAL: &[&str] = &[
    "input",
    "out_ptr",
    "out_len",
    "err_position",
    "release",
    "held",
];

/// (Rust function, reason). A later task adds these.
const EXCLUDED: &[(&str, &str)] = &[
    (
        "digits_fixed_f32",
        "Excel cells use f64; single-precision number forms are not exported",
    ),
    ("digits_fixed_ratio", "exact-number forms are not exported"),
    (
        "digits_exp_f32",
        "single-precision number forms are not exported",
    ),
    ("digits_exp_ratio", "exact-number forms are not exported"),
    ("compare_text", "not in the npm package yet"),
    ("compare_arrays", "not in the npm package yet"),
    ("compare_arrays_f32", "not in the npm package yet"),
    (
        "read_formatted_with",
        "the option PAD=NO is not in the npm package yet",
    ),
    (
        "write_formatted_to",
        "same as write_formatted with a writer; JavaScript has strings",
    ),
    ("read_list", "not in the npm package yet"),
    ("read_list_with", "not in the npm package yet"),
    ("write_list", "not in the npm package yet"),
    ("detect_layout", "files are not in the npm package yet"),
    ("parse_layout", "files are not in the npm package yet"),
    ("fixed_columns", "not in the npm package yet"),
    (
        "encode_header",
        "capture files are not in the npm package yet",
    ),
    (
        "encode_call",
        "capture files are not in the npm package yet",
    ),
    ("replay", "needs a callback; not in the npm package yet"),
    ("reduce", "needs a callback; not in the npm package yet"),
    ("extract", "needs a callback; not in the npm package yet"),
];

fn camel(s: &str) -> String {
    let mut o = String::new();
    let mut up = false;
    for c in s.chars() {
        if c == '_' {
            up = true;
        } else if up {
            o.push(c.to_ascii_uppercase());
            up = false;
        } else {
            o.push(c);
        }
    }
    o
}

fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            files(&p, out)?;
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    Ok(())
}

fn name_of(rest: &str) -> String {
    rest.chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

#[test]
fn each_public_function_has_a_javascript_function_and_a_type() -> std::io::Result<()> {
    let me = Path::new(env!("CARGO_MANIFEST_DIR"));
    let js = fs::read_to_string(me.join("js/index.js")).unwrap();
    let dts = fs::read_to_string(me.join("js/index.d.ts")).unwrap();
    let lib = fs::read_to_string(me.join("src/lib.rs")).unwrap();
    let mut all = Vec::new();
    files(&me.join("../src"), &mut all)?;
    let mut found = 0;
    for f in all {
        for line in fs::read_to_string(&f).unwrap().lines() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name = name_of(rest);
            found += 1;
            if let Some((_, ex)) = EXPORTED.iter().find(|(n, _)| *n == name) {
                assert!(
                    lib.contains(&format!("pub extern \"C\" fn {ex}(")),
                    "{name}: no export {ex}"
                );
                let j = camel(ex);
                assert!(
                    js.contains(&format!("export function {j}(")),
                    "{name}: no JavaScript function {j}"
                );
                assert!(
                    dts.contains(&format!("export function {j}(")),
                    "{name}: no type for {j}"
                );
            } else {
                assert!(
                    EXCLUDED.iter().any(|(n, _)| *n == name),
                    "public function {name} has no JavaScript function"
                );
            }
        }
    }
    assert!(found >= 27, "{found}");
    for line in lib.lines() {
        let Some(rest) = line.strip_prefix("pub extern \"C\" fn ") else {
            continue;
        };
        let name = name_of(rest);
        assert!(
            INTERNAL.contains(&name.as_str()) || EXPORTED.iter().any(|(_, e)| *e == name),
            "export {name} is not in the table"
        );
    }
    Ok(())
}
