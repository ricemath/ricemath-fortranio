//! Writing with FORMAT, checked against the output of tests/oracle/fmtwrite.f90 (gfortran).
#![expect(clippy::pedantic, reason = "test and port code; pedantic style lints are not worth the noise here")]

use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::write::write_formatted;
use ricemath_fortranio::value::ValueRef;

const DATA: &str = include_str!("data/fmtwrite.out");

enum Owned {
    I4(i32),
    I8(i64),
    R4(f32),
    R8(f64),
    L(bool),
    A(String),
}

fn parse_values(spec: &str) -> Vec<Owned> {
    if spec == "NONE" {
        return vec![];
    }
    spec.split(';')
        .map(|t| {
            let (k, v) = t.split_once(':').unwrap();
            match k {
                "I4" => Owned::I4(v.parse().unwrap()),
                "I8" => Owned::I8(v.parse().unwrap()),
                "R4" => Owned::R4(f32::from_bits(u32::from_str_radix(v, 16).unwrap())),
                "R8" => Owned::R8(f64::from_bits(u64::from_str_radix(v, 16).unwrap())),
                "L" => Owned::L(v == "T"),
                "A" => Owned::A(v.to_string()),
                _ => panic!("{t}"),
            }
        })
        .collect()
}

#[test]
fn write_formatted_matches_gfortran() {
    // group the lines by (format, values): index 1 starts a group
    let mut cases: Vec<(String, String, Option<Vec<String>>)> = Vec::new();
    for line in DATA.lines() {
        let p: Vec<&str> = line.splitn(4, '|').collect();
        if p[2] == "ERR" {
            cases.push((p[0].into(), p[1].into(), None));
        } else if p[2] == "1" {
            cases.push((p[0].into(), p[1].into(), Some(vec![p[3].into()])));
        } else {
            cases
                .last_mut()
                .unwrap()
                .2
                .as_mut()
                .unwrap()
                .push(p[3].into());
        }
    }
    let mut bad = Vec::new();
    for (f, spec, want) in &cases {
        let fmt = match Format::parse(&format!("({f})")) {
            Ok(x) => x,
            Err(_) if want.is_none() => continue,
            Err(e) => {
                bad.push(format!("PARSE {f}: {e}"));
                continue;
            }
        };
        let owned = parse_values(spec);
        let vals: Vec<ValueRef> = owned
            .iter()
            .map(|o| match o {
                Owned::I4(v) => ValueRef::Int4(*v),
                Owned::I8(v) => ValueRef::Int(*v),
                Owned::R4(v) => ValueRef::Real4(*v),
                Owned::R8(v) => ValueRef::Real8(*v),
                Owned::L(v) => ValueRef::Logical(*v),
                Owned::A(v) => ValueRef::Text(v),
            })
            .collect();
        let got = write_formatted(&fmt, &vals).ok();
        if got != *want {
            bad.push(format!("{f} | {spec} | want {want:?} got {got:?}"));
        }
    }
    let n = cases.len();
    assert!(DATA.lines().count() >= 3000);
    if !bad.is_empty() {
        let shown: Vec<_> = bad
            .iter()
            .take(std::env::var("FW_SHOW").map_or(60, |v| v.parse().unwrap()))
            .cloned()
            .collect();
        panic!("{} of {n} differ:\n{}", bad.len(), shown.join("\n"));
    }
}
