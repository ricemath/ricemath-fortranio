//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//!
// not here: after_data, before_data, count, equal, extract, next_call, reduce, replay, to_bytes, to_text,
// replay_report: the capture calls read a recorded file, not a number; tests/capture.rs has its wrong inputs
// not here: flush_to, read_from, records_free, records_new, records_next, writer_bytes, writer_free, writer_new,
// writer_write, format_free, format_parse, format_read, format_write, list_read, list_write: C exports, tested by
// capi/tests/smoke.c; the Rust calls under them are swept below
// not here: parse, new, size, as_ref, to_value, bytes, seek, get, get_array, put, put_slice, put_text, complex, logical,
// text, finish, offset, record, record_count, write_record, with_max_subrecord, difference_count, to_json: swept below
// by the full name of the type that has the method

#![cfg(feature = "std")]

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_fortranio::capture::{
    Arg, Call, Dir, Kind as CaptureKind, encode_call, encode_header,
};
use ricemath_fortranio::compare::{Options, compare_arrays, compare_arrays_f32, compare_text};
use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::read::read_formatted;
use ricemath_fortranio::format::write::{write_formatted, write_formatted_to};
use ricemath_fortranio::list::{read_list, write_list};
use ricemath_fortranio::number::*;
use ricemath_fortranio::unformatted::*;
use ricemath_fortranio::value::{Error, ErrorKind, Kind, Value, ValueRef};
use ricemath_fortranio::{fixed::expand_tabs, trim};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Whole numbers: 0, -1, 1, 2 and the smallest and largest value of the types.
const WHOLE: [i64; 7] = [0, -1, 1, 2, i64::MIN, i64::MAX, 1 << 32];

const LE4: Layout = Layout {
    marker: MarkerSize::Four,
    endian: Endian::Little,
};

fn check<R: Debug, E: Debug>(
    name: &str,
    a: &dyn Debug,
    nan_in: bool,
    nan_ok: bool,
    call: impl FnOnce() -> Result<R, E>,
) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(nan_ok || !nan_in, "{name}{a:?}: NaN was accepted");
        let text = format!("{value:?}");
        assert!(nan_ok || !text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, &a, a.iter().any(|x| x.is_nan()), false, call);
}

/// The second form of `run`: the documentation of this function permits NaN as input or as result (Fortran reads
/// and writes NaN), so the function is not an error for NaN. A panic is still a fault.
fn run_nan<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, &a, false, true, call);
}

/// Whole-number arguments: a panic is a fault; NaN never appears in a result.
fn run_whole<R: Debug, E: Debug>(name: &str, a: &[i64], call: impl FnOnce() -> Result<R, E>) {
    check(name, &a, false, false, call);
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    nan_ok: bool,
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    if nan_ok {
                        run_nan(name, &a, || call(a));
                    } else {
                        run(name, &a, || call(a));
                    }
                }
            }
        }
    }
}

fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, false, call);
}

fn sweep_nan<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, true, call);
}

fn sweep_whole<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [i64; N],
    call: impl Fn([i64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in WHOLE {
                for y in WHOLE {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run_whole(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! sweeps_nan {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_nan(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! sweeps_whole {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_whole(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// The nearest `f32`.
fn single(x: f64) -> f32 {
    format!("{x:e}").parse().unwrap_or(f32::NAN)
}

macro_rules! ok {
    ($value:expr) => {
        Ok::<_, ()>($value)
    };
}

/// A whole number as a size; a negative number is the largest size.
fn size(x: i64) -> usize {
    usize::try_from(x).unwrap_or(usize::MAX)
}

fn big(x: i64) -> u64 {
    u64::try_from(x).unwrap_or(u64::MAX)
}

fn small(x: i64) -> i32 {
    i32::try_from(x).unwrap_or(i32::MAX)
}

fn byte(x: i64) -> u8 {
    u8::try_from(x).unwrap_or(u8::MAX)
}

fn write_fmt(format: &str, values: &[ValueRef<'_>]) -> Result<Vec<String>, Error> {
    Format::parse(format).and_then(|f| write_formatted(&f, values))
}

fn read_fmt(format: &str, records: &[&str], kinds: &[Kind]) -> Result<Vec<Value>, Error> {
    let mut out = Vec::new();
    Format::parse(format).and_then(|f| read_formatted(&f, records, kinds, &mut out))?;
    Ok(out)
}

fn read_one(text: &str) -> Result<Vec<Value>, Error> {
    let mut out = [Value::Real8(0.0)];
    read_list(text, &[Kind::Real8], &mut out)?;
    Ok(out.to_vec())
}

#[test]
fn reals_in_text_and_in_values() {
    sweeps_nan! {
        // name(argument = good value, ...) => call;
        // NaN is permitted: the documentation of digits_fixed and digits_exp says NaN and infinity give an empty result.
        digits_fixed(a = 1.5) => ok!(digits_fixed(a, 5));
        digits_exp(a = 1.5) => ok!(digits_exp(a, 5));
        // NaN is permitted: Fortran reads the text NaN and writes it in an output field.
        parse_real_free(a = 1.5) => parse_real_free(&format!("{a:?}"));
        parse_real_free_f32(a = 1.5) => parse_real_free_f32(&format!("{a:?}"));
        parse_real_field(a = 1.5) => parse_real_field(&format!("{a:?}"), 40, 2, 0, Blanks::Null);
        parse_real_field_f32(a = 1.5) => parse_real_field_f32(&format!("{a:e}"), 40, 2, 0, Blanks::Zero);
        write_formatted(a = 1.5, b = 2.5, c = 3.5) => write_fmt("(F10.4,E12.5,ES12.3)", &[ValueRef::Real8(a), ValueRef::Real8(b), ValueRef::Real4(single(c))]);
        write_formatted_to(a = 1.5, b = 2.5) => {
            let mut out = String::new();
            Format::parse("(G14.6,D12.4)").and_then(|f| write_formatted_to(&f, &[ValueRef::Real8(a), ValueRef::Complex8(b, a)], &mut out)).map(|()| out)
        };
        read_formatted(a = 1.5) => read_fmt("(F20.5)", &[&format!("{a:?}")], &[Kind::Real8]);
        read_list(a = 1.5) => read_one(&format!("{a:?}"));
        write_list(a = 1.5, b = 2.5) => ok!(write_list(&[ValueRef::Real8(a), ValueRef::Complex8(b, a), ValueRef::Real4(single(b))], 40));
        compare_text(a = 1.5, b = 2.5) => ok!(compare_text(&format!("x {a:?}\n"), &format!("x {b:?}\n"), &Options::default()).to_json());
        compare_arrays(a = 1.5, b = 2.5) => compare_arrays(&[a, 1.0], &[b, 1.0], &[2], &Options::default()).map(|r| r.to_text());
        compare_arrays_f32(a = 1.5, b = 2.5) => compare_arrays_f32(&[single(a), 1.0], &[single(b), 1.0], &[2], &Options::default()).map(|r| r.to_json());
        put_get(a = 1.5, b = 2.5) => {
            let mut enc = RecordEncoder::new(Endian::Little);
            enc.put(a).put_slice(&[a, b]).put_complex(a, b);
            let bytes = enc.into_bytes();
            let mut r = RecordReader::new(&bytes, Endian::Little);
            r.get::<f64>().and_then(|x| r.get_array::<f64>(2).map(|v| (x, v))).and_then(|x| r.complex::<f64>().map(|c| (x, c)))
        };
        to_value(a = 1.5, b = 2.5) => ok!((ValueRef::Real8(a).to_value(), Value::Complex8(a, b).as_ref().to_value()));
    }
}

/// Functions whose documentation does not permit NaN: it is an error or an empty result, never a NaN result.
#[test]
fn reals_that_must_not_give_nan() {
    sweeps! {
        // name(argument = good value, ...) => call;
        compare_arrays(c = 1.0e-9, d = 1.0e-6) => compare_arrays(&[1.5, 1.0], &[2.5, 1.0], &[2], &Options { abs_tol: c, rel_tol: d, ..Options::default() }).map(|r| r.to_text());
    }
}

#[test]
fn whole_number_arguments() {
    sweeps_whole! {
        parse_real_field(w = 6, d = 2, s = 0) => parse_real_field("  1234", size(w), size(d), small(s), Blanks::Null);
        parse_real_field_f32(w = 6, d = 2, s = 0) => parse_real_field_f32("  1234", size(w), size(d), small(s), Blanks::Zero);
        parse_int_field(w = 6) => parse_int_field("  -123", size(w), Blanks::Zero);
        parse_radix_field(w = 2, r = 16) => parse_radix_field("ff", size(w), u32::try_from(r).unwrap_or(u32::MAX), Blanks::Null);
        parse_logical_field(w = 2) => parse_logical_field(" T", size(w));
        digits_fixed(d = 5) => ok!(digits_fixed(-12.345, size(d).min(2000)));
        digits_exp(n = 5) => ok!(digits_exp(-12.345, size(n).min(2000)));
        write_list(n = 80) => ok!(write_list(&[ValueRef::Real8(1.5), ValueRef::Text("abc")], size(n)));
        with_max_subrecord(n = 8) => {
            let mut w = RecordWriter::new(LE4).with_max_subrecord(size(n));
            w.write_record(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
            ok!(w.into_bytes())
        };
        detect_layout(n = 11) => ok!(detect_layout(&[11, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 11, 0, 0, 0], big(n)));
        direct_new(n = 4, i = 2) => {
            let file = DirectFile::new(size(n));
            let mut out = Vec::new();
            file.write_record(&mut out, big(i).min(1000), &[1, 2, 3, 4]).map(|()| (file.offset(big(i)), file.record_count(big(n)), file.record(&out, big(i)).map(<[u8]>::to_vec)))
        };
        direct_read(n = 4, i = 1) => {
            let file = DirectFile::new(size(n).min(1000));
            file.read_from(&mut std::io::Cursor::new(vec![7u8; 16]), big(i))
        };
        reader(n = 2, p = 1) => {
            let bytes = [1u8, 2, 3, 4, 5, 6, 7, 8];
            let mut r = RecordReader::new(&bytes, Endian::Big).for_record(size(p));
            r.seek(size(p)).and_then(|()| r.bytes(size(n))).map(<[u8]>::len)
        };
        reader_arrays(n = 2, k = 4) => {
            let bytes = [65u8; 64];
            let mut r = RecordReader::new(&bytes, Endian::Little);
            let a = r.get_array::<f64>(size(n)).map(|v| v.len());
            let b = r.text(size(n)).map(str::len);
            let c = r.logical(byte(k));
            a.and(b.map(|_| ())).and(c.map(|_| ()))
        };
        encoder(n = 4, k = 4) => {
            let mut enc = RecordEncoder::new(Endian::Little);
            enc.put_text("abc", size(n).min(1 << 20));
            enc.put_logical(byte(k), true).map(|e| e.as_bytes().len())
        };
        format_text(w = 10, d = 3) => write_fmt(&format!("(F{w}.{d},E{w}.{d}E{d},I{w}.{d})"), &[ValueRef::Real8(1.5), ValueRef::Real8(2.5), ValueRef::Int(3)]).map(|v| v.len());
        format_repeat(n = 3) => write_fmt(&format!("({n}I3)"), &[ValueRef::Int(1)]).map(|v| v.len());
        read_width(w = 8) => read_fmt(&format!("(F{w}.2,I{w})"), &["  12.5 77"], &[Kind::Real8, Kind::Int8]);
        values(a = 5, b = 6) => ok!(write_list(&[ValueRef::Int(a), ValueRef::Int4(small(b)), ValueRef::Logical(a == b)], 80));
        error_new(p = 3) => ok!(Error::new(ErrorKind::Limit, size(p), "reason"));
        capture_call(n = 1, e = 8) => ok!(encode_call(&Call {
            name: String::from("f"),
            number: u32::try_from(n).unwrap_or(u32::MAX),
            args: vec![Arg {
                name: String::from("x"),
                kind: CaptureKind::R8,
                dir: Dir::In,
                elem_len: size(e).min(64),
                lower: vec![small(n)],
                shape: vec![size(n).min(4)],
                before: vec![0; 8],
                after: Vec::new(),
            }],
        }).len());
    }
}

#[test]
fn text_arguments_and_the_forms_without_a_number() {
    for text in [
        "",
        "\t",
        "\u{0}",
        "(",
        "((((",
        "))",
        "(F",
        "(F0.0)",
        "(1000000000I3)",
        "(A)",
        "(/)",
        "(2(",
        "é",
    ] {
        run_whole("parse", &[], || {
            Format::parse(text).map(|f| format!("{f:?}"))
        });
        run_whole("write_formatted", &[], || {
            write_fmt(text, &[ValueRef::Real8(1.5)]).map(|v| v.len())
        });
        run_whole("read_formatted", &[], || {
            read_fmt(text, &["1.5"], &[Kind::Real8])
        });
        run_whole("parse_layout", &[], || parse_layout(text));
        run_whole("expand_tabs", &[], || ok!(expand_tabs(text)));
        run_whole("trim", &[], || ok!(trim(text)));
        run_whole("parse_logical_field", &[], || {
            parse_logical_field(text, text.len())
        });
        run_whole("compare_text", &[], || {
            ok!(compare_text(text, "1 2", &Options::default()).to_json())
        });
    }
    run_whole("encode_header", &[], || ok!(encode_header()));
    run_whole("size", &[], || ok!(CaptureKind::Text.size()));
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let opts = Options::default();
    run_whole("write_formatted", &[], || write_fmt("(F8.2,I4)", &[]));
    run_whole("write_formatted", &[], || {
        write_fmt("(F8.2)", &[ValueRef::Real8(1.0); 5]).map(|v| v.len())
    });
    run_whole("write_formatted", &[], || {
        write_fmt("(F8.2)", &[ValueRef::Text("x")])
    });
    run_whole("read_formatted", &[], || {
        read_fmt("(F8.2)", &[], &[Kind::Real8])
    });
    run_whole("read_formatted", &[], || read_fmt("(F8.2)", &["1"], &[]));
    run_whole("read_formatted", &[], || {
        read_fmt("(F8.2,F8.2)", &["1"], &[Kind::Real8])
    });
    run_whole("read_list", &[], || {
        read_list("1 2 3", &[Kind::Real8], &mut [])
    });
    run_whole("read_list", &[], || read_list("", &[], &mut []));
    run_whole("read_list", &[], || {
        read_list("1 2 3", &[Kind::Real8; 2], &mut [Value::Int(0)])
    });
    run_whole("write_list", &[], || ok!(write_list(&[], 0)));
    run_whole("compare_arrays", &[], || {
        compare_arrays(&[], &[], &[], &opts).map(|r| r.difference_count())
    });
    run_whole("compare_arrays", &[], || {
        compare_arrays(&[1.0], &[1.0, 2.0], &[1], &opts).map(|r| r.difference_count())
    });
    run_whole("compare_arrays", &[], || {
        compare_arrays(&[1.0, 2.0], &[1.0, 2.0], &[usize::MAX, 2], &opts)
            .map(|r| r.difference_count())
    });
    run_whole("compare_arrays", &[], || {
        compare_arrays(&[1.0, 2.0], &[1.0, 2.0], &[0, 5], &opts).map(|r| r.difference_count())
    });
    run_whole("compare_arrays_f32", &[], || {
        compare_arrays_f32(&[1.0], &[], &[1], &opts).map(|r| r.difference_count())
    });
    run_whole("parse_layout", &[], || parse_layout(",,"));
    run_whole("read_fields", &[], || {
        RecordReader::new(&[], Endian::Little).read_fields(&[], 0)
    });
    run_whole("read_fields", &[], || {
        let specs = parse_layout("1000000*r8")?;
        RecordReader::new(&[1, 2, 3], Endian::Little).read_fields(&specs, usize::MAX)
    });
    run_whole("Records", &[], || {
        ok!(Records::new(&[], LE4).collect::<Vec<_>>())
    });
    run_whole("Records", &[], || {
        ok!(Records::new(&[255; 3], LE4).collect::<Vec<_>>())
    });
    run_whole("detect_layout", &[], || ok!(detect_layout(&[], u64::MAX)));
    run_whole("detect_layout", &[], || ok!(detect_layout(&[1, 2, 3], 0)));
    run_whole("put_logical", &[], || {
        RecordEncoder::new(Endian::Big)
            .put_logical(3, true)
            .map(|e| e.as_bytes().len())
    });
}
