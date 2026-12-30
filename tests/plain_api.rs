//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//!
// not here: replay_report: a second form of replay, compared in tests/capture.rs
// not here: after_data, before_data, count, equal, extract, next_call, reduce, replay, to_bytes, to_text: the capture
// calls need a recorded file; tests/capture.rs compares them bit for bit
// not here: flush_to, read_from, records_free, records_new, records_next, writer_bytes, writer_free, writer_new,
// writer_write, format_free, format_parse, format_read, format_write, list_read, list_write: C exports, tested by
// capi/tests/smoke.c; the Rust calls under them are pinned here
// not here: expand_tabs: pinned below; fixed_columns is a second form that the tests of tests/format_read.rs cover

#![cfg(feature = "std")]

use core::fmt::Debug;
use ricemath_fortranio::capture::{
    Arg, Call, Dir, Kind as CaptureKind, encode_call, encode_header,
};
use ricemath_fortranio::compare::{Options, compare_arrays, compare_text};
use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::read::read_formatted;
use ricemath_fortranio::format::write::{write_formatted, write_formatted_to};
use ricemath_fortranio::list::{read_list, write_list};
use ricemath_fortranio::number::*;
use ricemath_fortranio::unformatted::*;
use ricemath_fortranio::value::{Kind, Value, ValueRef};
use ricemath_fortranio::{fixed::expand_tabs, trim};
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

const LE4: Layout = Layout {
    marker: MarkerSize::Four,
    endian: Endian::Little,
};

fn write_fmt(
    format: &str,
    values: &[ValueRef<'_>],
) -> Result<Vec<String>, ricemath_fortranio::value::Error> {
    Format::parse(format).and_then(|f| write_formatted(&f, values))
}

fn write_fmt_to(
    format: &str,
    values: &[ValueRef<'_>],
) -> Result<String, ricemath_fortranio::value::Error> {
    let mut out = String::new();
    Format::parse(format).and_then(|f| write_formatted_to(&f, values, &mut out))?;
    Ok(out)
}

fn read_fmt(
    format: &str,
    records: &[&str],
    kinds: &[Kind],
) -> Result<Vec<Value>, ricemath_fortranio::value::Error> {
    let mut out = Vec::new();
    Format::parse(format).and_then(|f| read_formatted(&f, records, kinds, &mut out))?;
    Ok(out)
}

fn record_bytes() -> Vec<u8> {
    let mut writer = RecordWriter::new(LE4).with_max_subrecord(8);
    writer.write_record(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    writer.write_record(&[]);
    writer.into_bytes()
}

fn fields() -> Result<Vec<Value>, UnformattedError> {
    let mut enc = RecordEncoder::new(Endian::Little);
    enc.put(1.234_567_890_123_456_f64)
        .put(-7_i32)
        .put_slice(&[0.1_f32, 2.7])
        .put_complex(1.5_f64, -2.25)
        .put_text("abc", 5);
    enc.put_logical(4, true)?;
    let bytes = enc.into_bytes();
    let mut reader = RecordReader::new(&bytes, Endian::Little);
    let specs = parse_layout("r8,i4,2*r4,c8,a5,l4")?;
    reader.read_fields(&specs, 100)
}

fn reader_calls() -> Vec<String> {
    let mut enc = RecordEncoder::new(Endian::Big);
    enc.put(0.1_f64)
        .put(9_i64)
        .put_slice(&[1.1_f64, 2.2])
        .put_complex(0.3_f32, 0.7);
    enc.put_text("xyz", 3);
    let bytes = enc.into_bytes();
    let mut r = RecordReader::new(&bytes, Endian::Big);
    let mut out = vec![
        text(&r.get::<f64>()),
        text(&r.get::<i64>()),
        text(&r.get_array::<f64>(2)),
    ];
    out.push(text(&r.complex::<f32>()));
    out.push(text(&r.text(3)));
    out.push(text(&r.finish()));
    out.push(text(&r.seek(0)));
    out.push(text(&r.bytes(4)));
    out.push(text(&r.logical(4)));
    out
}

fn direct_calls() -> Vec<String> {
    let file = DirectFile::new(4);
    let mut data = Vec::new();
    let a = file.write_record(&mut data, 2, &[1, 2, 3, 4]);
    let mut cursor = std::io::Cursor::new(data.clone());
    vec![
        text(&a),
        text(&data),
        text(&file.offset(3)),
        text(&file.record(&data, 2)),
        text(&file.record_count(u64::try_from(data.len()).unwrap_or(0))),
        text(&file.read_from(&mut cursor, 2)),
    ]
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        trim("ab c  ");
        expand_tabs("a\tbc\td");
        parse_real_free("3.141592653589793");
        parse_real_free("1.7976931348623157d308");
        parse_real_free("0.1");
        parse_real_free("123456789.123456789e-5");
        parse_real_free("1e400");
        parse_real_free("5e-324");
        parse_real_free("-0.0");
        parse_real_free("nan");
        parse_real_free("  +Infinity ");
        parse_real_free("1.2.3");
        parse_real_free_f32("0.1");
        parse_real_free_f32("3.4028236e38");
        parse_real_free_f32("1.17549435e-38");
        parse_real_field("  1234", 6, 2, 0, Blanks::Null);
        parse_real_field("1 5", 3, 0, 0, Blanks::Zero);
        parse_real_field("12345678", 8, 3, -2, Blanks::Null);
        parse_real_field(" 0.1234567890123e+2", 19, 5, 1, Blanks::Null);
        parse_real_field_f32("  3141", 6, 3, 0, Blanks::Null);
        parse_real_field_f32("0.3E-3", 6, 0, 0, Blanks::Zero);
        parse_int_field("  -123", 6, Blanks::Null);
        parse_int_field("9223372036854775807", 19, Blanks::Null);
        parse_int_field("9223372036854775808", 19, Blanks::Null);
        parse_int_field("1 2", 3, Blanks::Zero);
        parse_radix_field("ff", 2, 16, Blanks::Null);
        parse_radix_field("1011 0", 6, 2, Blanks::Zero);
        parse_radix_field("zz", 2, 36, Blanks::Null);
        parse_logical_field(" .TRUE.", 7);
        parse_logical_field("f", 1);
        parse_logical_field("maybe", 5);
        digits_fixed(0.123_456_789_123_4, 7);
        digits_fixed(2.5, 0);
        digits_fixed(1.0e-7, 3);
        digits_fixed(123_456.789e10, 2);
        digits_exp(1.732_050_807_568_877_2, 12);
        digits_exp(9.999_999_999_9, 5);
        digits_exp(5.0e-324, 20);
        digits_exp(0.3, 17);
    }
    .to_vec()
}

fn format_calls() -> Vec<(&'static str, String)> {
    pins! {
        write_fmt("(F10.4,E12.5,I5)", &[ValueRef::Real8(1.234_567_890_123_4), ValueRef::Real8(-0.000_123_456_7), ValueRef::Int(42)]);
        write_fmt("(ES15.7E3,D12.4,G14.6)", &[ValueRef::Real8(6.022_140_76e23), ValueRef::Real8(0.1), ValueRef::Real8(1234.5678)]);
        write_fmt("(2(F8.3,1X),A6,L3)", &[ValueRef::Real4(0.1), ValueRef::Real4(2.7), ValueRef::Text("abc"), ValueRef::Logical(true)]);
        write_fmt("(F6.2)", &[ValueRef::Real8(1.0e10)]);
        write_fmt("(I3)", &[ValueRef::Int(12345)]);
        write_fmt("(F8.3)", &[ValueRef::Real8(f64::INFINITY)]);
        write_fmt("(F8.3", &[]);
        write_fmt_to("(EN12.3,SP,F8.2)", &[ValueRef::Real8(12345.678), ValueRef::Real8(0.005)]);
        write_fmt_to("(2F6.1)", &[ValueRef::Complex8(0.25, -0.75)]);
        read_fmt("(F10.4,I5)", &["  3.14159265  42"], &[Kind::Real8, Kind::Int8]);
        read_fmt("(E12.5,F6.2)", &["0.1234567E+02 1.25"], &[Kind::Real4, Kind::Real8]);
        read_fmt("(L4,A3)", &[" T   xyz"], &[Kind::Logical, Kind::Int4]);
        compare_text("a 1.0000000001 b\nx 2\n", "a 1.0000000002 b\nx 3\n", &Options::default()).to_text();
        compare_text("1.5 2.5\n", "1.5 2.5000001\n", &Options::default()).difference_count();
        compare_text("1.5\n", "1.5 \n", &Options::default()).to_json();
        compare_arrays(&[1.0, 0.1, 3.0], &[1.0, 0.100_000_000_000_000_1, 3.5], &[3], &Options::default()).map(|r| r.to_json());
        compare_arrays(&[1.0, 2.0], &[1.0, 2.0], &[3], &Options::default()).map(|r| r.difference_count());
        with(&[Value::Real8(0.0), Value::Int(0)], |out| read_list("1.5e0, 7", &[Kind::Real8, Kind::Int8], out));
        with(&[Value::Real8(0.0), Value::Real8(0.0)], |out| read_list("2*0.1", &[Kind::Real8, Kind::Real8], out));
        with(&[Value::Real8(0.0), Value::Int(0)], |out| read_list("1.5,x", &[Kind::Real8, Kind::Int8], out));
        write_list(&[ValueRef::Real8(0.1), ValueRef::Int(3), ValueRef::Text("hello"), ValueRef::Logical(false)], 80);
        write_list(&[ValueRef::Real8(1.0e-5), ValueRef::Complex8(1.5, 2.5), ValueRef::Real4(0.1)], 20);
        ValueRef::Real8(0.5).to_value();
        Value::Real4(0.1).as_ref();
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        record_bytes();
        Records::new(&record_bytes(), LE4).collect::<Vec<_>>();
        detect_layout(&record_bytes(), u64::try_from(record_bytes().len()).unwrap_or(0));
        detect_layout(&[], 0);
        detect_layout(&[0xff; 12], 12);
        parse_layout("r8,3*i4,a10");
        parse_layout("q9");
        fields();
        reader_calls();
        direct_calls();
        encode_header();
        CaptureKind::R8.size();
        CaptureKind::Text.size();
        encode_call(&Call {
            name: String::from("f"),
            number: 3,
            args: vec![Arg {
                name: String::from("x"),
                kind: CaptureKind::R8,
                dir: Dir::In,
                elem_len: 8,
                lower: vec![1],
                shape: vec![1],
                before: 0.1_f64.to_le_bytes().to_vec(),
                after: Vec::new(),
            }],
        });
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), format_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}
