//! The workflows in .github/workflows: pinned actions, own files only, current runners, own names.

use std::fs;

const OWN: [&str; 10] = [
    "nuget.yml",
    "platform-tests.yml",
    "platform-wheels.yml",
    "c-release.yml",
    "release-ci.yml",
    "wheels.yml",
    "release.yml",
    "npm.yml",
    "maven.yml",
    "cpan.yml",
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

const ALL: [&str; 12] = [
    "nuget.yml",
    "platform-tests.yml",
    "platform-wheels.yml",
    "c-release.yml",
    "release-ci.yml",
    "wheels.yml",
    "release.yml",
    "npm.yml",
    "ci.yml",
    "maven.yml",
    "cpan.yml",
    "gate-setup.sh",
];

/// Names `LIB_[A-Z_]+` used in `text`, in order.
fn lib_names(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= b.len() {
        let word_start = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        if word_start && &b[i..i + 4] == b"LIB_" {
            let mut j = i + 4;
            while j < b.len() && (b[j].is_ascii_uppercase() || b[j] == b'_') {
                j += 1;
            }
            if j > i + 4 {
                out.push(text[i..j].to_string());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// Returns the undefined `LIB_` names of one workflow text. A name is defined by a `NAME:` line.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| {
            !text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{n}:")))
        })
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

#[test]
fn every_used_lib_name_is_defined() {
    for name in ALL {
        let bad = undefined_lib_names(&read(name));
        assert!(bad.is_empty(), "{name}: undefined {bad:?}");
    }
}

#[test]
fn an_undefined_lib_name_is_found_and_named() {
    let text = "env:\n  LIB_A: x\nrun: echo $LIB_A $LIB_B\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

/// Jobs of a workflow: (name, text). Jobs start at two-space keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn calls(job: &str, prog: &str) -> bool {
    job.lines().any(|l| {
        let t = l.trim_start();
        !t.starts_with('#')
            && t.split(|c: char| {
                !(c.is_alphanumeric() || c == '_' || c == '-' || c == '/' || c == '.')
            })
            .any(|w| w == prog)
    })
}

#[test]
fn jobs_install_what_they_call() {
    for name in ALL.iter().filter(|n| **n != "gate-setup.sh") {
        for (job, text) in jobs(&read(name)) {
            if calls(&text, "cpanm") {
                assert!(
                    text.contains("install") && text.contains("App::cpanminus")
                        || text.contains("apt-get install") && text.contains("cpanminus"),
                    "{name}/{job}: cpanm is not installed"
                );
                assert!(
                    text.contains("PERL5LIB") && text.contains("GITHUB_ENV"),
                    "{name}/{job}: PERL5LIB"
                );
            }
            if calls(&text, "pytest") {
                assert!(
                    text.contains("pip install pytest") || text.contains("install pytest"),
                    "{name}/{job}: pytest"
                );
            }
            if ["javac", "java", "mvn"].iter().any(|p| calls(&text, p)) {
                assert!(
                    text.contains("actions/setup-java@"),
                    "{name}/{job}: setup-java"
                );
            }
        }
    }
}

/// Each matrix entry of the job `build` in c-release.yml as its `key: value` lines.
fn c_release_entries() -> Vec<Vec<(String, String)>> {
    let text = job_text(&read("c-release.yml"), "build");
    let mut out: Vec<Vec<(String, String)>> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("- target:") {
            out.push(vec![("target".to_owned(), rest.trim().to_owned())]);
        } else if let (Some(last), Some((k, v))) = (out.last_mut(), t.split_once(": ")) {
            if ["os", "shared", "static", "level", "rustflags"].contains(&k) {
                last.push((k.to_owned(), v.trim().to_owned()));
            }
        }
    }
    out
}

fn field<'a>(entry: &'a [(String, String)], key: &str) -> Option<&'a str> {
    entry
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[test]
fn c_release_matrix_has_windows_arm_and_the_levels() {
    let entries = c_release_entries();
    assert_eq!(entries.len(), 10);
    let arm = entries
        .iter()
        .find(|e| field(e, "target") == Some("aarch64-pc-windows-msvc"))
        .expect("Windows on ARM entry");
    assert_eq!(field(arm, "os"), Some("windows-11-arm"));
    assert_eq!(field(arm, "shared"), Some("dll"));
    assert_eq!(field(arm, "static"), Some("lib"));
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let e = entries
                .iter()
                .find(|e| field(e, "target") == Some(target) && field(e, "level") == Some(level))
                .unwrap_or_else(|| panic!("{target} {level}"));
            assert_eq!(
                field(e, "rustflags"),
                Some(format!("-C target-cpu={level} -C target-feature=-fma").as_str())
            );
        }
    }
    let baseline = entries
        .iter()
        .filter(|e| field(e, "level") == Some("baseline"))
        .count();
    assert_eq!(baseline, 6);
    for e in &entries {
        assert!(field(e, "level").is_some(), "{e:?}");
        if field(e, "level") == Some("baseline") {
            assert!(field(e, "rustflags").is_none());
        }
    }
    let text = read("c-release.yml");
    assert!(!text.contains("native"));
    assert!(text.contains(r#"package="${package}-${LEVEL}""#));
    assert!(text.contains("-eq 10"));
    assert!(text.contains("-arch=$arch"));
    assert!(text.contains("--test fixtures"));
}

#[test]
fn npm_workflow_publishes_only_from_a_tag_and_a_manual_run_is_a_dry_run() {
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .is_dir()
    {
        println!("no .github/ folder here: nothing to check");
        return;
    }
    let text = read("npm.yml");
    assert!(text.contains("tags: ['npm-v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("npm publish --dry-run --access public"));
    let publish = text.split("\n  publish:\n").nth(1).expect("publish job");
    assert!(
        publish.contains("if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')")
    );
    assert!(publish.contains("id-token: write"));
    assert!(!text.contains("NODE_AUTH_TOKEN"));
    let build = text.split("\n  publish:\n").next().unwrap_or("");
    assert!(!build.contains("npm publish --provenance"));
    assert!(build.contains("if: github.event_name == 'workflow_dispatch'"));
    assert!(!build.contains("id-token: write"));
    let build_publishes: Vec<_> = build
        .lines()
        .filter(|line| line.trim_start().starts_with("run: npm publish"))
        .collect();
    assert_eq!(build_publishes.len(), 1);
    assert!(build_publishes[0].contains("--dry-run"));
}

#[test]
fn cpan_workflow_tests_the_archive_and_publishes_only_on_a_tag() {
    let text = read("cpan.yml");
    assert!(text.contains("tags: [\"v*\", \"perl-v*\"]"));
    for n in [
        "cargo build --locked --release -p ricemath-fortranio-capi",
        "make distcheck",
        "Math-RiceMath-FortranIo-",
        "RICEMATH_FORTRANIO_LIB=",
        "environment: cpan",
        "needs: test",
    ] {
        assert!(text.contains(n), "{n}");
    }
    assert!(!text.contains("Beams") && !text.contains("beams"));
    let publish = job_text(&text, "publish");
    assert!(
        publish
            .contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(!job_text(&text, "test").contains("secrets."));
}

/// The Perl archive files and the loader order. The folder perl/ is not in the crate file: then the test passes.
#[test]
fn perl_archive_is_complete() {
    let dir = format!("{}/perl", env!("CARGO_MANIFEST_DIR"));
    if !std::path::Path::new(&dir).is_dir() {
        println!("no perl/ folder here: nothing to check");
        return;
    }
    let get =
        |n: &str| fs::read_to_string(format!("{dir}/{n}")).unwrap_or_else(|e| panic!("{n}: {e}"));
    let version = root("Cargo.toml")
        .lines()
        .find_map(|l| {
            l.strip_prefix("version = \"")
                .map(|v| v.trim_end_matches('"').to_string())
        })
        .expect("version");
    let make = get("Makefile.PL");
    for n in [
        "Kevin J. Rice <info@ricemath.com>",
        "'mit'",
        "apache_2_0",
        "'meta-spec'",
        "https://github.com/ricemath/ricemath-fortranio",
        "https://ricemath.com",
        "MIN_PERL_VERSION",
    ] {
        assert!(make.contains(n), "Makefile.PL: {n}");
    }
    let meta = get("META.json");
    assert!(
        meta.contains(&format!("\"version\" : \"v{version}\"")),
        "META.json version"
    );
    assert!(get("lib/Math/RiceMath/FortranIo.pm").contains(&format!("$VERSION = 'v{version}'")));
    let manifest = get("MANIFEST");
    for n in [
        "Changes",
        "LICENSE",
        "README.md",
        "Makefile.PL",
        "MANIFEST",
        "t/loader.t",
    ] {
        assert!(manifest.lines().any(|l| l == n), "MANIFEST: {n}");
        assert!(std::path::Path::new(&format!("{dir}/{n}")).is_file(), "{n}");
    }
    let readme = get("README.md");
    assert!(readme.contains("cpanm Math::RiceMath::FortranIo"));
    assert!(readme.contains("Get the C library"));
    let module = get("lib/Math/RiceMath/FortranIo.pm");
    let module = module
        .split_once("sub _find_library")
        .expect("_find_library")
        .1;
    let order: Vec<usize> = [
        "RICEMATH_FORTRANIO_LIB};",
        "Alien::RiceMath",
        "FFI::CheckLib::find_lib",
        "_target_dirs()",
    ]
    .iter()
    .map(|n| module.find(n).unwrap_or_else(|| panic!("module: {n}")))
    .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "loader order");
}
