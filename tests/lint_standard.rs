//! Lint standard v1: the check passes on the repository, and it fails on an `allow` attribute in src/.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn check(root: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_lints.py"))
        .output()
        .expect("python3 runs");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
fn the_repository_passes_the_check() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (ok, text) = check(&root);
    assert!(ok, "{text}");
}

#[test]
fn an_allow_attribute_in_src_fails_and_names_the_file() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("lint_standard");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools/lint")).unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    fs::copy(
        here.join("tools/lint/check_lints.py"),
        root.join("tools/lint/check_lints.py"),
    )
    .unwrap();
    fs::write(root.join("src/lib.rs"), "#![forbid(unsafe_code)]\n").unwrap();
    fs::write(
        root.join("src/bad.rs"),
        format!(
            "#[{}(dead_code)]\nfn unused() {{}}\n",
            "al".to_owned() + "low"
        ),
    )
    .unwrap();
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(text.contains("src/bad.rs"), "{text}");
}
