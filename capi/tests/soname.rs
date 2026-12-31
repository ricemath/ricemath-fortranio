//! On Linux the shared library names itself (SONAME), so a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_fortranio_capi.so";

/// Finds the C library in the target directory used by Cargo.
fn shared_library() -> Option<PathBuf> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| manifest.join("..").join("target"), PathBuf::from);
    let mut directories = vec![target.clone().join("debug")];
    if let Ok(entries) = std::fs::read_dir(&target) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                directories.push(entry.path().join("debug"));
            }
        }
    }
    directories.push(target.join("release"));
    if let Ok(entries) = std::fs::read_dir(&target) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                directories.push(entry.path().join("release"));
            }
        }
    }
    for directory in directories {
        let candidate = directory.join(SHORT_NAME);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    // Older Cargo builds may leave the cdylib in the crate's build-script output folder.
    let build = target
        .join("debug")
        .join("build")
        .join("ricemath-fortranio-capi");
    let mut newest: Option<(std::time::SystemTime, PathBuf)> = None;
    if let Ok(entries) = std::fs::read_dir(&build) {
        for entry in entries.flatten() {
            let candidate = entry.path().join("out").join(SHORT_NAME);
            if let Ok(modified) = std::fs::metadata(&candidate).and_then(|m| m.modified()) {
                if newest.as_ref().is_none_or(|(time, _)| modified > *time) {
                    newest = Some((modified, candidate));
                }
            }
        }
    }
    newest.map(|(_, path)| path)
}

fn library_or_skip() -> Result<Option<PathBuf>, Box<dyn core::error::Error>> {
    let library = shared_library();
    if library.is_none()
        && (cfg!(target_env = "musl")
            || cfg!(target_arch = "x86")
            || cfg!(target_arch = "arm")
            || cfg!(target_arch = "s390x")
            || cfg!(target_arch = "riscv64")
            || cfg!(target_arch = "powerpc64"))
    {
        let mut output = std::io::stdout().lock();
        let _ = std::io::Write::write_all(
            &mut output,
            b"shared C library is unavailable for this musl or emulated target; soname check ended\n",
        );
        return Ok(None);
    }
    Ok(Some(library.ok_or("no built shared library in the Cargo target directory")?))
}

/// The text of `readelf -d` for one file.
fn dynamic_section(path: &Path) -> Result<String, Box<dyn core::error::Error>> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()?;
    assert!(out.status.success(), "readelf failed on {}", path.display());
    Ok(String::from_utf8(out.stdout)?)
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
fn shared_library_has_soname_with_short_name() -> Result<(), Box<dyn core::error::Error>> {
    let Some(library) = library_or_skip()? else {
        return Ok(());
    };
    let section = dynamic_section(&library)?;
    let soname = section
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .expect("the shared library has no SONAME");
    assert!(
        soname.contains(&format!("[{SHORT_NAME}]")),
        "SONAME is not {SHORT_NAME}: {soname}"
    );
    Ok(())
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() -> Result<(), Box<dyn core::error::Error>> {
    let Some(library) = library_or_skip()? else {
        return Ok(());
    };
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
    let needed = needed_names(&dynamic_section(&program)?);
    let _ = std::fs::remove_dir_all(&work);
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED lacks {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
    Ok(())
}
