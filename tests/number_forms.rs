//! Exact inputs through the public types and coverage of the number-form check.

use ricemath_fortranio::{ExactNumber, Fraction};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64;
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

#[test]
fn complete_check_names_missing_modules_and_open_cells() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        println!("number-form generator check skipped: repository tools are not packaged");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools", "docs/number-forms"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::copy(
        here.join("tools/gen_number_forms.py"),
        root.join("tools/gen_number_forms.py"),
    )
    .unwrap();
    let source = root.join("src/a.rs");
    fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n",
    )
    .unwrap();
    let list = root.join("docs/number-forms/a.tsv");
    let (ok, message) = tool(&root, &["--check", "--complete"]);
    assert!(
        !ok && message.contains("no docs/number-forms/a.tsv"),
        "{message}"
    );
    assert!(tool(&root, &["--write", "a"]).0);
    let text = fs::read_to_string(&list).unwrap();
    let valid = text.replace(
        "half\tyes\trounded\t-\trounded\tyes\t\t?\t",
        "half\tyes\trounded\t-\trounded\tyes\t\t1.0\t",
    );
    fs::write(&list, valid).unwrap();
    let (ok, message) = tool(&root, &["--check", "--complete"]);
    assert!(ok, "{message}");

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check", "--complete"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let text = fs::read_to_string(&list).unwrap();
    let open = text
        .lines()
        .map(|line| {
            if line.starts_with("twice\t") {
                let mut cells = line.split('\t').map(str::to_owned).collect::<Vec<_>>();
                cells[7] = "?".into();
                cells.join("\t")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&list, open).unwrap();
    let (ok, message) = tool(&root, &["--check", "--complete"]);
    assert!(!ok && message.contains("replace the `?`"), "{message}");
    let _ = fs::remove_dir_all(root);
}
