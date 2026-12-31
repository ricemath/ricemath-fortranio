//! Tests of the command line tool.
use std::process::Command;

fn data(name: &str) -> String {
    format!(
        "{}/../tests/data/compare/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn run(args: &[&str]) -> (i32, String) {
    let run = Command::new(env!("CARGO_BIN_EXE_fortranio-compare"))
        .args(args)
        .output();
    assert!(run.is_ok(), "the tool did not start: {run:?}");
    let Ok(out) = run else {
        return (-1, String::new());
    };
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn changed_digit_gives_1() {
    let (a, b) = (data("table_a.txt"), data("table_b.txt"));
    let (code, out) = run(&[&a, &b, "--abs", "1e-9"]);
    assert_eq!(code, 1);
    assert!(out.contains("3.75000 vs 3.76000"), "{out}");
    assert!(out.contains("A line 5 column 18"), "{out}");
}

#[test]
fn rules_make_it_equal_and_json() {
    let (a, b, r) = (data("table_a.txt"), data("table_b.txt"), data("rules.txt"));
    let (code, out) = run(&[
        &a, &b, "--abs", "0.1", "--rel", "1e-9", "--rules", &r, "--json",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("{\"equal\":true"));
}

#[test]
fn errors_give_2() {
    assert_eq!(run(&["only_one"]).0, 2);
    assert_eq!(run(&["/no/such/a", "/no/such/b"]).0, 2);
    let a = data("table_a.txt");
    assert_eq!(run(&[&a, &a, "--abs"]).0, 2);
    assert_eq!(run(&[&a, &a, "--abs", "x"]).0, 2);
    assert_eq!(run(&[&a, &a, "--bogus"]).0, 2);
    assert_eq!(run(&[&a, &a]).0, 0);
}
