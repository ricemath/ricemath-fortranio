//! The pages in docs/pages: each public function is named, and the examples print what the page shows.
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]

use ricemath_fortranio::format::{Format, write::write_formatted};
use ricemath_fortranio::number::parse_real_free;
use ricemath_fortranio::unformatted::{Endian, RecordEncoder, RecordReader, parse_layout};
use ricemath_fortranio::value::ValueRef;

const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const EXAMPLES: &str = include_str!("../docs/pages/examples.md");

/// The text of the `n`th ```text block of the examples page.
fn output(n: usize) -> String {
    let mut blocks = EXAMPLES.split("```text\n").skip(1);
    let block = blocks.nth(n).expect("output block");
    block.split("```").next().unwrap().to_string()
}

#[test]
fn functions_page_names_each_public_function() {
    let mut missing = Vec::new();
    for file in [
        "lib",
        "capture",
        "compare",
        "fixed",
        "list",
        "number",
        "unformatted",
        "value",
    ] {
        let text = std::fs::read_to_string(format!("src/{file}.rs")).unwrap();
        for line in text.lines() {
            if let Some(rest) = line.trim_start().strip_prefix("pub fn ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !FUNCTIONS.contains(&name) {
                    missing.push(format!("{file}::{name}"));
                }
            }
        }
    }
    for file in std::fs::read_dir("src/format").unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        for line in text.lines() {
            if let Some(rest) = line.trim_start().strip_prefix("pub fn ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !FUNCTIONS.contains(&name) {
                    missing.push(format!("format::{name}"));
                }
            }
        }
    }
    assert!(missing.is_empty(), "not on the functions page: {missing:?}");
}

#[test]
fn example_1_number() {
    let x = parse_real_free("1.5-3").unwrap();
    assert_eq!(format!("{x}\n"), output(0));
}

#[test]
fn example_2_format() {
    let f = Format::parse("(I3,F7.2)").unwrap();
    let records = write_formatted(&f, &[ValueRef::Int(5), ValueRef::Real8(0.5)]).unwrap();
    assert_eq!(format!("{}\n", records[0]), output(1));
}

#[test]
fn example_3_unformatted() {
    let mut e = RecordEncoder::new(Endian::Little);
    e.put_text("ab", 2);
    let specs = parse_layout("2*a1").unwrap();
    let mut r = RecordReader::new(e.as_bytes(), Endian::Little);
    let mut out = String::new();
    for v in r.read_fields(&specs, 10).unwrap() {
        out.push_str(&format!("{v:?}\n"));
    }
    assert_eq!(out, output(2));
}

#[test]
fn readme_example_is_example_1() {
    let readme = include_str!("../README.md");
    assert!(readme.contains("parse_real_free(\"1.5-3\")"));
    assert!(EXAMPLES.contains("parse_real_free(\"1.5-3\")"));
}
