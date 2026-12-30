//! Every package file that has a version says the same version as the crate.

use std::fs;

fn root(name: &str) -> String {
    fs::read_to_string(format!("{}/{name}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The value after `key` on the first line that starts with `key`.
fn first(text: &str, key: &str) -> String {
    let line = text
        .lines()
        .map(str::trim_start)
        .find(|l| l.starts_with(key))
        .unwrap_or_else(|| panic!("no line with {key}"));
    line[key.len()..]
        .trim()
        .trim_start_matches('=')
        .trim()
        .trim_matches(|c| c == '"' || c == ',' || c == '<' || c == '>')
        .split('<')
        .next()
        .unwrap_or("")
        .trim_matches('"')
        .to_string()
}

#[test]
fn all_package_files_have_the_same_version() {
    let want = first(&root("Cargo.toml"), "version");
    assert_eq!(want, "0.1.0", "Cargo.toml");
    let found = [
        (
            "capi/Cargo.toml",
            first(&root("capi/Cargo.toml"), "version"),
        ),
        ("cli/Cargo.toml", first(&root("cli/Cargo.toml"), "version")),
        (
            "wasm/Cargo.toml",
            first(&root("wasm/Cargo.toml"), "version"),
        ),
        (
            "excel-xll/Cargo.toml",
            first(&root("excel-xll/Cargo.toml"), "version"),
        ),
        (
            "python/pyproject.toml",
            first(&root("python/pyproject.toml"), "version"),
        ),
        (
            "excel/package.json",
            first(&root("excel/package.json"), "\"version\":"),
        ),
        (
            "wasm/js/package.json",
            first(&root("wasm/js/package.json"), "\"version\":"),
        ),
        ("r/DESCRIPTION", first(&root("r/DESCRIPTION"), "Version:")),
        ("ada/alire.toml", first(&root("ada/alire.toml"), "version")),
        (
            "csharp/src/RiceMath.FortranIo.csproj",
            first(&root("csharp/src/RiceMath.FortranIo.csproj"), "<Version>"),
        ),
        (
            "python/pyrmathfortranio/__init__.py",
            first(&root("python/pyrmathfortranio/__init__.py"), "__version__"),
        ),
    ];
    for (file, got) in found {
        assert_eq!(got, want, "{file} says {got}, Cargo.toml says {want}");
    }
}

#[test]
fn changelog_has_a_section_for_the_version_with_no_date() {
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(shown.status.success(), "tools/parts.py --show CHANGELOG.md");
    let log = String::from_utf8_lossy(&shown.stdout).into_owned();
    assert!(
        log.lines().any(|l| l == "## 0.1.0"),
        "section 0.1.0 with no date"
    );
}
