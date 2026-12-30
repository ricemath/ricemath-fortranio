//! The workflows in .github/workflows: pinned actions, own files only, current runners, own names.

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
    assert!(
        wh.contains("\n  publish:\n"),
        "wheels.yml has the publish job"
    );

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

/// The text of one top-level job of a workflow: from its `  name:` line to the next job.
fn job_text(wh: &str, job: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in wh.lines() {
        if line == format!("  {job}:") {
            inside = true;
            continue;
        }
        if inside && line.starts_with("  ") && !line.starts_with("   ") && !line.trim().is_empty() {
            break;
        }
        if inside && !line.is_empty() && !line.starts_with(' ') {
            break;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    assert!(!out.is_empty(), "job {job}");
    out
}

#[test]
fn wheels_publish_job_is_the_only_pypi_upload() {
    let wh = read("wheels.yml");
    assert!(
        wh.contains("tags: [\"py-v*\"]"),
        "only a py-v tag starts the workflow"
    );
    assert!(!wh.contains("\"v*\""), "no v* tag starts it");
    assert!(!wh.contains("it publishes nothing"));

    let publish = job_text(&wh, "publish");
    assert!(publish.contains("needs: wheels"));
    assert!(publish.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(publish.contains("environment: pypi"));
    assert!(publish.contains("id-token: write"));
    assert!(
        publish.contains("pypa/gh-action-pypi-publish@ed0c53931b1dc9bd32cbe73a98c7f6766f8a527e")
    );
    assert!(publish.contains("pattern: wheels-*"));

    let wheels_job = job_text(&wh, "wheels");
    assert!(
        !wheels_job.contains("id-token"),
        "the wheels job has no id-token"
    );
    assert_eq!(
        wh.matches("id-token: write").count(),
        1,
        "only publish has id-token"
    );

    for name in OWN {
        if name != "wheels.yml" {
            assert!(
                !read(name).contains("pypa/gh-action-pypi-publish"),
                "{name}"
            );
        }
    }
}
