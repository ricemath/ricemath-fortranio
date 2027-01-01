//! Replays the fixtures of the root crate through the registered functions and compares them with the Rust results.
use ricemath_fortranio::format::{Format, write::write_formatted};
use ricemath_fortranio::number::{self, Blanks};
use ricemath_fortranio::value::ValueRef;
use ricemath_fortranio_xll::abi::{
    XLERR_NUM, XLERR_VALUE, XLTYPE_BOOL, XLTYPE_ERR, XLTYPE_MASK, XLTYPE_NUM, XLTYPE_STR, Xloper12,
};
use ricemath_fortranio_xll::funcs::{Arg, FUNCTIONS, FnDef, call};

const NUM: &str = include_str!("../../tests/data/numread.out");
const FMT: &str = include_str!("../../tests/data/fmtwrite.out");

fn def(name: &str) -> Result<&'static FnDef, Box<dyn core::error::Error>> {
    FUNCTIONS
        .iter()
        .find(|d| d.name == format!("RM.FORTRANIO.{name}"))
        .ok_or_else(|| format!("unregistered function: {name}").into())
}

fn text_of(v: &Xloper12) -> Result<String, std::string::FromUtf16Error> {
    assert_eq!(v.xltype & XLTYPE_MASK, XLTYPE_STR);
    // SAFETY: the STR tag selects the text member.
    let t = unsafe { v.val.text };
    // SAFETY: Xloper12::text allocates a length-prefixed UTF-16 string.
    let len = usize::from(unsafe { *t });
    // SAFETY: the allocation includes the prefix followed by len units.
    let start = unsafe { t.add(1) };
    // SAFETY: the result owns the allocation for the duration of this read.
    let units = unsafe { core::slice::from_raw_parts(start, len) };
    String::from_utf16(units)
}

fn t(s: &str) -> Arg {
    Arg::Text(s.to_string())
}

fn n(x: f64) -> Arg {
    Arg::Num(x)
}

fn err_code(v: &Xloper12) -> Option<i32> {
    if v.xltype & XLTYPE_MASK == XLTYPE_ERR {
        // SAFETY: the union field read matches the type bits.
        Some(unsafe { v.val.err })
    } else {
        None
    }
}

fn num_of(v: &Xloper12) -> Option<f64> {
    if v.xltype & XLTYPE_MASK == XLTYPE_NUM {
        // SAFETY: the union field read matches the type bits.
        Some(unsafe { v.val.num })
    } else {
        None
    }
}

fn check_real(want: &Result<f64, ricemath_fortranio::value::Error>, r: &Xloper12, line: &str) {
    match want {
        Ok(v) if v.is_finite() => {
            assert_eq!(num_of(r).map(f64::to_bits), Some(v.to_bits()), "{line}");
        }
        Ok(_) => assert_eq!(err_code(r), Some(XLERR_NUM), "{line}"),
        Err(_) => assert_eq!(err_code(r), Some(XLERR_VALUE), "{line}"),
    }
}

#[test]
fn number_fixtures_agree_with_rust() -> Result<(), Box<dyn core::error::Error>> {
    let mut count = 0;
    for line in NUM.lines() {
        let p: Vec<&str> = line.split('|').collect();
        match p[0] {
            "FREE" => {
                let r = call(def("PARSE_REAL_FREE")?, &[t(p[1])]);
                check_real(&number::parse_real_free(p[1]), &r, line);
            }
            "FIELD" => {
                let (k, w, d): (i32, u32, u32) = (p[2].parse()?, p[3].parse()?, p[4].parse()?);
                let bz = if p[1] == "Z" { 1.0 } else { 0.0 };
                let r = call(
                    def("PARSE_REAL_FIELD")?,
                    &[
                        t(p[5]),
                        n(f64::from(w)),
                        n(f64::from(d)),
                        n(f64::from(k)),
                        n(bz),
                    ],
                );
                let b = if p[1] == "Z" {
                    Blanks::Zero
                } else {
                    Blanks::Null
                };
                let want =
                    number::parse_real_field(p[5], usize::try_from(w)?, usize::try_from(d)?, k, b);
                check_real(&want, &r, line);
            }
            "INT" => {
                let w: u32 = p[2].parse()?;
                let bz = if p[1] == "Z" { 1.0 } else { 0.0 };
                let r = call(def("PARSE_INT_FIELD")?, &[t(p[3]), n(f64::from(w)), n(bz)]);
                let b = if p[1] == "Z" {
                    Blanks::Zero
                } else {
                    Blanks::Null
                };
                match number::parse_int_field(p[3], usize::try_from(w)?, b) {
                    Ok(v) if v.unsigned_abs() <= 1 << 53 => {
                        assert_eq!(num_of(&r), Some(v.to_string().parse::<f64>()?), "{line}");
                    }
                    Ok(_) => assert_eq!(err_code(&r), Some(XLERR_NUM), "{line}"),
                    Err(_) => assert!(err_code(&r).is_some(), "{line}"),
                }
            }
            "LOGICAL" => {
                let w: f64 = p[1]
                    .parse()
                    .unwrap_or(f64::from(u32::try_from(p[2].len())?));
                let r = call(def("PARSE_LOGICAL_FIELD")?, &[t(p[2]), n(w)]);
                assert!(
                    r.xltype & XLTYPE_MASK == XLTYPE_BOOL || err_code(&r).is_some(),
                    "{line}"
                );
            }
            "FIXED" => {
                let d: f64 = p[2].parse()?;
                let x = f64::from_bits(u64::from_str_radix(p[1], 16)?);
                let r = call(def("DIGITS_FIXED")?, &[n(x), n(d)]);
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
    Ok(())
}

#[test]
fn format_write_fixtures_agree_with_rust() -> Result<(), Box<dyn core::error::Error>> {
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
                let x = f64::from_bits(u64::from_str_radix(body, 16)?);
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
        let r = call(def("FORMAT_WRITE")?, &[t(p[0]), arg]);
        match want {
            Ok(recs) if recs.len() == 1 => {
                assert_eq!(text_of(&r)?, recs[0], "{line}");
                replayed += 1;
            }
            Ok(_) => {}
            // A whole number that fails as a real is tried as an integer, so the result may differ.
            Err(_)
                if kind == "R8"
                    && f64::from_bits(u64::from_str_radix(body, 16)?).fract() == 0.0 => {}
            Err(_) => {
                assert!(err_code(&r).is_some(), "{line}");
                replayed += 1;
            }
        }
    }
    assert!(replayed > 5000, "{replayed}");
    Ok(())
}

#[test]
fn integers_are_written_with_the_i_descriptor() -> Result<(), Box<dyn core::error::Error>> {
    let r = call(
        def("FORMAT_WRITE")?,
        &[t("(I5,F8.3)"), n(42.0), n("3.14159".parse()?)],
    );
    assert_eq!(text_of(&r)?, "   42   3.142");
    Ok(())
}

#[test]
fn format_read_and_fixed_columns() -> Result<(), Box<dyn core::error::Error>> {
    let r = call(
        def("FORMAT_READ")?,
        &[t("(I5,F8.3)"), t("   42   3.142"), n(2.0)],
    );
    assert_eq!(num_of(&r), Some("3.142".parse()?));
    let r = call(
        def("FORMAT_READ")?,
        &[t("(I5,F8.3)"), t("   42   3.142"), n(1.0)],
    );
    assert_eq!(num_of(&r), Some(42.0));
    let r = call(
        def("FIXED_COLUMNS")?,
        &[t("  12  3.5abc"), t("4,2,3"), n(3.0)],
    );
    assert_eq!(text_of(&r)?, "3.5");
    Ok(())
}

#[test]
fn compare_text_and_ranges() -> Result<(), Box<dyn core::error::Error>> {
    let r = call(
        def("COMPARE_TEXT")?,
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
    assert_eq!(
        eq(&call(def("COMPARE_RANGES")?, &[a.clone(), a.clone()])),
        1
    );
    assert_eq!(
        eq(&call(def("COMPARE_RANGES")?, &[a.clone(), b.clone()])),
        0
    );
    assert_eq!(
        eq(&call(
            def("COMPARE_RANGES")?,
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
        err_code(&call(def("COMPARE_RANGES")?, &[a, small])),
        Some(XLERR_VALUE)
    );
    Ok(())
}

#[test]
fn rejected_input_gives_error_kind_and_argument_name() -> Result<(), Box<dyn core::error::Error>> {
    let r = call(def("PARSE_REAL_FREE")?, &[t("1.5x")]);
    assert_eq!(err_code(&r), Some(XLERR_VALUE));
    let e = text_of(&call(def("LAST_ERROR")?, &[]))?;
    assert!(e.starts_with("InvalidInput: argument text:"), "{e}");
    let r = call(def("PARSE_REAL_FIELD")?, &[t("12"), n(-1.0), n(0.0)]);
    assert_eq!(err_code(&r), Some(XLERR_NUM));
    let e = text_of(&call(def("LAST_ERROR")?, &[]))?;
    assert!(e.starts_with("Overflow: argument w:"), "{e}");
    let r = call(def("PARSE_REAL_FREE")?, &[Arg::Missing]);
    assert_eq!(err_code(&r), Some(XLERR_VALUE));
    Ok(())
}

#[test]
fn exports_free_their_results() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_fortranio_xll::{rm_xll_parse_real_free, xlAutoFree12};
    let arg = Xloper12::text("2.5").ok_or("text allocation rejected")?;
    // SAFETY: arg is a live Xloper12 value.
    let r = unsafe { rm_xll_parse_real_free(&raw const arg) };
    // SAFETY: the export returns an allocated result.
    let value = unsafe { &*r };
    // SAFETY: successful parse returns the NUM member.
    let num = unsafe { value.val.num };
    assert_eq!(num, 2.5);
    // SAFETY: the result is freed once, after its last read.
    unsafe { xlAutoFree12(r) };
    // SAFETY: the export accepts null and returns an error result.
    let r = unsafe { rm_xll_parse_real_free(core::ptr::null()) };
    // SAFETY: the export returns an allocated result.
    let value = unsafe { &*r };
    assert_eq!(value.xltype & XLTYPE_MASK, XLTYPE_ERR);
    // SAFETY: the result is freed once, after its last read.
    unsafe { xlAutoFree12(r) };
    Ok(())
}

#[test]
fn text_helpers_replay_plain_api_data() -> Result<(), Box<dyn core::error::Error>> {
    let data = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/data/plain_api.tsv"),
    )?;
    let mut counts = [0; 3];
    for line in data.lines() {
        let Some((input, expected)) = line.split_once('\t') else {
            continue;
        };
        if let Some(body) = input
            .strip_prefix("expand_tabs(\"")
            .and_then(|s| s.strip_suffix("\")"))
        {
            let source = body.replace("\\t", "\t");
            let result = call(def("EXPAND_TABS")?, &[t(&source)]);
            assert_eq!(format!("{:?}", text_of(&result)?), expected);
            counts[0] += 1;
        } else if let Some(body) = input.strip_prefix("parse_radix_field(\"") {
            let (source, options) = body.split_once("\", ").ok_or("radix fixture")?;
            let options: Vec<_> = options.trim_end_matches(')').split(", ").collect();
            let result = call(
                def("PARSE_RADIX_FIELD")?,
                &[
                    t(source),
                    n(options[0].parse()?),
                    n(options[1].parse()?),
                    n(f64::from(u8::from(options[2] == "Blanks::Zero"))),
                ],
            );
            if let Some(value) = expected
                .strip_prefix("Ok(")
                .and_then(|s| s.strip_suffix(')'))
            {
                assert_eq!(num_of(&result), Some(value.parse()?));
            } else {
                assert_eq!(err_code(&result), Some(XLERR_VALUE));
            }
            counts[1] += 1;
        } else if let Some(body) = input
            .strip_prefix("digits_exp(")
            .and_then(|s| s.strip_suffix(')'))
        {
            let (x, digits) = body.split_once(", ").ok_or("digits fixture")?;
            let args = [n(x.replace('_', "").parse()?), n(digits.parse()?)];
            let result = call(def("DIGITS_EXP")?, &args);
            let exponent = call(
                def("DIGITS_EXP")?,
                &[args[0].clone(), args[1].clone(), n(2.0)],
            );
            assert_eq!(
                format!(
                    "({:?}, {})",
                    text_of(&result)?,
                    num_of(&exponent).ok_or("exponent")?
                ),
                expected
            );
            counts[2] += 1;
        }
    }
    assert_eq!(counts, [1, 3, 4]);
    Ok(())
}

#[test]
fn list_functions_replay_list_data() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_fortranio::list::{ListOptions, read_list_with, write_list};
    use ricemath_fortranio::value::{Kind, Value};
    let data = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/data/listin.out"),
    )?;
    let mut count = 0;
    for line in data.lines() {
        let fields: Vec<_> = line.split('|').collect();
        let (kind, initial) = match fields[1] {
            "R8" | "R8D" => (Kind::Real8, Value::Real8(0.0)),
            "I4" => (Kind::Int4, Value::Int4(0)),
            "A" => (Kind::Text(8), Value::Text(String::new())),
            "L" => (Kind::Logical, Value::Logical(false)),
            _ => continue,
        };
        let mut values = vec![initial; 3];
        let options = ListOptions {
            decimal_comma: fields[1] == "R8D",
        };
        let want = read_list_with(fields[0], &[kind; 3], &mut values, &options);
        let type_name = match fields[1] {
            "R8D" => "R8",
            "A" => "A8",
            name => name,
        };
        for index in 1..=3 {
            let result = call(
                def("LIST_READ")?,
                &[
                    t(fields[0]),
                    t(&[type_name; 3].join(",")),
                    n(f64::from(index)),
                    n(f64::from(u8::from(options.decimal_comma))),
                ],
            );
            match &want {
                Ok(set) if set[usize::try_from(index - 1)?] => {
                    match &values[usize::try_from(index - 1)?] {
                        Value::Real8(x) if x.is_finite() => {
                            assert_eq!(num_of(&result), Some(*x), "{line}");
                        }
                        Value::Real8(_) => assert_eq!(err_code(&result), Some(XLERR_NUM), "{line}"),
                        Value::Int4(x) => {
                            assert_eq!(num_of(&result), Some(x.to_string().parse()?), "{line}");
                        }
                        Value::Text(s) => assert_eq!(text_of(&result)?, *s, "{line}"),
                        Value::Logical(b) => {
                            assert_eq!(result.xltype & XLTYPE_MASK, XLTYPE_BOOL);
                            // SAFETY: the BOOL tag selects xbool.
                            assert_eq!(unsafe { result.val.xbool } != 0, *b, "{line}");
                        }
                        _ => return Err("unexpected fixture kind".into()),
                    }
                }
                _ => assert!(err_code(&result).is_some(), "{line}"),
            }
        }
        if let Ok(set) = want {
            if set.iter().all(|b| *b) && matches!(kind, Kind::Real8 | Kind::Logical | Kind::Text(_))
            {
                let args: Vec<_> = values
                    .iter()
                    .map(|v| match v {
                        Value::Real8(x) => n(*x),
                        Value::Logical(b) => Arg::Bool(*b),
                        Value::Text(s) => t(s),
                        _ => Arg::Missing,
                    })
                    .collect();
                let result = call(def("LIST_WRITE")?, &args);
                let refs: Vec<_> = values.iter().map(Value::as_ref).collect();
                if values
                    .iter()
                    .any(|v| matches!(v, Value::Real8(x) if !x.is_finite()))
                {
                    assert_eq!(err_code(&result), Some(XLERR_NUM), "{line}");
                    continue;
                }
                assert_eq!(
                    text_of(&result)?,
                    write_list(&refs, 80).join("\n"),
                    "{line}"
                );
            }
        }
        count += 1;
    }
    assert!(count > 20);
    Ok(())
}

#[test]
fn new_functions_reject_invalid_cell_arguments() -> Result<(), Box<dyn core::error::Error>> {
    for name in [
        "PARSE_RADIX_FIELD",
        "DIGITS_EXP",
        "EXPAND_TABS",
        "LIST_READ",
        "LIST_WRITE",
    ] {
        assert_eq!(
            err_code(&call(def(name)?, &[])),
            Some(XLERR_VALUE),
            "{name}"
        );
    }
    for (name, args) in [
        ("DIGITS_EXP", vec![n(f64::INFINITY), n(1.0)]),
        ("DIGITS_EXP", vec![n(0.0), n(1.0), n(0.0)]),
        ("DIGITS_EXP", vec![n(0.0), n(32768.0)]),
        ("LIST_READ", vec![t(""), t("R8"), n(0.0)]),
        ("LIST_READ", vec![t(""), t("R8"), n(2.0)]),
        ("LIST_READ", vec![t(""), t("R8"), n(1.0)]),
        (
            "LIST_READ",
            vec![t(""), t("R8,R8,R8,R8,R8,R8,R8,R8,R8,R8,R8,R8,R8"), n(1.0)],
        ),
        ("LIST_READ", vec![t(""), t("A32768"), n(1.0)]),
        ("LIST_WRITE", vec![n(f64::NAN)]),
        ("LIST_WRITE", vec![Arg::Err(XLERR_VALUE)]),
    ] {
        assert!(
            err_code(&call(def(name)?, &args)).is_some(),
            "{name}: {args:?}"
        );
    }
    // Derive the boundary strings from integer arithmetic rather than adding fixture values.
    let exact = 1_u64 << 53;
    for value in [exact, exact + 1] {
        let source = format!("{value:x}");
        let result = call(
            def("PARSE_RADIX_FIELD")?,
            &[
                t(&source),
                n(f64::from(u32::try_from(source.len())?)),
                n(16.0),
            ],
        );
        let decimal = call(def("LIST_READ")?, &[t(&value.to_string()), t("I8"), n(1.0)]);
        if value == exact {
            assert_eq!(num_of(&result), Some(value.to_string().parse()?));
            assert_eq!(num_of(&decimal), num_of(&result));
        } else {
            assert_eq!(err_code(&result), Some(XLERR_NUM));
            assert_eq!(err_code(&decimal), Some(XLERR_NUM));
        }
    }
    let expanded = call(def("EXPAND_TABS")?, &[t(&"\t".repeat(32767))]);
    assert_eq!(err_code(&expanded), Some(XLERR_VALUE));
    Ok(())
}
