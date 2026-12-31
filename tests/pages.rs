//! The pages in docs/pages: each public function is named, and the examples print what the page shows.

use core::fmt::Write as _;
use ricemath_fortranio::format::{Format, write::write_formatted};
use ricemath_fortranio::number::parse_real_free;
use ricemath_fortranio::unformatted::{Endian, RecordEncoder, RecordReader, parse_layout};
use ricemath_fortranio::value::ValueRef;

const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const EXAMPLES: &str = include_str!("../docs/pages/examples.md");

/// The text of the `n`th `text` code block of the examples page.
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
        let path = file.unwrap().path();
        // Generated forms get their documentation from the plain function.
        if path.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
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
        let _ = writeln!(out, "{v:?}");
    }
    assert_eq!(out, output(2));
}

#[test]
fn readme_example_is_example_1() {
    let readme = include_str!("../README.md");
    assert!(readme.contains("parse_real_free(\"1.5-3\")"));
    assert!(EXAMPLES.contains("parse_real_free(\"1.5-3\")"));
}

#[test]
fn functions_page_explains_words_and_connects_each_group() {
    // Given the function page, when read, then its overview and call links guide each group.
    for heading in [
        "In plain words",
        "Words to know",
        "How the parts fit together",
    ] {
        assert!(FUNCTIONS.contains(&format!("## {heading}\n")), "{heading}");
    }
    for label in ["What you can do with it:", "Who uses it:", "Main topics:"] {
        assert!(FUNCTIONS.contains(&format!("**{label}**")), "{label}");
    }
    for section in FUNCTIONS.split("\n### ").skip(1) {
        let body = section.split("\n## ").next().unwrap();
        assert!(
            body.contains("**How it fits:**"),
            "{}",
            body.lines().next().unwrap()
        );
        assert!(body.contains("](#"), "missing call link");
        assert!(
            body.contains("https://en.wikipedia.org/wiki/"),
            "missing reading link"
        );
    }
    assert!(
        FUNCTIONS
            .split("## Small helpers")
            .nth(1)
            .unwrap()
            .contains("**How it fits:**")
    );
    for link in FUNCTIONS.split("](#").skip(1) {
        let anchor = link.split(')').next().unwrap();
        assert!(
            FUNCTIONS.contains(&format!("<a id=\"{anchor}\"></a>")),
            "{anchor}"
        );
    }
}

#[test]
fn functions_page_shows_an_accessible_local_svg() {
    // Given the call map, when embedded in the page, then it has alt text and safe SVG content.
    let image = FUNCTIONS.split("](../images/").nth(1).expect("local image");
    let filename = image.split(')').next().unwrap();
    assert!(
        std::path::Path::new(filename)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"))
    );
    assert!(FUNCTIONS.contains("![Call paths"));
    let svg = std::fs::read_to_string(format!("docs/images/{filename}")).unwrap();
    assert!(svg.len() <= 40 * 1024);
    assert!(svg.contains("<title>") && svg.contains("<desc>"));
    assert!(svg.contains("illustration, not to scale"));
    for forbidden in ["<script", "href=", "@font-face", "<foreignObject", " on"] {
        assert!(!svg.contains(forbidden), "{forbidden}");
    }
}
