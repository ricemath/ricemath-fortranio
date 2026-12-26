//! Writing with FORMAT: examples of the rules, errors, limits and a fuzz test with a fixed seed.
//! The examples were also made with gfortran 15 (see tests/oracle/fmtwrite.f90 for the full comparison).
#![expect(
    clippy::std_instead_of_core,
    reason = "test code: unwrap, indexing and casts stop a failing test at once"
)]
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]

use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::write::{write_formatted, write_formatted_to};
use ricemath_fortranio::value::{ErrorKind, ValueRef};
fn w(f: &str, v: &[ValueRef<'_>]) -> Vec<String> {
    write_formatted(&Format::parse(f).unwrap(), v).unwrap()
}

fn one(f: &str, x: f64) -> String {
    let r = w(f, &[ValueRef::Real8(x)]);
    assert_eq!(r.len(), 1);
    r[0].clone()
}

#[test]
fn width_and_leading_zero() {
    assert_eq!(one("(F8.2)", 1e10), "********");
    assert_eq!(one("(F4.3)", 0.5), ".500");
    assert_eq!(one("(F3.2)", -0.5), "***");
    assert_eq!(one("(F0.3)", 0.5), ".500");
    assert_eq!(one("(F8.2)", -2.25e-101), "   -0.00");
}

#[test]
fn exponent_forms() {
    assert_eq!(one("(E12.4)", 0.05), "  0.5000E-01");
    assert_eq!(one("(1PE13.4)", -2.25e-101), "  -2.2500-101");
    assert_eq!(one("(E12.4E3)", 0.05), " 0.5000E-001");
    assert_eq!(one("(E12.4E1)", 1e10), "************");
    assert_eq!(one("(EN14.3)", -2.25e-101), "   -22.500-102");
    assert_eq!(one("(ES12.3)", 1234.5), "   1.234E+03");
}

#[test]
fn scale_factor() {
    assert_eq!(one("(2PF8.2)", 1.234), "  123.40");
    assert_eq!(one("(2PF8.2,F8.2)", 1.234), "  123.40");
    let r = w(
        "(1PF8.2,F8.2)",
        &[ValueRef::Real8(1.5), ValueRef::Real8(1.5)],
    );
    assert_eq!(r, ["   15.00   15.00"]);
}

#[test]
fn g_descriptor() {
    assert_eq!(one("(G12.4)", 1.5), "   1.500    ");
    assert_eq!(one("(G12.4)", 1e10), "  0.1000E+11");
    assert_eq!(one("(G12.4E3)", 1.5), "  1.500     ");
    let r = w("(G6.2)", &[ValueRef::Logical(true)]);
    assert_eq!(r, ["     T"]);
}

#[test]
fn special_values_and_integers() {
    assert_eq!(one("(F8.2)", f64::INFINITY), "Infinity");
    assert_eq!(one("(F6.2)", f64::NEG_INFINITY), "  -Inf");
    assert_eq!(one("(F6.2)", f64::NAN), "   NaN");
    assert_eq!(w("(Z8)", &[ValueRef::Int4(-1)]), ["FFFFFFFF"]);
    assert_eq!(w("(Z16)", &[ValueRef::Int(-1)]), ["FFFFFFFFFFFFFFFF"]);
    assert_eq!(
        w("(SP,I4,SS,I4)", &[ValueRef::Int(5), ValueRef::Int(5)]),
        ["  +5   5"]
    );
    assert_eq!(w("(I5.3)", &[ValueRef::Int(-5)]), [" -005"]);
}

#[test]
fn records_and_reversion() {
    let v: Vec<ValueRef<'_>> = (1..=5).map(ValueRef::Int).collect();
    assert_eq!(w("(2I3)", &v), ["  1  2", "  3  4", "  5"]);
    assert_eq!(w("(I2,(I3,1X))", &v), [" 1  2", "  3", "  4", "  5"]);
    assert_eq!(w("(I3,/)", &v[..1]), ["  1", ""]);
    assert_eq!(w("(I3,:,'x')", &v[..1]), ["  1"]);
    assert_eq!(w("(I3,2X,I3,T1,'ab')", &v[..2]), ["ab1    2"]);
    assert_eq!(w("(I3,TL2,I3)", &v[..2]), ["   2"]);
    assert_eq!(w("(*(I2))", &v), [" 1 2 3 4 5"]);
}

#[test]
fn errors() {
    let e = write_formatted(&Format::parse("('abc')").unwrap(), &[ValueRef::Int(1)]).unwrap_err();
    assert_eq!(e.kind, ErrorKind::NoData);
    let e = write_formatted(
        &Format::parse("(I3,'x')").unwrap(),
        &[ValueRef::Int(1), ValueRef::Int(2)],
    );
    assert!(e.is_ok());
    let e = write_formatted(&Format::parse("(F8.2)").unwrap(), &[ValueRef::Int(1)]).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Mismatch);
    let e = write_formatted(&Format::parse("(I3)").unwrap(), &[ValueRef::Real8(1.0)]).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Mismatch);
    let e = write_formatted(&Format::parse("(I3.4)").unwrap(), &[ValueRef::Int(1)]).unwrap_err();
    assert_eq!(e.kind, ErrorKind::BadFormat);
    let e = write_formatted(&Format::parse("(100000(100000(100000/)))").unwrap(), &[]).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Limit);
    let mut s = String::new();
    write_formatted_to(&Format::parse("(I2)").unwrap(), &[ValueRef::Int(1)], &mut s).unwrap();
    assert_eq!(s, " 1\n");
}

#[test]
fn fuzz_never_panics() {
    let alphabet: Vec<char> = "IFEDGLAXTRSPNZOBC0123456789.,/:()'* -+HKQ"
        .chars()
        .collect();
    let mut seed: u64 = 0x2026_1225;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize
    };
    let vals = [
        ValueRef::Int(-7),
        ValueRef::Int4(12),
        ValueRef::Real8(-1234.5678),
        ValueRef::Real4(0.001),
        ValueRef::Real8(f64::NAN),
        ValueRef::Real8(1e300),
        ValueRef::Complex8(1.0, -2.0),
        ValueRef::Logical(true),
        ValueRef::Text("text"),
    ];
    let mut parsed = 0;
    for _ in 0..3000 {
        let n = 1 + next() % 14;
        let f: String = std::iter::once('(')
            .chain((0..n).map(|_| alphabet[next() % alphabet.len()]))
            .chain(std::iter::once(')'))
            .collect();
        if let Ok(fmt) = Format::parse(&f) {
            parsed += 1;
            let k = next() % vals.len();
            let _ = write_formatted(&fmt, &vals[k..]);
            let _ = write_formatted(&fmt, &vals);
        }
    }
    assert!(parsed > 50, "{parsed}");
}
