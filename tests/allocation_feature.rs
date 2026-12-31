//! The feature-free library must compile without access to alloc or std.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn no_features_build_without_alloc_or_std() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output_dir =
        std::env::temp_dir().join(format!("fortranio-no-alloc-{}", std::process::id()));
    fs::create_dir_all(&output_dir).expect("create isolated compiler output folder");
    let unavailable = output_dir.join("unavailable.rlib");
    let output = Command::new("rustc")
        .current_dir(root)
        .args([
            "--edition=2024",
            "--crate-type=rlib",
            "--emit=metadata",
            "--crate-name=fortranio_no_alloc",
            "--extern",
        ])
        .arg(format!("alloc={}", unavailable.display()))
        .arg("--extern")
        .arg(format!("std={}", unavailable.display()))
        .arg("--out-dir")
        .arg(&output_dir)
        .arg("src/lib.rs")
        .output()
        .expect("run rustc without allocation or standard library access");
    fs::remove_dir_all(&output_dir).expect("remove isolated compiler output folder");
    assert!(
        output.status.success(),
        "feature-free library requires alloc or std:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
