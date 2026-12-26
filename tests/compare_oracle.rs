//! Number-aware compare: forms written by gfortran (tests/oracle/compare.f90), hand-made pairs in
//! tests/data/compare/, edge cases, a fixed-seed fuzz test and a size test.
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]

use ricemath_fortranio::compare::{
    DiffKind, Options, Rules, compare_arrays, compare_arrays_f32, compare_text,
};

const FORMS: &str = include_str!("data/compare.out");
const TABLE_A: &str = include_str!("data/compare/table_a.txt");
const TABLE_B: &str = include_str!("data/compare/table_b.txt");
const RULES: &str = include_str!("data/compare/rules.txt");

fn tight() -> Options {
    Options {
        rel_tol: 1e-14,
        nan_equal: true,
        ..Options::default()
    }
}

#[test]
fn forms_of_gfortran_agree() {
    let mut records = 0;
    for line in FORMS.lines() {
        let f: Vec<&str> = line.split('|').collect();
        assert_eq!(f.len(), 5, "{line}");
        for k in 1..4 {
            let r = compare_text(f[0], f[k], &tight());
            assert!(r.equal, "{} vs {}: {}", f[0], f[k], r.to_text());
            assert_eq!(r.compared, 1);
        }
        // The F20.3 form agrees only to its printed digits.
        let opts = Options {
            printed_digits: true,
            nan_equal: true,
            ..Options::default()
        };
        let r = compare_text(f[0], f[4], &opts);
        assert!(r.equal, "{} vs {}: {}", f[0], f[4], r.to_text());
        records += 1;
    }
    assert_eq!(records, 16);
}

#[test]
fn number_forms_only() {
    // Given outputs that differ only in number form, then they are equal within the tolerance.
    let opts = Options {
        rel_tol: 1e-12,
        ..Options::default()
    };
    let r = compare_text(
        "x = 0.1000E+01 y=2.5D0 z=1.5-3\n",
        "x = 1.00000 y=2.5 z=1.5E-3\n",
        &opts,
    );
    assert!(r.equal, "{}", r.to_text());
    assert_eq!(r.compared, 3);
    assert_eq!(r.equal_bits, 3);
}

#[test]
fn changed_digit_is_named() {
    let rules = Rules::parse("ignore line Date:*").unwrap();
    let r = compare_text(
        TABLE_A,
        TABLE_B,
        &Options {
            abs_tol: 1e-9,
            rules,
            ..Options::default()
        },
    );
    assert!(!r.equal);
    let d = r
        .differences
        .iter()
        .find(|d| d.kind == DiffKind::Number)
        .unwrap();
    assert_eq!(
        (d.place.line_a, d.place.column_a, d.place.index),
        (5, 18, 3)
    );
    assert_eq!((d.a.as_str(), d.b.as_str()), ("3.75000", "3.76000"));
    let want = "DIFFERENT\n\
numbers compared: 6; equal bits: 5; within tolerance: 0; outside tolerance: 1\n\
text differences: 0; lines only in A: 0; lines only in B: 0\n";
    assert!(r.to_text().starts_with(want), "{}", r.to_text());
    assert!(r.to_json().contains("\"outside\":1"));
}

#[test]
fn rule_ignores_the_date() {
    let rules = Rules::parse(RULES).unwrap();
    let opts = Options {
        abs_tol: 1e-4,
        rules,
        ..Options::default()
    };
    let r = compare_text(TABLE_A, TABLE_B, &opts);
    // Only the changed digit is left.
    assert_eq!(r.text_differences, 0);
    assert_eq!(r.outside, 1);
    let ok = compare_text(TABLE_A, &TABLE_B.replace("3.76", "3.75"), &opts);
    assert!(ok.equal, "{}", ok.to_text());
    // Without the rule the date line differs.
    let r = compare_text(
        TABLE_A,
        &TABLE_B.replace("3.76", "3.75"),
        &Options {
            abs_tol: 1e-4,
            ..Options::default()
        },
    );
    assert!(!r.equal);
}

#[test]
fn rules_ranges_columns_headings() {
    let rules = Rules::parse(
        "# comment\nignore from BEGIN* to END\nafter Part B abs 0.5\ncolumn 2 abs 0.1\n",
    )
    .unwrap();
    let opts = Options {
        rules,
        ..Options::default()
    };
    let a = "BEGIN time 1\nx 99\nEND\nPart A\n1 1.0 2.0\nPart B\n1 1.0 2.0\n";
    let b = "BEGIN time 2\ny 98\nEND\nPart A\n1 1.0 2.0\nPart B\n1 1.4 2.4\n";
    let r = compare_text(a, b, &opts);
    // Part A: all exact. Part B: column 2 has rel 0.1 (0.0..), 1.0 vs 1.4 is out; third number abs 0.5 is in.
    assert_eq!(r.outside, 1, "{}", r.to_text());
    assert_eq!(r.differences[0].place.line_a, 7);
    assert_eq!(r.differences[0].place.index, 2);
    assert_eq!(r.within_tolerance, 1);
}

#[test]
fn rules_errors() {
    for bad in [
        "nothing",
        "ignore",
        "ignore line",
        "ignore from x",
        "column x",
        "column 0",
        "column 1 abs",
        "column 1 abs -1",
        "after abs 1",
        "column 1 foo 2",
    ] {
        assert!(Rules::parse(bad).is_err(), "{bad}");
    }
    assert_eq!(Rules::parse("").unwrap(), Rules::default());
}

#[test]
fn fortran_forms() {
    let o = Options::default();
    // Repeat counts count as values; asterisks are "no value".
    let r = compare_text("3*1.5 ***\n", "1.5 1.5 1.5 ****\n", &o);
    assert!(r.equal, "{}", r.to_text());
    assert_eq!(r.compared, 4);
    assert!(!compare_text("***\n", "1.0\n", &o).equal);
    // Inf, NaN.
    assert!(compare_text("Inf -Infinity\n", "inf -inf\n", &o).equal);
    assert!(!compare_text("Inf\n", "-Inf\n", &o).equal);
    assert!(!compare_text("NaN\n", "NaN\n", &o).equal);
    assert!(
        compare_text(
            "NaN\n",
            "nan\n",
            &Options {
                nan_equal: true,
                ..o.clone()
            }
        )
        .equal
    );
    // -0 agrees with 0.
    let r = compare_text("-0.0\n", "0.0\n", &o);
    assert!(r.equal);
    assert_eq!(r.within_tolerance, 1);
    // Words that hold digits are text.
    assert!(!compare_text("x1\n", "x2\n", &o).equal);
    assert!(compare_text("T 1.0\n", "T   1.0\n", &o).equal);
    assert!(
        !compare_text(
            "a  b 1\n",
            "a b 1\n",
            &Options {
                exact_blanks: true,
                ..o.clone()
            }
        )
        .equal
    );
    assert!(compare_text("a  b 1\n", "a b 1\n", &o).equal);
    assert!(!compare_text("ab 1\n", "a b 1\n", &o).equal);
    // A huge repeat count is text, not an allocation.
    let _ = compare_text("99999999999*1.0\n", "1.0\n", &o);
}

#[test]
fn tolerances() {
    let abs = Options {
        abs_tol: 0.1,
        ..Options::default()
    };
    assert!(compare_text("1.00\n", "1.05\n", &abs).equal);
    assert!(!compare_text("1.00\n", "1.20\n", &abs).equal);
    let rel = Options {
        rel_tol: 1e-3,
        ..Options::default()
    };
    assert!(compare_text("1000.0\n", "1000.9\n", &rel).equal);
    assert!(!compare_text("1000.0\n", "1002.0\n", &rel).equal);
    let pd = Options {
        printed_digits: true,
        ..Options::default()
    };
    assert!(compare_text("0.33\n", "0.3333\n", &pd).equal);
    assert!(compare_text("0.33\n", "0.34\n", &pd).equal);
    assert!(!compare_text("0.33\n", "0.35\n", &pd).equal);
    assert!(compare_text("1.5E+03\n", "1.4E+03\n", &pd).equal);
    assert!(!compare_text("1.5E+03\n", "1.3E+03\n", &pd).equal);
    assert!(!compare_text("0.33\n", "0.3333\n", &Options::default()).equal);
}

#[test]
fn largest_differences() {
    let r = compare_text(
        "1.0 100.0\n2.0 3.0\n",
        "1.5 100.5\n2.0 3.0\n",
        &Options {
            abs_tol: 1.0,
            ..Options::default()
        },
    );
    assert!(r.equal);
    let a = r.max_abs.unwrap();
    assert!((a.value - 0.5).abs() < 1e-12);
    let rel = r.max_rel.unwrap();
    assert_eq!((rel.place.line_a, rel.place.index), (1, 1));
    assert_eq!(r.within_tolerance, 2);
    assert_eq!(r.equal_bits, 2);
}

#[test]
fn extra_lines_are_found() {
    let a = "h 1\nx 1 2\nextra 5\ny 3\nz 4\n";
    let b = "h 1\nx 1 2\ny 3\nz 4\n";
    let r = compare_text(a, b, &Options::default());
    assert_eq!(
        (r.only_a, r.only_b, r.outside),
        (1, 0, 0),
        "{}",
        r.to_text()
    );
    assert_eq!(r.differences[0].kind, DiffKind::OnlyA);
    assert_eq!(r.differences[0].place.line_a, 3);
    // Same text parts and same count of numbers match, whatever the numbers are.
    let r = compare_text("a 1\nb 2\nc 3\n", "b 2\nc 4\n", &Options::default());
    assert_eq!(
        (r.only_a, r.only_b, r.outside),
        (1, 0, 1),
        "{}",
        r.to_text()
    );
    // Over the work limit: line by line, with a note.
    let r = compare_text(
        "a 1\nq 1\nz\nc 3\n",
        "r\nc 3\n",
        &Options {
            work_limit: 1,
            ..Options::default()
        },
    );
    assert!(r.note.is_some());
    assert!(!r.equal);
    // Empty inputs.
    assert!(compare_text("", "", &Options::default()).equal);
    assert_eq!(compare_text("", "1\n", &Options::default()).only_b, 1);
}

#[test]
fn arrays() {
    let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let mut b = a;
    b[4] = f64::from_bits(5.0f64.to_bits() + 3);
    let r = compare_arrays(&a, &b, &[2, 3], &Options::default()).unwrap();
    assert!(!r.equal);
    assert_eq!(r.differences[0].place.subscripts, vec![1, 3]);
    assert_eq!(r.differences[0].ulps, Some(3));
    assert_eq!(r.max_ulps, 3);
    let r = compare_arrays(
        &a,
        &b,
        &[2, 3],
        &Options {
            rel_tol: 1e-12,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(r.equal);
    assert_eq!((r.within_tolerance, r.equal_bits), (1, 5));
    assert!(compare_arrays(&a, &b, &[2, 2], &Options::default()).is_err());
    assert!(compare_arrays(&a, &b, &[usize::MAX, 2], &Options::default()).is_err());
    let r = compare_arrays_f32(
        &[1.0, -0.0],
        &[f32::from_bits(1.0f32.to_bits() + 1), 0.0],
        &[2],
        &Options::default(),
    )
    .unwrap();
    assert_eq!(r.differences.len(), 1);
    assert_eq!(r.differences[0].ulps, Some(1));
    assert_eq!(r.within_tolerance, 1);
    assert!(
        compare_arrays(&[f64::NAN], &[f64::NAN], &[1], &Options::default()).is_ok_and(|r| !r.equal)
    );
    assert!(compare_arrays(&[], &[], &[], &Options::default()).is_err());
}

#[test]
fn json_is_valid_looking() {
    let r = compare_text("a\"b 1\n", "a\"b 2\nx\n", &Options::default());
    let j = r.to_json();
    assert!(j.starts_with('{') && j.ends_with('}'));
    assert!(j.contains("\"kind\":\"number\""));
    let r = compare_text("1\n", "\u{1}\n", &Options::default());
    assert!(r.to_json().contains("\\u0001") || !r.differences.is_empty());
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

#[test]
fn fuzz_never_panics() {
    let alphabet: Vec<char> = "0123456789.+-eEdDqQ* \tnNaAiIfF\n\r\u{e9}\u{1}x=_,"
        .chars()
        .collect();
    let mut g = Lcg(20261225);
    let opts = Options {
        printed_digits: true,
        abs_tol: 1e-3,
        rules: Rules::parse("ignore line x*\ncolumn 1 abs 1\nafter e abs 1\n").unwrap(),
        ..Options::default()
    };
    for _ in 0..3000 {
        let mut mk = || {
            let n = (g.next() % 80) as usize;
            (0..n)
                .map(|_| alphabet[(g.next() as usize) % alphabet.len()])
                .collect::<String>()
        };
        let (a, b) = (mk(), mk());
        let _ = compare_text(&a, &b, &opts);
        let _ = compare_text(&a, &a, &Options::default()).equal;
        let _ = Rules::parse(&a);
        let r = compare_text(
            &a,
            &b,
            &Options {
                work_limit: 3,
                exact_blanks: true,
                ..Options::default()
            },
        );
        let _ = (r.to_text(), r.to_json());
    }
    let vals = [
        0.0,
        -0.0,
        1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN_POSITIVE,
        5e-324,
    ];
    for _ in 0..500 {
        let a: Vec<f64> = (0..4)
            .map(|_| vals[(g.next() as usize) % vals.len()])
            .collect();
        let b: Vec<f64> = (0..4)
            .map(|_| vals[(g.next() as usize) % vals.len()])
            .collect();
        let r = compare_arrays(&a, &b, &[2, 2], &opts).unwrap();
        let _ = (r.to_text(), r.to_json());
    }
}

#[test]
fn twenty_megabytes_are_fast() {
    let mut line = String::new();
    for k in 0..20 {
        line.push_str(&format!(
            "{:3} {:.6E} n={} 3*1.5 abc\n",
            k,
            1.0 + f64::from(k) / 7.0,
            k
        ));
    }
    let n = (20 * 1024 * 1024) / line.len() + 1;
    let a = line.repeat(n);
    let b = a.clone();
    assert!(a.len() >= 20 * 1024 * 1024);
    let start = std::time::Instant::now();
    let r = compare_text(
        &a,
        &b,
        &Options {
            rel_tol: 1e-9,
            ..Options::default()
        },
    );
    let took = start.elapsed();
    assert!(r.equal);
    assert!(r.compared > 1_000_000);
    assert!(took.as_secs() < 10, "took {took:?}");
}
