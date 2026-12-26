//! The workflows in .github/workflows: pinned actions, own files only, current runners, own names.
#![expect(clippy::pedantic, reason = "test and port code; pedantic style lints are not worth the noise here")]

use std::fs;

const OWN: [&str; 6] = [
    "platform-tests.yml",
    "platform-wheels.yml",
    "c-release.yml",
    "release-ci.yml",
    "wheels.yml",
    "release.yml",
];

fn read(name: &str) -> String {
    let path = format!("{}/.github/workflows/{name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn root(name: &str) -> String {
    fs::read_to_string(format!("{}/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn every_action_has_a_full_commit_id() {
    for name in OWN {
        for line in read(name).lines() {
            let t = line.trim_start().trim_start_matches("- ");
            let Some(rest) = t.strip_prefix("uses:") else {
                continue;
            };
            let target = rest.split_whitespace().next().unwrap();
            if target.starts_with("./") {
                continue;
            }
            let (_, id) = target
                .split_once('@')
                .unwrap_or_else(|| panic!("{name}: {target}"));
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{name}: {target}"
            );
        }
    }
}

#[test]
fn no_workflow_uses_another_repository_workflow() {
    for name in OWN {
        let text = read(name);
        assert!(!text.contains("uses: ricemath/"), "{name}");
        assert!(!text.contains("uses: \"ricemath/"), "{name}");
    }
}

#[test]
fn no_retired_runner_is_named() {
    for name in OWN {
        let text = read(name);
        for bad in ["macos-13", "macos-14"] {
            assert!(!text.contains(bad), "{name}: {bad}");
        }
    }
}

#[test]
fn callers_and_release_use_the_names_of_this_repository() {
    let cargo = root("Cargo.toml");
    let capi = root("capi/Cargo.toml");
    let wasm = root("wasm/Cargo.toml");
    let py = root("python/pyproject.toml");
    assert!(cargo.contains("name = \"ricemath-fortranio\""));
    assert!(capi.contains("name = \"ricemath-fortranio-capi\""));
    assert!(capi.contains("name = \"ricemath_fortranio_capi\""));
    assert!(wasm.contains("name = \"ricemath-fortranio-wasm\""));
    assert!(py.contains("name = \"pyrmathfortranio\""));

    let ci = read("release-ci.yml");
    assert!(ci.contains("uses: ./.github/workflows/platform-tests.yml"));
    for n in [
        "crate-name: ricemath-fortranio\n",
        "c-library-package: ricemath-fortranio-capi",
        "wasm-package: ricemath-fortranio-wasm",
    ] {
        assert!(ci.contains(n), "{n}");
    }

    let wh = read("wheels.yml");
    assert!(wh.contains("uses: ./.github/workflows/platform-wheels.yml"));
    for n in [
        "package-kind: ctypes",
        "library-stem: ricemath_fortranio_capi",
        "c-library-package: ricemath-fortranio-capi",
        "c-library-dir: capi",
        "python-package: pyrmathfortranio",
        "python/tests",
    ] {
        assert!(wh.contains(n), "{n}");
    }
    assert!(!wh.contains("publish"), "wheels.yml has no publish job");

    let cr = read("c-release.yml");
    for n in [
        "LIB_CAPI_PACKAGE: ricemath-fortranio-capi",
        "LIB_CAPI_FILE: ricemath_fortranio_capi",
        "LIB_HEADER: ricemath_fortranio.h",
    ] {
        assert!(cr.contains(n), "{n}");
    }
    for name in ["c-release.yml", "release-ci.yml", "wheels.yml"] {
        let t = read(name);
        assert!(!t.contains("roots") && !t.contains("beams"), "{name}");
    }
    assert!(
        cr.contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(
        std::path::Path::new(&format!(
            "{}/capi/include/ricemath_fortranio.h",
            env!("CARGO_MANIFEST_DIR")
        ))
        .exists()
    );
}
