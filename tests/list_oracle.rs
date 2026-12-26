//! List-directed output and input, checked against the output of tests/oracle/listout.f90 and
//! tests/oracle/listin.f90 (gfortran).
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]

use ricemath_fortranio::list::{ListOptions, read_list, read_list_with, write_list};
use ricemath_fortranio::value::{Kind, Value, ValueRef};

const OUT: &str = include_str!("data/listout.out");
const IN: &str = include_str!("data/listin.out");

fn hex8(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn hex4(s: &str) -> f32 {
    f32::from_bits(u32::from_str_radix(s, 16).unwrap())
}

fn spec_values(spec: &str) -> Vec<Value> {
    spec.split(';')
        .map(|t| {
            let (k, v) = t.split_once(':').unwrap();
            match k {
                "R8" => Value::Real8(hex8(v)),
                "R4" => Value::Real4(hex4(v)),
                "I4" => Value::Int4(v.parse().unwrap()),
                "I8" => Value::Int(v.parse().unwrap()),
                "L" => Value::Logical(v == "T"),
                "A" => Value::Text(v.to_string()),
                "C8" => {
                    let (a, b) = v.split_once(':').unwrap();
                    Value::Complex8(hex8(a), hex8(b))
                }
                "C4" => {
                    let (a, b) = v.split_once(':').unwrap();
                    Value::Complex4(hex4(a), hex4(b))
                }
                _ => panic!("{t}"),
            }
        })
        .collect()
}

#[test]
fn write_list_matches_gfortran() {
    let mut cases: Vec<(String, Vec<String>)> = Vec::new();
    for line in OUT.lines() {
        if let Some(spec) = line.strip_prefix('#') {
            cases.push((spec.to_string(), vec![]));
        } else {
            cases.last_mut().unwrap().1.push(line.to_string());
        }
    }
    assert!(cases.len() > 100);
    let mut bad = Vec::new();
    for (spec, want) in &cases {
        let vals = spec_values(spec);
        let refs: Vec<ValueRef<'_>> = vals.iter().map(Value::as_ref).collect();
        let got = write_list(&refs, 0);
        if &got != want {
            bad.push(format!("{spec}: want {want:?} got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.join("\n"));
}

fn kinds_of(kind: &str) -> Vec<Kind> {
    match kind {
        "R8" | "R8D" => vec![Kind::Real8; 3],
        "R4" => vec![Kind::Real4; 3],
        "I4" => vec![Kind::Int4; 3],
        "L" => vec![Kind::Logical; 3],
        "A" => vec![Kind::Text(8); 3],
        "C8" => vec![Kind::Complex8; 2],
        "C4" => vec![Kind::Complex4; 2],
        _ => panic!("{kind}"),
    }
}

fn start_values(kind: &str) -> Vec<Value> {
    match kind {
        "R8" | "R8D" => vec![Value::Real8(-99.0); 3],
        "R4" => vec![Value::Real4(-99.0); 3],
        "I4" => vec![Value::Int4(-99); 3],
        "L" => vec![
            Value::Logical(false),
            Value::Logical(true),
            Value::Logical(false),
        ],
        "A" => vec![Value::Text("########".into()); 3],
        "C8" => vec![Value::Complex8(-99.0, -99.0); 2],
        _ => vec![Value::Complex4(-99.0, -99.0); 2],
    }
}

fn expected(kind: &str, vals: &str) -> Vec<Value> {
    if kind == "A" {
        let vals = &format!("{vals:<32}");
        // three items "A:" + 8 characters, joined by '#'
        return (0..3)
            .map(|i| Value::Text(vals[i * 11 + 2..i * 11 + 10].to_string()))
            .collect();
    }
    spec_values(&vals.replace('#', ";"))
}

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Real8(x), Value::Real8(y)) => {
            x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())
        }
        (Value::Real4(x), Value::Real4(y)) => {
            x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())
        }
        (Value::Complex8(p, q), Value::Complex8(r, s)) => {
            same(&Value::Real8(*p), &Value::Real8(*r)) && same(&Value::Real8(*q), &Value::Real8(*s))
        }
        (Value::Complex4(p, q), Value::Complex4(r, s)) => {
            same(&Value::Real4(*p), &Value::Real4(*r)) && same(&Value::Real4(*q), &Value::Real4(*s))
        }
        _ => a == b,
    }
}

#[test]
fn read_list_matches_gfortran() {
    let mut bad = Vec::new();
    let mut n = 0;
    for line in IN.lines() {
        let p: Vec<&str> = line.splitn(4, '|').collect();
        let (input, kind, status, vals) = (p[0], p[1], p[2], p[3]);
        let text = input
            .split('~')
            .map(|r| format!("{r:<40}"))
            .collect::<Vec<_>>()
            .join("\n");
        let kinds = kinds_of(kind);
        let mut out = start_values(kind);
        let opts = ListOptions {
            decimal_comma: kind == "R8D",
        };
        let res = read_list_with(&text, &kinds, &mut out, &opts);
        let want = expected(kind, vals);
        n += 1;
        // After an error with decimal comma gfortran may set a zero for the bad value; those partial values are
        // not compared (the status is).
        if res.is_ok() != (status == "OK") {
            bad.push(format!(
                "{input} {kind}: status want {status} got {:?} {out:?}",
                res.as_ref().err()
            ));
        } else if (res.is_ok() || kind != "R8D") && !out.iter().zip(&want).all(|(a, b)| same(a, b))
        {
            bad.push(format!("{input} {kind}: want {want:?} got {out:?}"));
        }
    }
    assert!(n > 400);
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn null_value_keeps_old_value_and_slash_ends() {
    let mut out = [Value::Real8(-1.0), Value::Real8(-2.0), Value::Real8(-3.0)];
    let set = read_list("2*4,/", &[Kind::Real8; 3], &mut out).unwrap();
    assert_eq!(set, [true, true, false]);
    assert_eq!(
        out,
        [Value::Real8(4.0), Value::Real8(4.0), Value::Real8(-3.0)]
    );
    let mut out = [Value::Int4(7), Value::Int4(8), Value::Int4(9)];
    let set = read_list("1,,3", &[Kind::Int4; 3], &mut out).unwrap();
    assert_eq!(set, [true, false, true]);
    assert_eq!(out[1], Value::Int4(8));
}

#[test]
fn write_list_wraps_at_line_length() {
    let v = [ValueRef::Real8(1.5); 4];
    let r = write_list(&v, 80);
    assert_eq!(r.len(), 2);
    assert!(
        r.iter()
            .all(|l| l.chars().count() <= 80 && l.starts_with(' '))
    );
    let r = write_list(&[ValueRef::Text("abcdef"), ValueRef::Text("ghi")], 8);
    assert_eq!(r, [" abcdef", " ghi"]);
    assert!(write_list(&[], 80).is_empty());
}

#[test]
fn readers_never_panic_on_random_bytes() {
    use ricemath_fortranio::fixed::fixed_columns;
    use ricemath_fortranio::format::{Format, read::read_formatted};
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let alphabet = b" ,;/*()'\"\n\t0123456789.+-eEdDtTfFxX_";
    let formats = [
        "(F6.2,I3,A4,L2)",
        "(2(F5.1,1X),/,BZ,I4,TL3,E8.2)",
        "(BN,3F4.0:,/,I2)",
        "(1P,F8.3,DC,F5.1,T2,A)",
    ];
    let kinds = [
        Kind::Real8,
        Kind::Int4,
        Kind::Text(4),
        Kind::Logical,
        Kind::Complex4,
        Kind::Real4,
    ];
    for round in 0..1500 {
        let len = (next() % 40) as usize;
        let s: String = (0..len)
            .map(|_| {
                let r = next();
                if r % 11 == 0 {
                    char::from((r >> 8) as u8 % 128)
                } else {
                    alphabet[(r >> 8) as usize % alphabet.len()] as char
                }
            })
            .collect();
        let k: Vec<Kind> = (0..(next() % 5) + 1)
            .map(|_| kinds[(next() % 6) as usize])
            .collect();
        let mut out: Vec<Value> = k
            .iter()
            .map(|x| match x {
                Kind::Int4 => Value::Int4(0),
                Kind::Real4 => Value::Real4(0.0),
                Kind::Real8 => Value::Real8(0.0),
                Kind::Complex4 => Value::Complex4(0.0, 0.0),
                Kind::Logical => Value::Logical(false),
                _ => Value::Text("    ".into()),
            })
            .collect();
        let _ = read_list(&s, &k, &mut out);
        let _ = read_list_with(
            &s,
            &k,
            &mut out,
            &ListOptions {
                decimal_comma: true,
            },
        );
        let f = Format::parse(formats[round % formats.len()]).unwrap();
        let recs: Vec<&str> = s.split('\n').collect();
        let mut o2 = Vec::new();
        let _ = read_formatted(&f, &recs, &k, &mut o2);
        let _ = fixed_columns(&s, &[3, 0, 5, 100], round % 2 == 0);
    }
}
