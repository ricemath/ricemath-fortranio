//! The Java jar: the pom version equals the crate version, and the loader reads `native/<os>-<arch>/<file>`.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The text of `name` under the crate root, or None when its folder is not in this tree (unpacked crate file).
fn read(name: &str) -> Option<String> {
    let path = root().join(name);
    if !path.parent().is_some_and(std::path::Path::is_dir) {
        println!("{name}: folder not present, skipped");
        return None;
    }
    Some(fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
}

fn version_of(text: &str, pom: bool) -> String {
    for line in text.lines() {
        let t = line.trim();
        if pom {
            if let Some(v) = t
                .strip_prefix("<version>")
                .and_then(|r| r.strip_suffix("</version>"))
            {
                return v.to_string();
            }
        } else if let Some(v) = t
            .strip_prefix("version = \"")
            .and_then(|r| r.strip_suffix('"'))
        {
            return v.to_string();
        }
    }
    panic!("no version found");
}

#[test]
fn pom_version_equals_crate_version() {
    let Some(pom) = read("java/pom.xml") else {
        return;
    };
    let cargo = read("Cargo.toml").expect("Cargo.toml");
    assert_eq!(version_of(&pom, true), version_of(&cargo, false));
    assert!(pom.contains("<artifactId>ricemath-fortranio</artifactId>"));
    assert!(pom.contains("<groupId>com.ricemath</groupId>"));
    assert!(!pom.contains("<dependencies>"), "no dependency");
}

#[test]
fn loader_reads_the_platform_folder_of_the_jar() {
    let Some(src) = read("java/src/main/java/com/ricemath/fortranio/Native.java") else {
        return;
    };
    assert!(src.contains("\"/native/\" + platform + \"/\" + file"));
    for word in [
        "\"linux\"",
        "\"macos\"",
        "\"windows\"",
        "\"x86_64\"",
        "\"aarch64\"",
    ] {
        assert!(src.contains(word), "{word}");
    }
    assert!(src.contains("the jar holds no C library for the platform"));
}

#[test]
fn maven_workflow_replays_from_the_jar_with_no_library_variable() {
    let Some(yml) = read(".github/workflows/maven.yml") else {
        return;
    };
    assert!(yml.contains("-u RICEMATH_FORTRANIO_LIB"));
    assert!(yml.contains("ricemath-fortranio-$version.jar"));
    assert!(yml.contains("startsWith(github.ref, 'refs/tags/v')"));
}
