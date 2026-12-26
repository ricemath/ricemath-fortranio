//! The check of the user pages: the repository passes, and a page without the footer fails.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fortranio-pages-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("tools")).unwrap();
    std::fs::copy(
        root().join("tools/check_pages.py"),
        dir.join("tools/check_pages.py"),
    )
    .unwrap();
    dir
}

fn run(script: &Path) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .arg(script)
        .output()
        .expect("python3 runs")
}

#[test]
fn repository_pages_pass_the_check() {
    let out = run(&root().join("tools/check_pages.py"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("user pages: ok"));
}

#[test]
fn page_without_the_footer_fails_and_is_named() {
    let dir = scratch("nofooter");
    std::fs::write(dir.join("README.md"), "# Title\n\n## Release notes\n").unwrap();
    let out = run(&dir.join("tools/check_pages.py"));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("README.md: missing: justanyone.com"), "{err}");
}

#[test]
fn page_for_a_user_has_no_work_text() {
    let dir = scratch("banned");
    std::fs::write(dir.join("README.md"), "# T\nSee PLAN.md and dev-001.\n").unwrap();
    let out = run(&dir.join("tools/check_pages.py"));
    let _ = std::fs::remove_dir_all(&dir);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("README.md: not for a user page: PLAN.md"),
        "{err}"
    );
}

#[test]
fn readme_has_the_user_sections() {
    let text = std::fs::read_to_string(root().join("README.md")).unwrap();
    assert!(text.starts_with("# ricemath-fortranio\n"));
    for part in [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Release notes",
    ] {
        assert!(text.contains(part), "{part}");
    }
    assert!(!text.contains("PLAN.md"));
}
