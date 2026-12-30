//! The Go module path and the Ada package fields have their final values.
//! A folder that is not in the unpacked crate is skipped with a message.

use std::fs;
use std::path::Path;

fn root() -> String {
    env!("CARGO_MANIFEST_DIR").to_string()
}

/// Reads a file of the repository at run time; None when its folder is not in the package.
fn read_if_folder(folder: &str, name: &str) -> Option<String> {
    let dir = format!("{}/{folder}", root());
    if !Path::new(&dir).is_dir() {
        eprintln!("package_names: {folder}/ is not in this package; skipped");
        return None;
    }
    let path = format!("{dir}/{name}");
    Some(fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")))
}

#[test]
fn go_module_path_is_ricemath_fortranio() {
    let Some(text) = read_if_folder("go", "go.mod") else {
        return;
    };
    assert_eq!(
        text.lines().next(),
        Some("module ricemath.com/fortranio"),
        "go/go.mod first line"
    );
}

#[test]
fn ada_authors_and_maintainers_are_fixed() {
    let Some(text) = read_if_folder("ada", "alire.toml") else {
        return;
    };
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines.contains(&"authors = [\"Kevin J. Rice\"]"),
        "ada/alire.toml: authors"
    );
    assert!(
        lines.contains(&"maintainers = [\"Kevin J. Rice <info@ricemath.com>\"]"),
        "ada/alire.toml: maintainers"
    );
}
