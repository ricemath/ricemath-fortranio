//! The platform workflow that release-ci.yml calls tests the unpacked crate package in each of its three jobs.
#![cfg(test)]
#![expect(
    clippy::unwrap_used,
    reason = "test code: unwrap stops a failing test at once"
)]
use std::path::Path;

fn read(rel: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel)).unwrap()
}

/// The text of one job: from its header line to the next job header.
fn job(text: &str, name: &str) -> String {
    let start = text.find(&format!("\n  {name}:\n")).unwrap();
    let rest = &text[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .map(|(i, _)| i)
        .find(|&i| rest[i + 3..].chars().next().is_some_and(|c| c != ' '))
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn release_ci_calls_the_platform_workflow() {
    assert!(
        read(".github/workflows/release-ci.yml")
            .contains("uses: ./.github/workflows/platform-tests.yml")
    );
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = read(".github/workflows/platform-tests.yml");
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("package-test"), "{name}");
    }
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = read(".github/workflows/platform-tests.yml");
    for name in ["native", "musl", "emulated"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let native = job(&read(".github/workflows/platform-tests.yml"), "native");
    assert!(native.contains("cygpath -u"));
}

#[test]
fn emulated_job_runs_cross_in_the_unpacked_folder_with_its_config() {
    let text = read(".github/workflows/platform-tests.yml");
    let body = job(&text, "emulated");
    assert!(body.contains("cross test --release --target"));
    assert!(body.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
    let cross = read(".github/cross.toml");
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = cross
            .split("[target.")
            .find(|t| t.starts_with(target))
            .unwrap();
        assert!(table.contains("runner = \"native\""), "{target}");
    }
}
