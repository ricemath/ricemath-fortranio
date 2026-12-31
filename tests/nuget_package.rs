//! `NuGet` packaging contracts; repository folders are absent in the unpacked crate.

use std::{fs, path::Path};

fn read(folder: &str, file: &str) -> Option<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    if !dir.is_dir() {
        eprintln!("nuget_package: {folder} absent from package; skipped");
        return None;
    }
    Some(fs::read_to_string(dir.join(file)).unwrap_or_else(|e| panic!("{folder}/{file}: {e}")))
}

#[test]
fn package_has_metadata_and_native_assets() {
    // Given the binding, when packed, then metadata and native assets accompany the assembly.
    let Some(project) = read("csharp", "src/RiceMath.FortranIo.csproj") else {
        return;
    };
    for required in [
        "<PackageId>RiceMath.FortranIo</PackageId>",
        "<Authors>Kevin J. Rice</Authors>",
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>",
        "<RepositoryUrl>https://github.com/ricemath/ricemath-fortranio</RepositoryUrl>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<GenerateDocumentationFile>true</GenerateDocumentationFile>",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "$(NativeDir)",
        "runtimes/",
    ] {
        assert!(project.contains(required), "missing {required}");
    }
    assert!(!project.contains("PackageReference"));
}

#[test]
fn replay_uses_only_the_local_package_without_library_variables() {
    // Given native assets, when pack.sh runs, then the existing replay consumes the local package.
    let Some(script) = read("csharp", "pack.sh") else {
        return;
    };
    for required in [
        "unset RICEMATH_FORTRANIO_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH",
        "--source \"$out/pkg\"",
        "<PackageReference Include=\"RiceMath.FortranIo\"",
        "<RestorePackagesPath>$out/pkgcache</RestorePackagesPath>",
        "dotnet build \"$out/pkgtest\" --no-restore",
        "RiceMath.FortranIo.PackageTests.dll",
        "cp csharp/tests/*.cs",
    ] {
        assert!(script.contains(required), "missing {required}");
    }
    assert!(!script.contains("ProjectReference"));
    assert!(!script.contains("beams"));
    let gate = read("tools", "gate.d/40-nuget.sh").unwrap();
    assert!(gate.contains("bash csharp/pack.sh"));
}

#[test]
fn workflow_builds_and_replays_all_five_platforms_without_publishing() {
    // Given a release, when NuGet CI runs, then all five native assets are replayed and only an artifact is uploaded.
    let Some(workflow) = read(".github", "workflows/nuget.yml") else {
        return;
    };
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(workflow.contains(&format!("rid: {rid}")), "{rid}");
    }
    for required in [
        "needs: build",
        "merge-multiple: true",
        "bash csharp/pack.sh target/csharp/native",
        "name: nuget-package",
        "if: matrix.os == 'ubuntu-24.04'",
        "contents: read",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    assert!(!workflow.contains("nuget push"));
    assert!(!workflow.contains("beams"));
}
