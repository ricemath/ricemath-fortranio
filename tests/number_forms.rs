//! The exact input numbers through the public types, and the tool that writes the `_f32` and `_ratio` forms.

use ricemath_fortranio::{ExactNumber, Fraction};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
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

/// Whether `name` runs here with `arg`; the check is in this file because `tests/` has no `tool_present` module.
fn tool_present(name: &str, arg: &str) -> bool {
    Command::new(name)
        .arg(arg)
        .output()
        .is_ok_and(|run| run.status.success())
}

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
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !tool_present("python3", "--version") || !here.join("tools").is_dir() {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn explicitly_listed_number_module_is_joined_and_current() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !tool_present("python3", "--version") || !here.join("tools").is_dir() {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms-number");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tools")).unwrap();
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    // A text result needs a reason rather than a form with a standard deviation.
    fs::write(
        root.join("src/number.rs"),
        "pub fn digits_exp() -> (String, i32) {}\n",
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check", "--complete"]);
    assert!(
        !ok && message.contains("number: no docs/number-forms/number.tsv"),
        "{message}"
    );
    assert!(tool(&root, &["--write", "number"]).0);
    assert!(tool(&root, &["--join"]).0);
    let (ok, message) = tool(&root, &["--check", "--complete"]);
    assert!(ok, "{message}");
    let joined = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    assert!(
        joined
            .lines()
            .any(|line| line.starts_with("number\tdigits_exp\t"))
    );
    let (ok, message) = tool(here, &["--check", "--complete"]);
    assert!(ok, "{message}");
}

#[test]
fn module_discovery_includes_number_when_it_has_a_public_function() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !tool_present("python3", "--version") || !here.join("tools").is_dir() {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms-discovery");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::copy(
        here.join("tools/gen_number_forms.py"),
        root.join("tools/gen_number_forms.py"),
    )
    .unwrap();
    fs::write(
        root.join("src/number.rs"),
        "pub fn digits_exp() -> (String, i32) {}\n",
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check", "--complete"]);
    assert!(
        !ok && message.contains("number: no docs/number-forms/number.tsv"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}
