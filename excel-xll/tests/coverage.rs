//! Every public function of the library has a worksheet function, or its page names the reason.
//! The registration table is checked with a stand-in for the call-back of Excel.
use ricemath_fortranio_xll::abi::{XLTYPE_MASK, XLTYPE_STR, Xloper12};
use ricemath_fortranio_xll::funcs::FUNCTIONS;
use std::fs;
use std::path::Path;

/// (Rust function, worksheet function without the prefix).
const COVERED: &[(&str, &str)] = &[
    ("parse_real_free", "PARSE_REAL_FREE"),
    ("parse_real_field", "PARSE_REAL_FIELD"),
    ("parse_int_field", "PARSE_INT_FIELD"),
    ("parse_logical_field", "PARSE_LOGICAL_FIELD"),
    ("digits_fixed", "DIGITS_FIXED"),
    ("parse_radix_field", "PARSE_RADIX_FIELD"),
    ("digits_exp", "DIGITS_EXP"),
    ("expand_tabs", "EXPAND_TABS"),
    ("read_list", "LIST_READ"),
    ("read_list_with", "LIST_READ"),
    ("write_list", "LIST_WRITE"),
    ("write_formatted", "FORMAT_WRITE"),
    ("read_formatted", "FORMAT_READ"),
    ("fixed_columns", "FIXED_COLUMNS"),
    ("compare_text", "COMPARE_TEXT"),
    ("compare_arrays", "COMPARE_RANGES"),
];

/// Functions that have no worksheet function. The page `excel-xll/README.md` lists each one.
const EXCLUDED: &[&str] = &[
    "parse_real_free_f32",
    "parse_real_field_f32",
    "digits_fixed_f32",
    "digits_fixed_ratio",
    "digits_exp_f32",
    "digits_exp_ratio",
    "compare_arrays_f32",
    "trim",
    "write_formatted_to",
    "read_formatted_with",
    "detect_layout",
    "parse_layout",
    "encode_header",
    "encode_call",
    "reduce",
    "extract",
    "replay",
];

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

fn readme() -> std::io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
}

#[test]
fn each_public_function_has_a_worksheet_function_or_a_reason_on_the_page() -> std::io::Result<()> {
    let page = readme()?;
    let mut all = Vec::new();
    files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../src"),
        &mut all,
    )?;
    let mut found = 0;
    for f in all {
        for line in fs::read_to_string(&f).unwrap().lines() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            found += 1;
            if let Some((_, ws)) = COVERED.iter().find(|(n, _)| *n == name) {
                assert!(
                    FUNCTIONS
                        .iter()
                        .any(|d| d.name == format!("RM.FORTRANIO.{ws}")),
                    "{name}"
                );
                assert!(
                    page.contains(&format!("RM.FORTRANIO.{ws}")),
                    "{ws} is not on the page"
                );
            } else {
                assert!(
                    EXCLUDED.contains(&name.as_str()),
                    "public function {name} has no worksheet function and no reason"
                );
                assert!(
                    page.contains(&format!("`{name}`")),
                    "{name}: the page does not name the reason"
                );
            }
        }
    }
    assert!(found >= 27, "{found}");
    Ok(())
}

#[test]
fn the_page_and_the_table_name_the_same_functions() -> std::io::Result<()> {
    let page = readme()?;
    for d in FUNCTIONS {
        assert!(
            page.contains(&format!("### {}", d.name)),
            "{} has no section on the page",
            d.name
        );
        for (arg, help) in d.args {
            assert!(
                !help.is_empty() && !arg.is_empty(),
                "{} has an argument without help",
                d.name
            );
            assert!(
                page.contains(&format!("`{arg}`")),
                "{}: argument {arg} is not on the page",
                d.name
            );
        }
        assert_ne!(d.help.len(), 0);
    }
    for line in page.lines().filter_map(|l| l.strip_prefix("### ")) {
        if line.starts_with("RM.FORTRANIO.") {
            assert!(
                FUNCTIONS.iter().any(|d| d.name == line),
                "{line} is not registered"
            );
        }
    }
    Ok(())
}

use core::cell::RefCell;

thread_local! {
    static CALLS: RefCell<Vec<(i32, Vec<String>)>> = const { RefCell::new(Vec::new()) };
}

fn show(p: *mut Xloper12) -> Result<String, std::string::FromUtf16Error> {
    // SAFETY: register_all supplies a live value during this callback.
    let v = unsafe { &*p };
    match v.xltype & XLTYPE_MASK {
        XLTYPE_STR => {
            // SAFETY: the STR tag selects the text member.
            let t = unsafe { v.val.text };
            // SAFETY: Excel strings start with their length.
            let len = usize::from(unsafe { *t });
            // SAFETY: the length prefix is followed by len UTF-16 units.
            let start = unsafe { t.add(1) };
            // SAFETY: register_all keeps the length-prefixed allocation alive.
            let units = unsafe { core::slice::from_raw_parts(start, len) };
            String::from_utf16(units)
        }
        1 => {
            // SAFETY: the NUM tag selects the numeric member.
            let num = unsafe { v.val.num };
            Ok(format!("{num}"))
        }
        _ => Ok("-".to_string()),
    }
}

unsafe extern "system" fn fake_excel(
    func: i32,
    count: i32,
    args: *mut *mut Xloper12,
    res: *mut Xloper12,
) -> i32 {
    if func == 9 {
        // SAFETY: `res` is writable.
        let Some(text) = Xloper12::text("add-in.xll") else {
            return 1;
        };
        // SAFETY: res is the writable output supplied by register_all.
        unsafe { *res = text };
        return 0;
    }
    if func == 149 {
        // SAFETY: `args` holds `count` valid pointers.
        let Ok(count) = usize::try_from(count) else {
            return 1;
        };
        let shown: Result<Vec<_>, _> = (0..count)
            .map(|i| {
                // SAFETY: args contains count pointers supplied by register_all.
                let slot = unsafe { args.add(i) };
                // SAFETY: slot points to an initialized argument pointer.
                show(unsafe { *slot })
            })
            .collect();
        let Ok(shown) = shown else { return 1 };
        CALLS.with(|c| c.borrow_mut().push((func, shown)));
    }
    0
}

#[test]
fn each_function_is_registered_with_help_for_each_argument() {
    // SAFETY: the stand-in follows the rules of the call-back.
    let done = unsafe { ricemath_fortranio_xll::register_all(fake_excel) };
    assert_eq!(done, FUNCTIONS.len());
    CALLS.with(|c| {
        let calls = c.borrow();
        assert_eq!(calls.len(), FUNCTIONS.len());
        for (call, d) in calls.iter().zip(FUNCTIONS) {
            let a = &call.1;
            // module, procedure, type text, name, argument names, macro type, category, 2 empty, help, argument help
            assert_eq!(a[1], d.export);
            assert_eq!(a[2], "Q".repeat(d.args.len() + 1));
            assert_eq!(a[3], d.name);
            assert_eq!(a.len(), 10 + d.args.len(), "{}", d.name);
            for (k, (_, help)) in d.args.iter().enumerate() {
                assert_eq!(&a[10 + k], help);
            }
        }
    });
}

#[test]
fn named_c_functions_have_bindings_or_technical_exclusions() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let coverage = fs::read_to_string(root.join("docs/language-coverage.md"))?;
    let page = readme()?;
    let gaps = fs::read_to_string(root.join("tools/language_gaps/excel-xll.txt"))?;
    for name in [
        "digits_exp",
        "expand_tabs",
        "list_read",
        "list_write",
        "parse_radix_field",
    ] {
        let ws = format!("RM.FORTRANIO.{}", name.to_uppercase());
        assert!(FUNCTIONS.iter().any(|entry| entry.name == ws), "{name}");
        assert!(page.contains(&format!("### {ws}")), "{name}");
        assert!(!gaps.lines().any(|line| line == name), "{name}");
    }
    for name in [
        "records_free",
        "records_new",
        "records_next",
        "replay_report",
        "writer_bytes",
        "writer_free",
        "writer_new",
        "writer_write",
    ] {
        let row = coverage
            .lines()
            .find(|line| line.starts_with(&format!("| excel-xll | {name} |")))
            .unwrap_or_else(|| panic!("{name} needs a technical exclusion"));
        assert!(row.contains("cell") || row.contains("handle"), "{row}");
        assert!(page.contains(&format!("`{name}`")), "{name}");
        assert!(!gaps.lines().any(|line| line == name), "{name}");
    }
    Ok(())
}
