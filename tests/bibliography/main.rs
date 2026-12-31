//! Each failure of `tools/bibliography.py --check` is proved on a small sample tree.
//! The sample files are tiny registers written by the test; they are not numeric fixtures.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "pub fn alpha() {}\n\npub struct T;\n\nimpl T {\n    pub fn beta(&self) {}\n}\n";
const WORKS: &str = "[w1]\nkind = \"paper\"\nauthors = [\"A\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"here, 2026-12-25\"\n\n\
[w2]\nkind = \"standard\"\nauthors = []\ntitle = \"S\"\nchecked = \"no\"\n";
const METHOD: &str = "# m\n\n## alpha\n\ntext\n\n## T beta\n\ntext\n";

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A sample whose check passes, in its own folder.
fn sample(name: &str, functions: &str, gaps: &str, first: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("bibliography")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    write(&root, "src/lib.rs", LIB);
    write(&root, "docs/bibliography/works.toml", WORKS);
    write(&root, "docs/bibliography/functions.toml", functions);
    write(&root, "docs/missing-citations.txt", gaps);
    write(&root, "docs/bibliography/first-gaps.txt", first);
    write(&root, "docs/methods/m.md", METHOD);
    root
}

fn tools_folder_exists() -> bool {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir()
}

fn skip_without_tools_folder() -> bool {
    if tools_folder_exists() {
        false
    } else {
        println!("tools/ is absent from the unpacked crate; bibliography script checks ended");
        true
    }
}

fn tool(root: &Path, flag: &str) -> (bool, String) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    assert!(script.is_file(), "tools/bibliography.py is missing");
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Writes the generated files, then checks.
fn check(root: &Path) -> (bool, String) {
    let _ = tool(root, "--write");
    tool(root, "--check")
}

const ALPHA: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n";
const BETA: &str = "[\"T::beta\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#t-beta\"\n";

#[test]
fn a_complete_sample_passes() {
    if skip_without_tools_folder() {
        return;
    }
    let root = sample("pass", &format!("{ALPHA}\n{BETA}"), "", "");
    let (ok, text) = check(&root);
    assert!(ok, "{text}");
    assert!(text.contains("2 of 2"), "{text}");
}

#[test]
fn a_function_with_no_entry_fails_and_is_named() {
    if skip_without_tools_folder() {
        return;
    }
    let root = sample("noentry", ALPHA, "", "");
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(text.contains("T::beta: no entry"), "{text}");
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list() {
    if skip_without_tools_folder() {
        return;
    }
    let weak = format!(
        "{ALPHA}\n[\"T::beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#t-beta\"\n\
refs = [{{ work = \"w2\", locator = \"missing\", read = \"none\", role = \"see-also\" }}]\n"
    );
    let root = sample("weak", &weak, "", "");
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(text.contains("T::beta: not complete"), "{text}");
}

#[test]
fn a_gap_name_not_in_first_gaps_fails() {
    if skip_without_tools_folder() {
        return;
    }
    let weak = format!(
        "{ALPHA}\n[\"T::beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#t-beta\"\n\
refs = [{{ work = \"w2\", locator = \"missing\", read = \"none\", role = \"see-also\" }}]\n"
    );
    let root = sample("gapnew", &weak, "T::beta\tonly a paid standard\n", "");
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(text.contains("T::beta: gap name is not in"), "{text}");
    let root = sample(
        "gapold",
        &weak,
        "T::beta\tonly a paid standard\n",
        "T::beta\n",
    );
    let (ok, text) = check(&root);
    assert!(ok, "{text}");
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    if skip_without_tools_folder() {
        return;
    }
    let root = sample(
        "donegap",
        &format!("{ALPHA}\n{BETA}"),
        "alpha\treason\n",
        "alpha\n",
    );
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(
        text.contains("alpha: complete, but in docs/missing-citations.txt"),
        "{text}"
    );
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    if skip_without_tools_folder() {
        return;
    }
    let root = sample(
        "noname",
        &format!(
            "{ALPHA}\n{BETA}\n[\"gamma\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n"
        ),
        "",
        "",
    );
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(
        text.contains("gamma: no public function of this name"),
        "{text}"
    );
}

#[test]
fn a_ref_with_no_work_fails() {
    if skip_without_tools_folder() {
        return;
    }
    let bad = format!(
        "{ALPHA}\n[\"T::beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#t-beta\"\n\
refs = [{{ work = \"nobody\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }}]\n"
    );
    let root = sample("nowork", &bad, "", "");
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(text.contains("ref names no work"), "{text}");
}

#[test]
fn a_missing_via_or_heading_fails() {
    if skip_without_tools_folder() {
        return;
    }
    let via = format!(
        "{ALPHA}\n[\"T::beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#t-beta\"\n\
refs = [{{ work = \"w1\", locator = \"p. 1\", read = \"via\", role = \"formula\" }}]\n"
    );
    let (ok, text) = check(&sample("novia", &via, "", ""));
    assert!(!ok);
    assert!(
        text.contains("`via` must name the work that was read"),
        "{text}"
    );
    let head = format!(
        "{ALPHA}\n[\"T::beta\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#nothing\"\n"
    );
    let (ok, text) = check(&sample("nohead", &head, "", ""));
    assert!(!ok);
    assert!(text.contains("heading missing"), "{text}");
}

#[test]
fn a_direct_ref_with_no_locator_fails() {
    if skip_without_tools_folder() {
        return;
    }
    let bad = format!(
        "{ALPHA}\n[\"T::beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#t-beta\"\n\
refs = [{{ work = \"w1\", locator = \"missing\", read = \"direct\", role = \"formula\" }}]\n"
    );
    let (ok, text) = check(&sample("noloc", &bad, "T::beta\tx\n", "T::beta\n"));
    assert!(!ok);
    assert!(text.contains("write the locator"), "{text}");
}

#[test]
fn a_made_file_is_written_and_not_compared() {
    if skip_without_tools_folder() {
        return;
    }
    let root = sample("stale", &format!("{ALPHA}\n{BETA}"), "", "");
    assert!(check(&root).0);
    let page = root.join("docs/pages/bibliography.md");
    fs::write(&page, "old\n").unwrap();
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "{text}");
    assert_ne!(fs::read_to_string(page).unwrap(), "old\n");
}

#[test]
fn a_read_that_says_more_than_the_register_fails() {
    if skip_without_tools_folder() {
        return;
    }
    let bad = format!(
        "{ALPHA}\n[\"T::beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#t-beta\"\n\
refs = [{{ work = \"w2\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }}]\n"
    );
    let (ok, text) = check(&sample("toomuch", &bad, "", ""));
    assert!(!ok);
    assert!(text.contains("checked = \"no\""), "{text}");
}

#[test]
fn generated_forms_use_plain_citations_but_handwritten_forms_need_entries() {
    let root = sample("generated-forms", &format!("{ALPHA}\n{BETA}"), "", "");
    write(&root, "src/generated/forms.rs", "pub fn alpha_ratio() {}\n");
    write(
        &root,
        "src/format/generated/forms.rs",
        "pub fn alpha_f32() {}\n",
    );
    let (ok, text) = check(&root);
    assert!(ok, "{text}");
    assert!(text.contains("2 of 2"), "{text}");
    write(
        &root,
        "src/handwritten.rs",
        "pub fn handwritten_ratio() {}\n",
    );
    let (ok, text) = check(&root);
    assert!(!ok);
    assert!(text.contains("handwritten_ratio: no entry"), "{text}");
}
