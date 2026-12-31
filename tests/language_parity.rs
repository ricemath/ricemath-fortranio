//! Tests of the per-language gap files of `tools/check_language_functions.py`, in a temporary tree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEAD: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

/// A tree with the tool, a header of two functions and two empty language folders.
fn tree(name: &str) -> Option<PathBuf> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    if !tool.is_file() || Command::new("python3").arg("--version").output().is_err() {
        return None;
    }
    let root = std::env::temp_dir().join(format!("rm_gaps_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in ["tools/language_gaps", "capi/include", "go", "java"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
    fs::write(
        root.join("capi/include/lib.h"),
        "int rm_lib_alpha(void);\nint rm_lib_beta(void);\n",
    )
    .unwrap();
    for language in ["go", "java"] {
        fs::write(root.join(format!("{language}/.keep")), "").unwrap(); // git keeps no empty folder
        fs::write(
            root.join(format!("tools/language_gaps/{language}.txt")),
            format!("{HEAD}alpha\nbeta\n"),
        )
        .unwrap();
    }
    Some(root)
}

fn run(root: &Path, mode: &str) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_language_functions.py"))
        .arg(mode)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned(),
    )
}

fn read(root: &Path, language: &str) -> String {
    fs::read_to_string(root.join(format!("tools/language_gaps/{language}.txt"))).unwrap()
}

#[test]
fn two_languages_with_the_same_function_give_two_files() {
    let Some(root) = tree("two") else { return };
    let (ok, text) = run(&root, "");
    assert!(ok, "{text}");
    assert!(read(&root, "go").contains("alpha") && read(&root, "java").contains("alpha"));
}

#[test]
fn write_takes_a_function_out_of_one_file_only_and_adds_nothing() {
    let Some(root) = tree("write") else { return };
    fs::write(root.join("go/a.go"), "func alpha() {}\n").unwrap();
    let (ok, text) = run(&root, "");
    assert!(!ok && text.contains("go: alpha is there"), "{text}");
    let java = read(&root, "java");
    let (ok, text) = run(&root, "--write");
    assert!(ok, "{text}");
    assert_eq!(read(&root, "go"), format!("{HEAD}beta\n"));
    assert_eq!(read(&root, "java"), java);
    // A function that is gone from the list is never added again.
    fs::write(root.join("go/a.go"), "func nothing() {}\n").unwrap();
    let (ok, text) = run(&root, "--write");
    assert!(!ok && text.contains("go: alpha is absent"), "{text}");
    assert_eq!(read(&root, "go"), format!("{HEAD}beta\n"));
    // A file with no function left is removed.
    fs::write(root.join("go/a.go"), "func alpha() {} func beta() {}\n").unwrap();
    assert!(run(&root, "--write").0);
    assert!(!root.join("tools/language_gaps/go.txt").exists());
}

#[test]
fn a_wrong_file_name_and_the_old_file_are_errors() {
    let Some(root) = tree("bad") else { return };
    fs::write(
        root.join("tools/language_gaps/klingon.txt"),
        format!("{HEAD}alpha\n"),
    )
    .unwrap();
    let (ok, text) = run(&root, "");
    assert!(
        !ok && text.contains("klingon.txt") && text.contains("--write"),
        "{text}"
    );
    fs::remove_file(root.join("tools/language_gaps/klingon.txt")).unwrap();
    fs::write(root.join("tools/language_gaps.txt"), "alpha: go\n").unwrap();
    let (ok, text) = run(&root, "");
    assert!(
        !ok && text.contains("language_gaps.txt") && text.contains("--write"),
        "{text}"
    );
}

#[test]
fn a_missing_folder_is_made_by_write() {
    let Some(root) = tree("make") else { return };
    fs::remove_dir_all(root.join("tools/language_gaps")).unwrap();
    assert!(run(&root, "--write").0);
    assert_eq!(read(&root, "go"), format!("{HEAD}alpha\nbeta\n"));
}

fn git(root: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .current_dir(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[test]
fn two_branches_that_finish_the_same_function_in_two_languages_merge() {
    let Some(root) = tree("merge") else { return };
    if !git(&root, &["init", "-q", "-b", "base"]) {
        return;
    }
    assert!(git(&root, &["add", "-A"]) && git(&root, &["commit", "-qm", "base"]));
    for (branch, language) in [("one", "go"), ("two", "java")] {
        assert!(git(&root, &["checkout", "-q", "-b", branch, "base"]));
        let ext = if language == "go" { "a.go" } else { "A.java" };
        fs::write(root.join(format!("{language}/{ext}")), "alpha\n").unwrap();
        assert!(run(&root, "--write").0);
        assert!(git(&root, &["add", "-A"]) && git(&root, &["commit", "-qm", branch]));
    }
    assert!(
        git(&root, &["merge", "-q", "--no-edit", "one"]),
        "merge conflict: {:?}",
        Command::new("git")
            .current_dir(&root)
            .args(["status"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    );
    assert!(run(&root, "").0);
    assert_eq!(read(&root, "go"), format!("{HEAD}beta\n"));
    assert_eq!(read(&root, "java"), format!("{HEAD}beta\n"));
}
