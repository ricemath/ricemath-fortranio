//! The check of the user pages: the repository passes, and a page without the footer fails.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fortranio-pages-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("tools")).unwrap();
    std::fs::copy(
        root().join("tools/check_pages.py"),
        dir.join("tools/check_pages.py"),
    )
    .unwrap();
    dir
}

fn run(script: &Path) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .arg(script)
        .output()
        .expect("python3 runs")
}

#[test]
fn repository_pages_pass_the_check() {
    let out = run(&root().join("tools/check_pages.py"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("user pages: ok"));
}

#[test]
fn page_without_the_footer_fails_and_is_named() {
    let dir = scratch("nofooter");
    std::fs::write(dir.join("README.md"), "# Title\n\n## Release notes\n").unwrap();
    let out = run(&dir.join("tools/check_pages.py"));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("README.md: missing: justanyone.com"), "{err}");
}

#[test]
fn page_for_a_user_has_no_work_text() {
    let dir = scratch("banned");
    std::fs::write(dir.join("README.md"), "# T\nSee PLAN.md and dev-001.\n").unwrap();
    let out = run(&dir.join("tools/check_pages.py"));
    let _ = std::fs::remove_dir_all(&dir);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("README.md: not for a user page: PLAN.md"),
        "{err}"
    );
}

#[test]
fn readme_has_the_user_sections() {
    let text = std::fs::read_to_string(root().join("README.md")).unwrap();
    assert!(text.starts_with("# ricemath-fortranio\n"));
    for part in [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Release notes",
    ] {
        assert!(text.contains(part), "{part}");
    }
    assert!(!text.contains("PLAN.md"));
}

// Given the function texts, when read as page sections, then each requested name has a short paragraph.
#[test]
fn plain_words_part_one_has_each_requested_text() -> std::io::Result<()> {
    let page = std::fs::read_to_string(root().join("docs/pages/plain-words/part-1.md"))?;
    let expected: std::collections::BTreeSet<_> = "size count before_data after_data to_bytes new \
        next_call encode_header encode_call equal to_text replay reduce extract parse \
        difference_count to_json compare_text compare_arrays compare_arrays_f32 write resolved \
        check case_titles to_csv expand_tabs fixed_columns read_formatted read_formatted_with \
        write_formatted write_formatted_to trim read_list read_list_with write_list parse_with \
        select get_real get_int get_logical get_text get_complex"
        .split_whitespace()
        .collect();
    let mut found = std::collections::BTreeSet::new();
    let mut paragraphs = std::collections::BTreeSet::new();
    for section in page.split("\n### ").skip(1) {
        let (name, body) = section.split_once('\n').expect("a section has a body");
        assert!(found.insert(name), "repeated heading: {name}");
        let text = body
            .trim()
            .strip_prefix("**In plain words:** ")
            .expect("a section has its label");
        assert!(!text.contains('\n'), "one paragraph: {name}");
        assert!(text.split_whitespace().count() <= 45, "too long: {name}");
        assert!(text.ends_with('.'), "sentence ending: {name}");
        assert!(
            (2..=3).contains(&text.matches('.').count()),
            "sentences: {name}"
        );
        assert!(
            text.chars()
                .all(|c| c.is_ascii_alphabetic() || " ,;.".contains(c)),
            "unexpected symbol or number: {name}"
        );
        assert!(
            [
                "Tells", "Gives", "Finds", "Counts", "Answers", "Turns", "Runs", "Chooses",
                "Reads", "Lists", "Splits", "Writes"
            ]
            .iter()
            .any(|verb| text.starts_with(&format!("{verb} "))),
            "first word is a verb: {name}"
        );
        assert!(
            paragraphs.insert(text.to_ascii_lowercase()),
            "repeated text: {name}"
        );
        assert!(!text.to_ascii_lowercase().contains("compliant"));
    }
    assert_eq!(found, expected);
    assert!(page.contains("](../functions.md)"));
    Ok(())
}

// Given the repository texts, when checked, then coverage and the rejection self-tests pass.
#[test]
fn plain_words_checker_accepts_repository_and_rejects_bad_texts() {
    let out = run(&root().join("tools/check_plain_words.py"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("check_plain_words: ok,"));
}

// Given the completed page and the gate, when inspected, then each requested text and the check are present.
#[test]
fn plain_words_later_row_and_gate_are_registered() -> std::io::Result<()> {
    if !root().join("docs").is_dir() || !root().join("tools").is_dir() {
        return Ok(());
    }
    assert!(!root().join("tools/plain-words-todo/2.txt").exists());
    let page = std::fs::read_to_string(root().join("docs/pages/plain-words/part-2.md"))?;
    let expected = "digits_fixed_f32 digits_fixed_ratio digits_exp_f32 digits_exp_ratio \
        get_array get_array_from parse_real_free parse_real_free_f32 parse_real_field \
        parse_real_field_f32 parse_int_field parse_radix_field parse_logical_field digits_fixed \
        digits_exp bytes position with_max_subrecord write_record as_bytes into_bytes flush_to \
        detect_layout record_bytes offset record record_count read_from for_record remaining seek \
        get complex logical text finish read_fields put put_slice put_complex put_logical put_text \
        parse_layout to_value as_ref";
    let mut found = std::collections::BTreeSet::new();
    let mut paragraphs = std::collections::BTreeSet::new();
    for section in page.split("\n### ").skip(1) {
        let (name, body) = section.split_once('\n').expect("a section has a body");
        assert!(found.insert(name), "repeated heading: {name}");
        let text = body
            .trim()
            .strip_prefix("**In plain words:** ")
            .expect("a section has its label");
        assert!(!text.contains('\n'), "one paragraph: {name}");
        assert!(text.split_whitespace().count() <= 45, "too long: {name}");
        assert!(text.ends_with('.'), "sentence ending: {name}");
        assert!(
            (1..=3).contains(&text.matches('.').count()),
            "sentences: {name}"
        );
        assert!(
            text.chars()
                .all(|c| c.is_ascii_alphabetic() || " ,;.".contains(c)),
            "unexpected symbol or number: {name}"
        );
        assert!(
            [
                "Tells", "Gives", "Finds", "Counts", "Answers", "Turns", "Reads", "Sets", "Saves",
                "Sends", "Moves", "Checks", "Adds"
            ]
            .iter()
            .any(|verb| text.starts_with(&format!("{verb} "))),
            "first word is a verb: {name}"
        );
        assert!(
            paragraphs.insert(text.to_ascii_lowercase()),
            "repeated text: {name}"
        );
        assert!(!text.to_ascii_lowercase().contains("compliant"));
    }
    assert_eq!(found, expected.split_whitespace().collect());
    let out = run(&root().join("tools/check_plain_words.py"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let part = std::fs::read_to_string(root().join("tools/gate.d/96-plain-words.sh"))?;
    assert!(
        part.lines()
            .any(|line| line == "python3 -I tools/check_plain_words.py")
    );
    let gate = std::fs::read_to_string(root().join("tools/gate.sh"))?;
    assert!(gate.contains("for part in tools/gate.d/[0-9][0-9]-*.sh; do"));
    assert!(gate.contains("(. \"./$part\")"));
    Ok(())
}
