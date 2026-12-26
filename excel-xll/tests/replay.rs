//! Replays the fixtures of the root crate through the registered functions and compares them with the Rust results.
#![expect(
    clippy::borrow_as_ptr,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cognitive_complexity,
    clippy::expect_used,
    clippy::multiple_unsafe_ops_per_block,
    clippy::semicolon_if_nothing_returned,
    clippy::unwrap_used,
    unused_qualifications,
    reason = "test code: unwrap, indexing and casts stop a failing test at once"
)]
#![expect(
    clippy::approx_constant,
    clippy::unnecessary_lazy_evaluations,
    reason = "test value is not the constant; test code keeps the closure form"
)]
use ricemath_fortranio::format::{Format, write::write_formatted};
use ricemath_fortranio::number::{self, Blanks};
use ricemath_fortranio::value::ValueRef;
use ricemath_fortranio_xll::abi::{
    XLERR_NUM, XLERR_VALUE, XLTYPE_BOOL, XLTYPE_ERR, XLTYPE_MASK, XLTYPE_NUM, XLTYPE_STR, Xloper12,
};
use ricemath_fortranio_xll::funcs::{Arg, FUNCTIONS, FnDef, call};

const NUM: &str = include_str!("../../tests/data/numread.out");
const FMT: &str = include_str!("../../tests/data/fmtwrite.out");

fn def(name: &str) -> &'static FnDef {
    FUNCTIONS
        .iter()
        .find(|d| d.name == format!("RM.FORTRANIO.{name}"))
        .expect("registered")
}

fn text_of(v: &Xloper12) -> String {
    assert_eq!(v.xltype & XLTYPE_MASK, XLTYPE_STR);
    // SAFETY: a text value made by `Xloper12::text` has its length in the first unit.
    unsafe {
        let t = v.val.text;
        String::from_utf16(core::slice::from_raw_parts(t.add(1), usize::from(*t))).unwrap()
    }
}

fn t(s: &str) -> Arg {
    Arg::Text(s.to_string())
}

fn n(x: f64) -> Arg {
    Arg::Num(x)
}

fn err_code(v: &Xloper12) -> Option<i32> {
    // SAFETY: the union field read matches the type bits.
    (v.xltype & XLTYPE_MASK == XLTYPE_ERR).then(|| unsafe { v.val.err })
}

fn num_of(v: &Xloper12) -> Option<f64> {
    // SAFETY: the union field read matches the type bits.
    (v.xltype & XLTYPE_MASK == XLTYPE_NUM).then(|| unsafe { v.val.num })
}

#[test]
fn number_fixtures_agree_with_rust() {
    let mut count = 0;
    for line in NUM.lines() {
        let p: Vec<&str> = line.split('|').collect();
        match p[0] {
            "FREE" => {
                let r = call(def("PARSE_REAL_FREE"), &[t(p[1])]);
                match number::parse_real_free(p[1]) {
                    Ok(v) if v.is_finite() => {
                        assert_eq!(num_of(&r).map(f64::to_bits), Some(v.to_bits()), "{line}")
                    }
                    Ok(_) => assert_eq!(err_code(&r), Some(XLERR_NUM), "{line}"),
                    Err(_) => assert_eq!(err_code(&r), Some(XLERR_VALUE), "{line}"),
                }
            }
            "FIELD" => {
                let (k, w, d): (f64, f64, f64) = (
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                );
                let bz = if p[1] == "Z" { 1.0 } else { 0.0 };
                let r = call(def("PARSE_REAL_FIELD"), &[t(p[5]), n(w), n(d), n(k), n(bz)]);
                let b = if p[1] == "Z" {
                    Blanks::Zero
                } else {
                    Blanks::Null
                };
                let want = number::parse_real_field(p[5], w as usize, d as usize, k as i32, b);
                match want {
                    Ok(v) if v.is_finite() => {
                        assert_eq!(num_of(&r).map(f64::to_bits), Some(v.to_bits()), "{line}")
                    }
                    Ok(_) => assert_eq!(err_code(&r), Some(XLERR_NUM), "{line}"),
                    Err(_) => assert!(err_code(&r).is_some(), "{line}"),
                }
            }
            "INT" => {
                let w: f64 = p[2].parse().unwrap();
                let bz = if p[1] == "Z" { 1.0 } else { 0.0 };
                let r = call(def("PARSE_INT_FIELD"), &[t(p[3]), n(w), n(bz)]);
                let b = if p[1] == "Z" {
                    Blanks::Zero
                } else {
                    Blanks::Null
                };
                match number::parse_int_field(p[3], w as usize, b) {
                    Ok(v) if v.unsigned_abs() <= 1 << 53 => {
                        assert_eq!(num_of(&r), Some(v as f64), "{line}")
                    }
                    Ok(_) => assert_eq!(err_code(&r), Some(XLERR_NUM), "{line}"),
                    Err(_) => assert!(err_code(&r).is_some(), "{line}"),
                }
            }
            "LOGICAL" => {
                let w: f64 = p[1].parse().unwrap_or(p[2].len() as f64);
                let r = call(def("PARSE_LOGICAL_FIELD"), &[t(p[2]), n(w)]);
                assert!(
                    r.xltype & XLTYPE_MASK == XLTYPE_BOOL || err_code(&r).is_some(),
                    "{line}"
                );
            }
            "FIXED" => {
                let d: f64 = p[2].parse().unwrap();
                let x = f64::from_bits(u64::from_str_radix(p[1], 16).unwrap());
                let r = call(def("DIGITS_FIXED"), &[n(x), n(d)]);
                assert!(
                    r.xltype & XLTYPE_MASK == XLTYPE_STR || err_code(&r).is_some(),
                    "{line}"
                );
            }
            _ => continue,
        }
        count += 1;
    }
    assert!(count > 800, "{count}");
}

#[test]
fn format_write_fixtures_agree_with_rust() {
    let mut replayed = 0;
    for line in FMT.lines() {
        let p: Vec<&str> = line.splitn(4, '|').collect();
        let Some((kind, body)) = p[1].split_once(':') else {
            continue;
        };
        if p[0].contains(',') && !p[0].starts_with('I') {
            // Rounding-mode prefixes are in the fixture; they are replayed like any other format.
        }
        let (arg, value) = match kind {
            "R8" => {
                let x = f64::from_bits(u64::from_str_radix(body, 16).unwrap());
                if !x.is_finite() {
                    continue;
                }
                (n(x), ValueRef::Real8(x))
            }
            "A" => (t(body), ValueRef::Text(body)),
            "L" => (Arg::Bool(body == "T"), ValueRef::Logical(body == "T")),
            _ => continue,
        };
        let Ok(f) = Format::parse(p[0]) else { continue };
        let want = write_formatted(&f, &[value]);
        let r = call(def("FORMAT_WRITE"), &[t(p[0]), arg]);
        match want {
            Ok(recs) if recs.len() == 1 => {
                assert_eq!(text_of(&r), recs[0], "{line}");
                replayed += 1;
            }
            Ok(_) => {}
            // A whole number that fails as a real is tried as an integer, so the result may differ.
            Err(_)
                if kind == "R8"
                    && f64::from_bits(u64::from_str_radix(body, 16).unwrap()).fract() == 0.0 => {}
            Err(_) => {
                assert!(err_code(&r).is_some(), "{line}");
                replayed += 1;
            }
        }
    }
    assert!(replayed > 5000, "{replayed}");
}

#[test]
fn integers_are_written_with_the_i_descriptor() {
    let r = call(def("FORMAT_WRITE"), &[t("(I5,F8.3)"), n(42.0), n(3.14159)]);
    assert_eq!(text_of(&r), "   42   3.142");
}

#[test]
fn format_read_and_fixed_columns() {
    let r = call(
        def("FORMAT_READ"),
        &[t("(I5,F8.3)"), t("   42   3.142"), n(2.0)],
    );
    assert_eq!(num_of(&r), Some(3.142));
    let r = call(
        def("FORMAT_READ"),
        &[t("(I5,F8.3)"), t("   42   3.142"), n(1.0)],
    );
    assert_eq!(num_of(&r), Some(42.0));
    let r = call(
        def("FIXED_COLUMNS"),
        &[t("  12  3.5abc"), t("4,2,3"), n(3.0)],
    );
    assert_eq!(text_of(&r), "3.5");
}

#[test]
fn compare_text_and_ranges() {
    let r = call(
        def("COMPARE_TEXT"),
        &[t("x = 0.1000E+01\n"), t("x = 1.00000\n")],
    );
    assert_eq!(r.xltype & XLTYPE_MASK, XLTYPE_BOOL);
    // SAFETY: boolean type.
    assert_eq!(unsafe { r.val.xbool }, 1);
    let a = Arg::Block {
        rows: 2,
        cols: 2,
        data: vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)],
    };
    let b = Arg::Block {
        rows: 2,
        cols: 2,
        data: vec![Some(1.0), Some(2.0), Some(3.0), Some(4.1)],
    };
    // SAFETY: boolean type in both reads.
    let eq = |r: &Xloper12| unsafe { r.val.xbool };
    assert_eq!(eq(&call(def("COMPARE_RANGES"), &[a.clone(), a.clone()])), 1);
    assert_eq!(eq(&call(def("COMPARE_RANGES"), &[a.clone(), b.clone()])), 0);
    assert_eq!(
        eq(&call(
            def("COMPARE_RANGES"),
            &[a.clone(), b.clone(), n(0.0), n(0.1)]
        )),
        1
    );
    let small = Arg::Block {
        rows: 1,
        cols: 2,
        data: vec![Some(1.0), Some(2.0)],
    };
    assert_eq!(
        err_code(&call(def("COMPARE_RANGES"), &[a, small])),
        Some(XLERR_VALUE)
    );
}

#[test]
fn rejected_input_gives_error_kind_and_argument_name() {
    let r = call(def("PARSE_REAL_FREE"), &[t("1.5x")]);
    assert_eq!(err_code(&r), Some(XLERR_VALUE));
    let e = text_of(&call(def("LAST_ERROR"), &[]));
    assert!(e.starts_with("InvalidInput: argument text:"), "{e}");
    let r = call(def("PARSE_REAL_FIELD"), &[t("12"), n(-1.0), n(0.0)]);
    assert_eq!(err_code(&r), Some(XLERR_NUM));
    let e = text_of(&call(def("LAST_ERROR"), &[]));
    assert!(e.starts_with("Overflow: argument w:"), "{e}");
    let r = call(def("PARSE_REAL_FREE"), &[Arg::Missing]);
    assert_eq!(err_code(&r), Some(XLERR_VALUE));
}

#[test]
fn exports_free_their_results() {
    use ricemath_fortranio_xll::{abi, rm_xll_parse_real_free, xlAutoFree12};
    let arg = Xloper12::text("2.5").unwrap();
    // SAFETY: the argument is valid; the result came from the export and is freed once.
    unsafe {
        let r = rm_xll_parse_real_free(&arg);
        assert_eq!((*r).val.num, 2.5);
        xlAutoFree12(r);
        let r = rm_xll_parse_real_free(core::ptr::null());
        assert_eq!((*r).xltype & abi::XLTYPE_MASK, XLTYPE_ERR);
        xlAutoFree12(r);
    }
}
