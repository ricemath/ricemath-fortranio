//! On Linux the shared library names itself (SONAME), so a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code: unwrap and expect stop a failing test at once"
)]
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_fortranio_capi.so";

/// The shared library sits in the build folder that holds the test binary: target/<profile>/.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let profile_dir = exe.parent().unwrap().parent().unwrap();
    let path = profile_dir.join(SHORT_NAME);
    assert!(path.is_file(), "missing {}", path.display());
    path
}

/// The text of `readelf -d` for one file.
fn dynamic_section(path: &Path) -> String {
    let out = Command::new("readelf").arg("-d").arg(path).output().unwrap();
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8(out.stdout).unwrap()
}

/// The names in the NEEDED entries of a dynamic section.
fn needed_names(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split('[').nth(1)?.split(']').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn shared_library_has_soname_with_short_name() {
    let section = dynamic_section(&shared_library());
    let soname = section
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .expect("the shared library has no SONAME");
    assert!(
        soname.contains(&format!("[{SHORT_NAME}]")),
        "SONAME is not {SHORT_NAME}: {soname}"
    );
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() {
    let library = shared_library();
    let work = std::env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let program = work.join("smoke");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/include"))
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/smoke.c"))
        .arg(&library)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()
        .unwrap();
    assert!(status.success(), "linking with the full path failed");
    let needed = needed_names(&dynamic_section(&program));
    let _ = std::fs::remove_dir_all(&work);
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED lacks {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
