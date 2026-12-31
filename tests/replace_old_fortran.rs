//! Tests of the example in examples/replace-old-fortran/ and of the page docs/replace-old-fortran.md:
//! the page's commands run in a copy of the example, gfortran records the old routine, the new routine
//! replays the recorded calls, and each code block of the page equals its file.
#![expect(
    clippy::pedantic,
    reason = "test code; pedantic style lints are not worth the noise here"
)]

#[expect(
    unreachable_pub,
    reason = "the example and the tests include the new routine as a module"
)]
#[path = "../examples/replace-old-fortran/new_mean.rs"]
mod new_mean;

use new_mean::new_mean;
use ricemath_fortranio::capture::*;
use std::path::{Path, PathBuf};
use std::process::Command;

const CASES: &[u8] = include_bytes!("../examples/replace-old-fortran/cases.rmcase");
const PROGRAM_OUT: &str = include_str!("../examples/replace-old-fortran/program.out");
const OLD_MEAN: &str = include_str!("../examples/replace-old-fortran/old_mean.f90");
const DRIVER: &str = include_str!("../examples/replace-old-fortran/driver.F90");
const NEW_MEAN: &str = include_str!("../examples/replace-old-fortran/new_mean.rs");
const CARGO_COMMAND: &str = "cargo test --offline --locked --test replace_old_fortran";

fn page() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/replace-old-fortran.md");
    std::fs::read_to_string(path).expect("the page exists")
}

/// The fenced code blocks of the page as (language, text).
fn blocks(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in text.lines() {
        match current.as_mut() {
            None => {
                if let Some(lang) = line.strip_prefix("```") {
                    current = Some((lang.trim().to_string(), String::new()));
                }
            }
            Some((lang, body)) => {
                if line == "```" {
                    out.push((lang.clone(), body.clone()));
                    current = None;
                } else {
                    body.push_str(line);
                    body.push('\n');
                }
            }
        }
    }
    out
}

/// Copies the old routine, the driver and the capture module into a new folder and returns it.
fn work_copy(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rfo-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp folder");
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/replace-old-fortran");
    for name in ["old_mean.f90", "driver.F90"] {
        std::fs::copy(example.join(name), dir.join(name)).expect("copy example file");
    }
    let capture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fortran-capture/rm_capture.f90");
    std::fs::copy(capture, dir.join("rm_capture.f90")).expect("copy capture module");
    dir
}

/// The port: the new routine, with an optional error of one bit in TOTAL (for the negative test).
fn port(wrong: bool) -> impl FnMut(&Call) -> Vec<(String, Data)> {
    move |call| {
        let x = call
            .args
            .iter()
            .find(|a| a.name == "X")
            .and_then(|a| a.before_data().ok());
        let Some(Data::Real(x)) = x else {
            return vec![];
        };
        let (mut total, avg) = new_mean(&x);
        if wrong {
            total *= 1.0 + f64::EPSILON;
        }
        vec![
            ("TOTAL".to_string(), Data::Real(vec![total])),
            ("AVG".to_string(), Data::Real(vec![avg])),
        ]
    }
}

#[test]
fn page_commands_record_the_committed_cases() {
    let page = page();
    let shell: Vec<String> = blocks(&page)
        .into_iter()
        .filter(|(lang, _)| lang == "sh")
        .map(|(_, body)| body)
        .collect();
    assert!(!shell.is_empty(), "the page has a shell block");
    let mut script = String::new();
    let mut cargo_lines = 0;
    for line in shell.iter().flat_map(|block| block.lines()) {
        if line.starts_with("cargo ") {
            assert_eq!(line, CARGO_COMMAND, "the page's cargo command");
            cargo_lines += 1;
        } else {
            script.push_str(line);
            script.push('\n');
        }
    }
    assert_eq!(cargo_lines, 1, "the page names the test command once");
    let dir = work_copy("record");
    let status = Command::new("sh")
        .arg("-e")
        .arg("-c")
        .arg(&script)
        .current_dir(&dir)
        .status()
        .expect("sh runs");
    assert!(status.success(), "a command of the page failed:\n{script}");
    let cases = std::fs::read(dir.join("cases.rmcase")).expect("cases written");
    assert!(
        cases == CASES,
        "recorded cases differ from examples/replace-old-fortran/cases.rmcase"
    );
    let out = std::fs::read_to_string(dir.join("recorder.out")).expect("output written");
    assert_eq!(
        out, PROGRAM_OUT,
        "printout differs from examples/replace-old-fortran/program.out"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn replay_of_the_new_routine_gives_equal_results() {
    let mut reader = CaseReader::new(CASES).expect("cases read");
    let report = replay(&mut reader, &Tolerances::default(), port(false)).expect("replay runs");
    assert_eq!(report.calls, 3);
    assert!(report.equal(), "{}", report.to_text());
}

#[test]
fn replay_finds_a_difference_in_one_bit() {
    let mut reader = CaseReader::new(CASES).expect("cases read");
    let report = replay(&mut reader, &Tolerances::default(), port(true)).expect("replay runs");
    assert!(!report.equal(), "a changed bit must be reported");
}

#[test]
fn page_code_blocks_equal_their_files() {
    for (lang, body) in blocks(&page()) {
        match lang.as_str() {
            "fortran" => assert!(
                body == OLD_MEAN || body == DRIVER,
                "a fortran block of the page is not a file of the example:\n{body}"
            ),
            "rust" => assert_eq!(body, NEW_MEAN, "the rust block differs from new_mean.rs"),
            "sh" => {}
            other => panic!("the page has a block with another language: {other:?}"),
        }
    }
}

#[test]
fn page_says_what_the_library_does_not_do() {
    let text = page();
    assert!(
        text.contains("does not translate Fortran"),
        "missing: does not translate Fortran"
    );
    assert!(
        text.contains("does no DATCOM calculation"),
        "missing: does no DATCOM calculation"
    );
}
