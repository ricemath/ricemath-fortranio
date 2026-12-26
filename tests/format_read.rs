//! Reading records with a FORMAT.
#![expect(clippy::pedantic, reason = "test and port code; pedantic style lints are not worth the noise here")]

use ricemath_fortranio::fixed::fixed_columns;
use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::read::{ReadOptions, read_formatted, read_formatted_with};
use ricemath_fortranio::value::{ErrorKind, Kind, Value};

fn rd(
    f: &str,
    recs: &[&str],
    kinds: &[Kind],
) -> Result<Vec<Value>, ricemath_fortranio::value::Error> {
    let mut out = Vec::new();
    read_formatted(&Format::parse(f).unwrap(), recs, kinds, &mut out).map(|()| out)
}

#[test]
fn f_without_point_and_exponent_without_letter() {
    let v = rd("(F6.2/F5.0)", &["1234", "12+3"], &[Kind::Real8; 2]).unwrap();
    assert_eq!(v, [Value::Real8(12.34), Value::Real8(12000.0)]);
}

#[test]
fn short_record_pad_yes_and_no() {
    let v = rd("(I5,I5)", &["12"], &[Kind::Int4; 2]).unwrap();
    assert_eq!(v, [Value::Int4(12), Value::Int4(0)]);
    let mut out = Vec::new();
    let f = Format::parse("(I5)").unwrap();
    let e = read_formatted_with(
        &f,
        &["12"],
        &[Kind::Int4],
        &mut out,
        &ReadOptions { pad: false },
    )
    .unwrap_err();
    assert_eq!(e.kind, ErrorKind::EndOfInput);
}

#[test]
fn positions_blanks_and_reversion() {
    let v = rd("(T4,I2,TL3,I1,TR1,BZ,I3)", &["123456789"], &[Kind::Int4; 3]).unwrap();
    assert_eq!(v, [Value::Int4(45), Value::Int4(3), Value::Int4(567)]);
    let v = rd("(I2)", &["11", "22", "33"], &[Kind::Int8; 3]).unwrap();
    assert_eq!(v, [Value::Int(11), Value::Int(22), Value::Int(33)]);
    let v = rd("(BZ,I3,BN,I3)", &["1 2 3 "], &[Kind::Int4; 2]).unwrap();
    assert_eq!(v, [Value::Int4(102), Value::Int4(3)]);
    let v = rd("(2X,F4.1,:,/,F4.1)", &["  1.5 9", "x"], &[Kind::Real4]).unwrap();
    assert_eq!(v, [Value::Real4(1.5)]);
}

#[test]
fn scale_text_logical_complex_decimal_comma() {
    let v = rd("(1P,F5.0)", &["  2.5"], &[Kind::Real8]).unwrap();
    assert_eq!(v, [Value::Real8(0.25)]);
    let v = rd(
        "(L3,A3,A6)",
        &["  Tabcdefghi"],
        &[Kind::Logical, Kind::Text(2), Kind::Text(8)],
    )
    .unwrap();
    assert_eq!(
        v,
        [
            Value::Logical(true),
            Value::Text("bc".into()),
            Value::Text("defghi  ".into())
        ]
    );
    let v = rd("(2F4.1)", &["1.5 2.5"], &[Kind::Complex8]).unwrap();
    assert_eq!(v, [Value::Complex8(1.5, 2.5)]);
    let v = rd("(DC,F4.1)", &["1,5 "], &[Kind::Real8]).unwrap();
    assert_eq!(v, [Value::Real8(1.5)]);
    let v = rd("(Z4,B4)", &["ff  1010"], &[Kind::Int4; 2]).unwrap();
    assert_eq!(v, [Value::Int4(255), Value::Int4(10)]);
}

#[test]
fn errors_name_record_column_descriptor() {
    let e = rd(
        "(I2/I3,F5.1)",
        &["12", "  1x.5"],
        &[Kind::Int4, Kind::Int4, Kind::Real8],
    )
    .unwrap_err();
    assert_eq!(e.kind, ErrorKind::BadNumber);
    assert!(
        e.reason.contains("record 2") && e.reason.contains("column 4") && e.reason.contains("F5.1"),
        "{}",
        e.reason
    );
    assert_eq!(
        rd("(I2)", &[], &[Kind::Int4]).unwrap_err().kind,
        ErrorKind::EndOfInput
    );
    assert_eq!(
        rd("(F4.1)", &["1.0"], &[Kind::Int4]).unwrap_err().kind,
        ErrorKind::Mismatch
    );
    assert_eq!(
        rd("(1X)", &["1"], &[Kind::Int4]).unwrap_err().kind,
        ErrorKind::NoData
    );
    assert_eq!(
        rd("(I0)", &["1"], &[Kind::Int4]).unwrap_err().kind,
        ErrorKind::Unsupported
    );
}

#[test]
fn card_columns() {
    assert_eq!(
        fixed_columns("  12  3.5abc", &[4, 2, 3], false),
        ["  12", "  ", "3.5"]
    );
    assert_eq!(fixed_columns("1\t2", &[8, 1], true), ["1       ", "2"]);
    assert_eq!(fixed_columns("1\t2", &[2, 1], false), ["1\t", "2"]);
    assert_eq!(fixed_columns("", &[2, 0], false), ["", ""]);
}
