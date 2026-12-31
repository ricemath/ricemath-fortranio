//! Replays the fixtures of the root crate through the C exports and compares the bits with the Rust results.

use core::ptr::{null, null_mut};
use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::write::write_formatted;
use ricemath_fortranio::number::{self, Blanks};
use ricemath_fortranio::value::ValueRef;
use ricemath_fortranio_capi::*;

const NUM: &str = include_str!("../../tests/data/numread.out");
const FMT: &str = include_str!("../../tests/data/fmtwrite.out");

fn blanks(m: &str) -> i32 {
    i32::from(m == "Z")
}
fn rb(m: &str) -> Blanks {
    if m == "Z" { Blanks::Zero } else { Blanks::Null }
}

fn detail() -> rm_fortranio_detail {
    rm_fortranio_detail {
        kind: 0,
        position: 0,
        arg: [0; 32],
        reason: [0; 128],
    }
}

fn cstr(buf: &[u8]) -> Result<String, Box<dyn core::error::Error>> {
    let n = buf
        .iter()
        .position(|&c| c == 0)
        .ok_or("missing C terminator")?;
    Ok(String::from_utf8(
        buf.get(..n).ok_or("invalid C string length")?.to_vec(),
    )?)
}

fn check_free(
    p: &[&str],
    line: &str,
    det: &mut rm_fortranio_detail,
) -> Result<(), Box<dyn core::error::Error>> {
    let mut o = 1.5f64;
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_parse_real_free(
            (*p.get(1).ok_or("missing fixture field")?).as_ptr().cast(),
            (*p.get(1).ok_or("missing fixture field")?).len(),
            &raw mut o,
            &raw mut *det,
        )
    };
    match number::parse_real_free((*p.get(1).ok_or("missing fixture field")?)) {
        Ok(v) => assert!(
            s == 0 && (v.to_bits() == o.to_bits() || v.is_nan()),
            "{line}"
        ),
        Err(_) => assert!(s != 0 && o.to_bits() == 1.5f64.to_bits(), "{line}"),
    }

    Ok(())
}

fn check_free4(
    p: &[&str],
    line: &str,
    det: &mut rm_fortranio_detail,
) -> Result<(), Box<dyn core::error::Error>> {
    let mut o = 1.5f32;
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_parse_real_free_f32(
            (*p.get(1).ok_or("missing fixture field")?).as_ptr().cast(),
            (*p.get(1).ok_or("missing fixture field")?).len(),
            &raw mut o,
            &raw mut *det,
        )
    };
    match number::parse_real_free_f32((*p.get(1).ok_or("missing fixture field")?)) {
        Ok(v) => assert!(
            s == 0 && (v.to_bits() == o.to_bits() || v.is_nan()),
            "{line}"
        ),
        Err(_) => assert!(s != 0 && o.to_bits() == 1.5f32.to_bits(), "{line}"),
    }

    Ok(())
}

fn check_field(
    p: &[&str],
    line: &str,
    det: &mut rm_fortranio_detail,
) -> Result<(), Box<dyn core::error::Error>> {
    let (k, w, d): (i32, usize, usize) = (
        (*p.get(2).ok_or("missing fixture field")?).parse()?,
        (*p.get(3).ok_or("missing fixture field")?).parse()?,
        (*p.get(4).ok_or("missing fixture field")?).parse()?,
    );
    let mut o = 1.5f64;
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_parse_real_field(
            (*p.get(5).ok_or("missing fixture field")?).as_ptr().cast(),
            (*p.get(5).ok_or("missing fixture field")?).len(),
            w,
            d,
            k,
            blanks((*p.get(1).ok_or("missing fixture field")?)),
            &raw mut o,
            &raw mut *det,
        )
    };
    match number::parse_real_field(
        (*p.get(5).ok_or("missing fixture field")?),
        w,
        d,
        k,
        rb((*p.get(1).ok_or("missing fixture field")?)),
    ) {
        Ok(v) => assert!(
            s == 0 && (v.to_bits() == o.to_bits() || v.is_nan()),
            "{line}"
        ),
        Err(_) => assert!(s != 0 && o.to_bits() == 1.5f64.to_bits(), "{line}"),
    }

    Ok(())
}

fn check_int(
    p: &[&str],
    line: &str,
    det: &mut rm_fortranio_detail,
) -> Result<(), Box<dyn core::error::Error>> {
    let w: usize = (*p.get(2).ok_or("missing fixture field")?).parse()?;
    let mut o = 77i64;
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_parse_int_field(
            (*p.get(3).ok_or("missing fixture field")?).as_ptr().cast(),
            (*p.get(3).ok_or("missing fixture field")?).len(),
            w,
            blanks((*p.get(1).ok_or("missing fixture field")?)),
            &raw mut o,
            &raw mut *det,
        )
    };
    match number::parse_int_field(
        (*p.get(3).ok_or("missing fixture field")?),
        w,
        rb((*p.get(1).ok_or("missing fixture field")?)),
    ) {
        Ok(v) => assert!(s == 0 && v == o, "{line}"),
        Err(_) => assert!(s != 0 && o == 77, "{line}"),
    }

    Ok(())
}

fn check_radix(
    p: &[&str],
    line: &str,
    det: &mut rm_fortranio_detail,
) -> Result<(), Box<dyn core::error::Error>> {
    let (base, w): (u32, usize) = (
        (*p.get(1).ok_or("missing fixture field")?).parse()?,
        (*p.get(2).ok_or("missing fixture field")?).parse()?,
    );
    let mut o = 77u64;
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_parse_radix_field(
            (*p.get(3).ok_or("missing fixture field")?).as_ptr().cast(),
            (*p.get(3).ok_or("missing fixture field")?).len(),
            w,
            base,
            0,
            &raw mut o,
            &raw mut *det,
        )
    };
    match number::parse_radix_field(
        (*p.get(3).ok_or("missing fixture field")?),
        w,
        base,
        Blanks::Null,
    ) {
        Ok(v) => assert!(s == 0 && v == o, "{line}"),
        Err(_) => assert!(s != 0 && o == 77, "{line}"),
    }

    Ok(())
}

fn check_logical(
    p: &[&str],
    line: &str,
    det: &mut rm_fortranio_detail,
) -> Result<(), Box<dyn core::error::Error>> {
    let w: usize = (*p.get(1).ok_or("missing fixture field")?).parse()?;
    let mut o = 9i32;
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_parse_logical_field(
            (*p.get(2).ok_or("missing fixture field")?).as_ptr().cast(),
            (*p.get(2).ok_or("missing fixture field")?).len(),
            w,
            &raw mut o,
            &raw mut *det,
        )
    };
    match number::parse_logical_field((*p.get(2).ok_or("missing fixture field")?), w) {
        Ok(v) => assert!(s == 0 && o == i32::from(v), "{line}"),
        Err(_) => assert!(s != 0 && o == 9, "{line}"),
    }

    Ok(())
}

fn check_fixed(
    p: &[&str],
    line: &str,
    det: &mut rm_fortranio_detail,
) -> Result<(), Box<dyn core::error::Error>> {
    let x = f64::from_bits(u64::from_str_radix(
        (*p.get(1).ok_or("missing fixture field")?),
        16,
    )?);
    let d: usize = (*p.get(2).ok_or("missing fixture field")?).parse()?;
    let mut buf = [0u8; 600];
    let mut need = 0usize;
    let mut ex = 0i32;
    let (s, want) = if (*p.get(0).ok_or("missing fixture field")?) == "FIXED" {
        (
            // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
            unsafe {
                rm_fortranio_digits_fixed(
                    x,
                    d,
                    buf.as_mut_ptr().cast(),
                    buf.len(),
                    &raw mut need,
                    &raw mut *det,
                )
            },
            number::digits_fixed(x, d),
        )
    } else {
        let (m, e) = number::digits_exp(x, d);
        (
            // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
            unsafe {
                rm_fortranio_digits_exp(
                    x,
                    d,
                    buf.as_mut_ptr().cast(),
                    buf.len(),
                    &raw mut need,
                    &raw mut ex,
                    &raw mut *det,
                )
            },
            {
                assert_eq!(ex, e, "{line}");
                m
            },
        )
    };
    assert_eq!(s, 0, "{line}");
    assert_eq!(cstr(&buf)?, want, "{line}");
    assert_eq!(need, want.len() + 1);

    Ok(())
}

#[test]
fn number_fixtures_match_rust_bits() -> Result<(), Box<dyn core::error::Error>> {
    let mut count = 0;
    for line in NUM.lines() {
        let p: Vec<&str> = line.split('|').collect();
        let mut det = detail();

        match (*p.get(0).ok_or("missing fixture field")?) {
            "FREE" => check_free(&p, line, &mut det)?,
            "FREE4" => check_free4(&p, line, &mut det)?,
            "FIELD" => check_field(&p, line, &mut det)?,
            "INT" => check_int(&p, line, &mut det)?,
            "RADIX" => check_radix(&p, line, &mut det)?,
            "LOGICAL" => check_logical(&p, line, &mut det)?,
            "FIXED" | "EXP" => check_fixed(&p, line, &mut det)?,
            _ => continue,
        }
        count += 1;
    }
    assert!(count > 900, "{count}");
    Ok(())
}

fn to_c(spec: &str) -> Result<Vec<(rm_fortranio_value, String)>, Box<dyn core::error::Error>> {
    let mut v = Vec::new();
    if spec == "NONE" {
        return Ok(v);
    }
    for t in spec.split(';') {
        let (k, x) = t.split_once(':').ok_or("missing fixture kind")?;
        let mut c = rm_fortranio_value {
            kind: 0,
            i: 0,
            re: 0.0,
            im: 0.0,
            text: null_mut(),
            text_len: 0,
        };
        let mut txt = String::new();
        match k {
            "I4" => {
                c.kind = RM_FORTRANIO_KIND_INT4;
                c.i = x.parse()?;
            }
            "I8" => {
                c.kind = RM_FORTRANIO_KIND_INT8;
                c.i = x.parse()?;
            }
            "R4" => {
                c.kind = RM_FORTRANIO_KIND_REAL4;
                c.re = f64::from(f32::from_bits(u32::from_str_radix(x, 16)?));
            }
            "R8" => {
                c.kind = RM_FORTRANIO_KIND_REAL8;
                c.re = f64::from_bits(u64::from_str_radix(x, 16)?);
            }
            "L" => {
                c.kind = RM_FORTRANIO_KIND_LOGICAL;
                c.i = i64::from(x == "T");
            }
            "A" => {
                c.kind = RM_FORTRANIO_KIND_TEXT;
                txt = x.to_string();
            }
            _ => return Err(format!("unknown fixture kind: {t}").into()),
        }
        v.push((c, txt));
    }
    for (c, t) in &mut v {
        if c.kind == RM_FORTRANIO_KIND_TEXT {
            c.text = t.as_ptr().cast_mut().cast();
            c.text_len = t.len();
        }
    }
    Ok(v)
}

fn refs(spec: &str) -> Result<Vec<ValueRef<'_>>, Box<dyn core::error::Error>> {
    if spec == "NONE" {
        return Ok(Vec::new());
    }
    spec.split(';')
        .map(|t| {
            let (kind, value) = t.split_once(':').ok_or("missing fixture kind")?;
            Ok(match kind {
                "I4" => ValueRef::Int4(value.parse()?),
                "I8" => ValueRef::Int(value.parse()?),
                "R4" => ValueRef::Real4(f32::from_bits(u32::from_str_radix(value, 16)?)),
                "R8" => ValueRef::Real8(f64::from_bits(u64::from_str_radix(value, 16)?)),
                "L" => ValueRef::Logical(value == "T"),
                "A" => ValueRef::Text(value),
                _ => return Err(format!("unknown fixture kind: {kind}").into()),
            })
        })
        .collect()
}

#[test]
fn format_write_fixtures_match_rust() -> Result<(), Box<dyn core::error::Error>> {
    let mut seen = std::collections::BTreeSet::new();
    for line in FMT.lines() {
        let p: Vec<&str> = line.splitn(4, '|').collect();
        if !seen.insert((
            (*p.get(0).ok_or("missing fixture field")?).to_string(),
            (*p.get(1).ok_or("missing fixture field")?).to_string(),
        )) {
            continue;
        }
        let vals = to_c((*p.get(1).ok_or("missing fixture field")?))?;
        let f = Format::parse((*p.get(0).ok_or("missing fixture field")?));
        let mut h: *mut rm_fortranio_format = null_mut();
        let mut det = detail();
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        let s = unsafe {
            rm_fortranio_format_parse(
                (*p.get(0).ok_or("missing fixture field")?).as_ptr().cast(),
                (*p.get(0).ok_or("missing fixture field")?).len(),
                &raw mut h,
                &raw mut det,
            )
        };
        let f = match f {
            Err(_) => {
                assert!(s != 0 && h.is_null(), "{line}");
                continue;
            }
            Ok(f) => {
                assert_eq!(s, 0, "{line}");
                f
            }
        };
        let want = write_formatted(&f, &refs((*p.get(1).ok_or("missing fixture field")?))?);
        let cv: Vec<_> = vals.iter().map(|v| v.0).collect();
        let mut buf = vec![0u8; 4096];
        let mut need = 0usize;
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        let s = unsafe {
            rm_fortranio_format_write(
                h,
                cv.as_ptr(),
                cv.len(),
                buf.as_mut_ptr().cast(),
                buf.len(),
                &raw mut need,
                &raw mut det,
            )
        };
        match want {
            Ok(r) => {
                assert_eq!(s, 0, "{line}");
                let mut t = String::new();
                for x in r {
                    t.push_str(&x);
                    t.push('\n');
                }
                assert_eq!(cstr(&buf)?, t, "{line}");
            }
            Err(_) => assert!(s != 0, "{line}"),
        }

        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe { rm_fortranio_format_free(h) };
    }
    assert!(seen.len() > 100);
    Ok(())
}

#[test]
fn null_pointer_and_bad_input_write_nothing() -> Result<(), Box<dyn core::error::Error>> {
    let mut det = detail();
    let mut o = 1.5f64;
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe { rm_fortranio_parse_real_free(null(), 3, &raw mut o, &raw mut det) };
    assert_eq!(s, RM_FORTRANIO_NULL_POINTER);
    assert_eq!(o, 1.5);
    assert_eq!(det.kind, RM_FORTRANIO_NULL_POINTER);
    assert_eq!(
        cstr(&det.arg.map(|c| u8::from_ne_bytes(c.to_ne_bytes())))?,
        "text"
    );
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s =
        unsafe { rm_fortranio_parse_real_free(b"abc".as_ptr().cast(), 3, null_mut(), null_mut()) };
    assert_eq!(s, RM_FORTRANIO_NULL_POINTER);
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_parse_real_free(b"abc".as_ptr().cast(), 3, &raw mut o, &raw mut det)
    };
    assert_eq!(s, RM_FORTRANIO_INVALID_INPUT);
    assert_eq!(o, 1.5);
    assert_ne!(
        cstr(&det.reason.map(|c| u8::from_ne_bytes(c.to_ne_bytes())))?.len(),
        0
    );
    // overflow
    let mut i = 5i64;
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_parse_int_field(
            b"99999999999999999999".as_ptr().cast(),
            20,
            20,
            0,
            &raw mut i,
            &raw mut det,
        )
    };
    assert_eq!(s, RM_FORTRANIO_OVERFLOW);
    assert_eq!(i, 5);
    // short buffer: LENGTH, needed set, buffer unchanged
    let mut buf = [b'x'; 4];
    let mut need = 0usize;
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_digits_fixed(
            123.456,
            3,
            buf.as_mut_ptr().cast(),
            4,
            &raw mut need,
            &raw mut det,
        )
    };
    assert_eq!(s, RM_FORTRANIO_LENGTH);
    assert_eq!(need, 8);
    assert_eq!(&buf, b"xxxx");
    // not UTF-8
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_parse_real_free([0xffu8].as_ptr().cast(), 1, &raw mut o, &raw mut det)
    };
    assert_eq!(s, RM_FORTRANIO_INVALID_INPUT);
    check_bad_handles(&mut det);
    Ok(())
}

#[test]
fn records_round_trip_and_list_and_compare() {
    let mut det = detail();
    let mut w: *mut rm_fortranio_writer = null_mut();
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe { rm_fortranio_writer_new(4, 0, &raw mut w, &raw mut det) },
        0
    );
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe { rm_fortranio_writer_write(w, b"abc".as_ptr(), 3, &raw mut det) },
        0
    );
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe { rm_fortranio_writer_write(w, null(), 0, &raw mut det) },
        0
    );
    let mut buf = [0u8; 64];
    let mut need = 0usize;
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe { rm_fortranio_writer_bytes(w, buf.as_mut_ptr(), 64, &raw mut need, &raw mut det) },
        0
    );
    assert_eq!(need, 4 + 3 + 4 + 8);
    let mut r: *mut rm_fortranio_records = null_mut();
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe { rm_fortranio_records_new(buf.as_ptr(), need, 4, 0, &raw mut r, &raw mut det) },
        0
    );
    let (mut out, mut n, mut has) = ([0u8; 8], 0usize, 0i32);
    check_record_reads(r, &mut out, &mut n, &mut has, &mut det);

    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    unsafe { rm_fortranio_records_free(r) };

    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    unsafe { rm_fortranio_writer_free(w) };
}

#[test]
fn list_round_trip() -> Result<(), Box<dyn core::error::Error>> {
    let mut det = detail();
    let mut need = 0usize;
    // list read and write
    let mut v = [
        rm_fortranio_value {
            kind: RM_FORTRANIO_KIND_INT4,
            i: 0,
            re: 0.0,
            im: 0.0,
            text: null_mut(),
            text_len: 0,
        },
        rm_fortranio_value {
            kind: RM_FORTRANIO_KIND_REAL8,
            i: 0,
            re: 0.0,
            im: 0.0,
            text: null_mut(),
            text_len: 0,
        },
    ];
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe {
            rm_fortranio_list_read(
                b"7 2.5".as_ptr().cast(),
                5,
                0,
                v.as_mut_ptr(),
                2,
                null_mut(),
                &raw mut det,
            )
        },
        0
    );
    assert_eq!((v[0].i, v[1].re), (7, 2.5));
    let mut out = [0u8; 100];
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe {
            rm_fortranio_list_write(
                v.as_ptr(),
                2,
                0,
                out.as_mut_ptr().cast(),
                100,
                &raw mut need,
                &raw mut det,
            )
        },
        0
    );
    assert_eq!(cstr(&out)?, "           7   2.5000000000000000     \n");

    Ok(())
}

#[test]
fn compare_reports_difference() -> Result<(), Box<dyn core::error::Error>> {
    let mut det = detail();
    let mut need = 0usize;
    // compare
    let (a, b) = ("1.0 2.0\n", "1.0 2.5\n");
    let mut eq = 9i32;
    let mut rep = [0u8; 1000];
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_compare_text(
            a.as_ptr().cast(),
            a.len(),
            b.as_ptr().cast(),
            b.len(),
            null(),
            rep.as_mut_ptr().cast(),
            1000,
            &raw mut need,
            &raw mut eq,
            &raw mut det,
        )
    };
    assert_eq!((s, eq), (0, 0));
    assert!(cstr(&rep)?.starts_with("DIFFERENT"));

    Ok(())
}

#[test]
fn four_threads_get_the_same_results() {
    let hs: Vec<_> = (0..4)
        .map(|t| {
            std::thread::spawn(move || {
                for k in 0..2000 {
                    let text = format!("{}.{}E{}", t + 1, k, k % 7);
                    let mut o = 0f64;
                    let mut det = detail();
                    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
                    let s = unsafe {
                        rm_fortranio_parse_real_free(
                            text.as_ptr().cast(),
                            text.len(),
                            &raw mut o,
                            &raw mut det,
                        )
                    };
                    assert_eq!(s, 0);
                    assert_eq!(
                        o.to_bits(),
                        number::parse_real_free(&text).unwrap().to_bits()
                    );
                    let mut bad = 0f64;
                    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
                    let s = unsafe {
                        rm_fortranio_parse_real_free(
                            b"x".as_ptr().cast(),
                            1,
                            &raw mut bad,
                            &raw mut det,
                        )
                    };
                    assert_eq!(s, RM_FORTRANIO_INVALID_INPUT);
                    assert_eq!(det.kind, RM_FORTRANIO_INVALID_INPUT);
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
}

fn check_bad_handles(det: &mut rm_fortranio_detail) {
    let mut need = 0usize;
    // bad format and null handle
    let mut h: *mut rm_fortranio_format = null_mut();
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s =
        unsafe { rm_fortranio_format_parse(b"(I".as_ptr().cast(), 2, &raw mut h, &raw mut *det) };
    assert_eq!(s, RM_FORTRANIO_INVALID_INPUT);
    assert!(h.is_null());
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_format_write(
            null(),
            null(),
            0,
            null_mut(),
            0,
            &raw mut need,
            &raw mut *det,
        )
    };
    assert_eq!(s, RM_FORTRANIO_NULL_POINTER);
    // unknown kind code
    let mut v = rm_fortranio_value {
        kind: 99,
        i: 0,
        re: 0.0,
        im: 0.0,
        text: null_mut(),
        text_len: 0,
    };
    // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
    let s = unsafe {
        rm_fortranio_list_read(
            b"1".as_ptr().cast(),
            1,
            0,
            &raw mut v,
            1,
            null_mut(),
            &raw mut *det,
        )
    };
    assert_eq!(s, RM_FORTRANIO_INVALID_INPUT);
    // bad layout
    let mut r: *mut rm_fortranio_records = null_mut();
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe { rm_fortranio_records_new(null(), 0, 3, 0, &raw mut r, null_mut()) },
        RM_FORTRANIO_INVALID_INPUT
    );
    assert!(r.is_null());
}

fn check_record_reads(
    r: *mut rm_fortranio_records,
    out: &mut [u8; 8],
    n: &mut usize,
    has: &mut i32,
    det: &mut rm_fortranio_detail,
) {
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe {
            rm_fortranio_records_next(
                r,
                out.as_mut_ptr(),
                2,
                &raw mut *n,
                &raw mut *has,
                &raw mut *det,
            )
        },
        RM_FORTRANIO_LENGTH
    );
    assert_eq!(*n, 3);
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe {
            rm_fortranio_records_next(
                r,
                out.as_mut_ptr(),
                8,
                &raw mut *n,
                &raw mut *has,
                &raw mut *det,
            )
        },
        0
    );
    assert_eq!((*has, *n, &out[..3]), (1, 3, &b"abc"[..]));
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe {
            rm_fortranio_records_next(
                r,
                out.as_mut_ptr(),
                8,
                &raw mut *n,
                &raw mut *has,
                &raw mut *det,
            )
        },
        0
    );
    assert_eq!((*has, *n), (1, 0));
    assert_eq!(
        // SAFETY: input and output buffers live through the call; handles are live or null to test validation.
        unsafe {
            rm_fortranio_records_next(
                r,
                out.as_mut_ptr(),
                8,
                &raw mut *n,
                &raw mut *has,
                &raw mut *det,
            )
        },
        0
    );
    assert_eq!(*has, 0);
}
