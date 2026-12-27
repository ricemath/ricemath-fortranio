//! Replays the fixtures of the root crate through the C exports and compares the bits with the Rust results.
#![expect(
    clippy::cognitive_complexity,
    clippy::indexing_slicing,
    clippy::multiple_unsafe_ops_per_block,
    clippy::panic,
    clippy::std_instead_of_core,
    clippy::undocumented_unsafe_blocks,
    clippy::unwrap_used,
    trivial_casts,
    reason = "test code: unwrap, indexing and casts stop a failing test at once"
)]
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]

use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::write::write_formatted;
use ricemath_fortranio::number::{self, Blanks};
use ricemath_fortranio::value::ValueRef;
use ricemath_fortranio_capi::*;
use std::ptr::{null, null_mut};

const NUM: &str = include_str!("../../tests/data/numread.out");
const FMT: &str = include_str!("../../tests/data/fmtwrite.out");

fn blanks(m: &str) -> i32 {
    i32::from(m == "Z")
}
fn rb(m: &str) -> Blanks {
    if m == "Z" { Blanks::Zero } else { Blanks::Null }
}

fn cstr(buf: &[u8]) -> String {
    let n = buf.iter().position(|&c| c == 0).unwrap();
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

#[test]
fn number_fixtures_match_rust_bits() {
    let mut count = 0;
    for line in NUM.lines() {
        let p: Vec<&str> = line.split('|').collect();
        let mut det = unsafe { std::mem::zeroed::<rm_fortranio_detail>() };
        unsafe {
            match p[0] {
                "FREE" => {
                    let mut o = 1.5f64;
                    let s = rm_fortranio_parse_real_free(
                        p[1].as_ptr().cast(),
                        p[1].len(),
                        &mut o,
                        &mut det,
                    );
                    match number::parse_real_free(p[1]) {
                        Ok(v) => assert!(
                            s == 0 && (v.to_bits() == o.to_bits() || v.is_nan()),
                            "{line}"
                        ),
                        Err(_) => assert!(s != 0 && o == 1.5, "{line}"),
                    }
                }
                "FREE4" => {
                    let mut o = 1.5f32;
                    let s = rm_fortranio_parse_real_free_f32(
                        p[1].as_ptr().cast(),
                        p[1].len(),
                        &mut o,
                        &mut det,
                    );
                    match number::parse_real_free_f32(p[1]) {
                        Ok(v) => assert!(
                            s == 0 && (v.to_bits() == o.to_bits() || v.is_nan()),
                            "{line}"
                        ),
                        Err(_) => assert!(s != 0 && o == 1.5, "{line}"),
                    }
                }
                "FIELD" => {
                    let (k, w, d): (i32, usize, usize) = (
                        p[2].parse().unwrap(),
                        p[3].parse().unwrap(),
                        p[4].parse().unwrap(),
                    );
                    let mut o = 1.5f64;
                    let s = rm_fortranio_parse_real_field(
                        p[5].as_ptr().cast(),
                        p[5].len(),
                        w,
                        d,
                        k,
                        blanks(p[1]),
                        &mut o,
                        &mut det,
                    );
                    match number::parse_real_field(p[5], w, d, k, rb(p[1])) {
                        Ok(v) => assert!(
                            s == 0 && (v.to_bits() == o.to_bits() || v.is_nan()),
                            "{line}"
                        ),
                        Err(_) => assert!(s != 0 && o == 1.5, "{line}"),
                    }
                }
                "INT" => {
                    let w: usize = p[2].parse().unwrap();
                    let mut o = 77i64;
                    let s = rm_fortranio_parse_int_field(
                        p[3].as_ptr().cast(),
                        p[3].len(),
                        w,
                        blanks(p[1]),
                        &mut o,
                        &mut det,
                    );
                    match number::parse_int_field(p[3], w, rb(p[1])) {
                        Ok(v) => assert!(s == 0 && v == o, "{line}"),
                        Err(_) => assert!(s != 0 && o == 77, "{line}"),
                    }
                }
                "RADIX" => {
                    let (base, w): (u32, usize) = (p[1].parse().unwrap(), p[2].parse().unwrap());
                    let mut o = 77u64;
                    let s = rm_fortranio_parse_radix_field(
                        p[3].as_ptr().cast(),
                        p[3].len(),
                        w,
                        base,
                        0,
                        &mut o,
                        &mut det,
                    );
                    match number::parse_radix_field(p[3], w, base, Blanks::Null) {
                        Ok(v) => assert!(s == 0 && v == o, "{line}"),
                        Err(_) => assert!(s != 0 && o == 77, "{line}"),
                    }
                }
                "LOGICAL" => {
                    let w: usize = p[1].parse().unwrap();
                    let mut o = 9i32;
                    let s = rm_fortranio_parse_logical_field(
                        p[2].as_ptr().cast(),
                        p[2].len(),
                        w,
                        &mut o,
                        &mut det,
                    );
                    match number::parse_logical_field(p[2], w) {
                        Ok(v) => assert!(s == 0 && o == i32::from(v), "{line}"),
                        Err(_) => assert!(s != 0 && o == 9, "{line}"),
                    }
                }
                "FIXED" | "EXP" => {
                    let x = f64::from_bits(u64::from_str_radix(p[1], 16).unwrap());
                    let d: usize = p[2].parse().unwrap();
                    let mut buf = [0u8; 600];
                    let mut need = 0usize;
                    let mut ex = 0i32;
                    let (s, want) = if p[0] == "FIXED" {
                        (
                            rm_fortranio_digits_fixed(
                                x,
                                d,
                                buf.as_mut_ptr().cast(),
                                buf.len(),
                                &mut need,
                                &mut det,
                            ),
                            number::digits_fixed(x, d),
                        )
                    } else {
                        let (m, e) = number::digits_exp(x, d);
                        (
                            rm_fortranio_digits_exp(
                                x,
                                d,
                                buf.as_mut_ptr().cast(),
                                buf.len(),
                                &mut need,
                                &mut ex,
                                &mut det,
                            ),
                            {
                                assert_eq!(ex, e, "{line}");
                                m
                            },
                        )
                    };
                    assert_eq!(s, 0, "{line}");
                    assert_eq!(cstr(&buf), want, "{line}");
                    assert_eq!(need, want.len() + 1);
                }
                _ => continue,
            }
        }
        count += 1;
    }
    assert!(count > 900, "{count}");
}

fn to_c(spec: &str) -> Vec<(rm_fortranio_value, String)> {
    let mut v = Vec::new();
    if spec == "NONE" {
        return v;
    }
    for t in spec.split(';') {
        let (k, x) = t.split_once(':').unwrap();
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
                c.i = x.parse().unwrap();
            }
            "I8" => {
                c.kind = RM_FORTRANIO_KIND_INT8;
                c.i = x.parse().unwrap();
            }
            "R4" => {
                c.kind = RM_FORTRANIO_KIND_REAL4;
                c.re = f64::from(f32::from_bits(u32::from_str_radix(x, 16).unwrap()));
            }
            "R8" => {
                c.kind = RM_FORTRANIO_KIND_REAL8;
                c.re = f64::from_bits(u64::from_str_radix(x, 16).unwrap());
            }
            "L" => {
                c.kind = RM_FORTRANIO_KIND_LOGICAL;
                c.i = i64::from(x == "T");
            }
            "A" => {
                c.kind = RM_FORTRANIO_KIND_TEXT;
                txt = x.to_string();
            }
            _ => panic!("{t}"),
        }
        v.push((c, txt));
    }
    for (c, t) in &mut v {
        if c.kind == RM_FORTRANIO_KIND_TEXT {
            c.text = t.as_ptr() as *mut _;
            c.text_len = t.len();
        }
    }
    v
}

fn refs<'a>(v: &'a [(rm_fortranio_value, String)]) -> Vec<ValueRef<'a>> {
    v.iter()
        .map(|(c, t)| match c.kind {
            RM_FORTRANIO_KIND_INT4 => ValueRef::Int4(c.i as i32),
            RM_FORTRANIO_KIND_INT8 => ValueRef::Int(c.i),
            RM_FORTRANIO_KIND_REAL4 => ValueRef::Real4(c.re as f32),
            RM_FORTRANIO_KIND_REAL8 => ValueRef::Real8(c.re),
            RM_FORTRANIO_KIND_LOGICAL => ValueRef::Logical(c.i != 0),
            _ => ValueRef::Text(t),
        })
        .collect()
}

#[test]
fn format_write_fixtures_match_rust() {
    let mut seen = std::collections::BTreeSet::new();
    for line in FMT.lines() {
        let p: Vec<&str> = line.splitn(4, '|').collect();
        if !seen.insert((p[0].to_string(), p[1].to_string())) {
            continue;
        }
        let vals = to_c(p[1]);
        let f = Format::parse(p[0]);
        let mut h: *mut rm_fortranio_format = null_mut();
        let mut det = unsafe { std::mem::zeroed::<rm_fortranio_detail>() };
        let s = unsafe {
            rm_fortranio_format_parse(p[0].as_ptr().cast(), p[0].len(), &mut h, &mut det)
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
        let want = write_formatted(&f, &refs(&vals));
        let cv: Vec<_> = vals.iter().map(|v| v.0).collect();
        let mut buf = vec![0u8; 4096];
        let mut need = 0usize;
        let s = unsafe {
            rm_fortranio_format_write(
                h,
                cv.as_ptr(),
                cv.len(),
                buf.as_mut_ptr().cast(),
                buf.len(),
                &mut need,
                &mut det,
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
                assert_eq!(cstr(&buf), t, "{line}");
            }
            Err(_) => assert!(s != 0, "{line}"),
        }
        unsafe { rm_fortranio_format_free(h) };
    }
    assert!(seen.len() > 100);
}

#[test]
fn null_pointer_and_bad_input_write_nothing() {
    unsafe {
        let mut det = std::mem::zeroed::<rm_fortranio_detail>();
        let mut o = 1.5f64;
        let s = rm_fortranio_parse_real_free(null(), 3, &mut o, &mut det);
        assert_eq!(s, RM_FORTRANIO_NULL_POINTER);
        assert_eq!(o, 1.5);
        assert_eq!(det.kind, RM_FORTRANIO_NULL_POINTER);
        assert_eq!(
            cstr(&det.arg.map(|c| u8::from_ne_bytes(c.to_ne_bytes()))),
            "text"
        );
        let s = rm_fortranio_parse_real_free(b"abc".as_ptr().cast(), 3, null_mut(), null_mut());
        assert_eq!(s, RM_FORTRANIO_NULL_POINTER);
        let s = rm_fortranio_parse_real_free(b"abc".as_ptr().cast(), 3, &mut o, &mut det);
        assert_eq!(s, RM_FORTRANIO_INVALID_INPUT);
        assert_eq!(o, 1.5);
        assert!(!cstr(&det.reason.map(|c| u8::from_ne_bytes(c.to_ne_bytes()))).is_empty());
        // overflow
        let mut i = 5i64;
        let s = rm_fortranio_parse_int_field(
            b"99999999999999999999".as_ptr().cast(),
            20,
            20,
            0,
            &mut i,
            &mut det,
        );
        assert_eq!(s, RM_FORTRANIO_OVERFLOW);
        assert_eq!(i, 5);
        // short buffer: LENGTH, needed set, buffer unchanged
        let mut buf = [b'x'; 4];
        let mut need = 0usize;
        let s =
            rm_fortranio_digits_fixed(123.456, 3, buf.as_mut_ptr().cast(), 4, &mut need, &mut det);
        assert_eq!(s, RM_FORTRANIO_LENGTH);
        assert_eq!(need, 8);
        assert_eq!(&buf, b"xxxx");
        // not UTF-8
        let s = rm_fortranio_parse_real_free([0xffu8].as_ptr().cast(), 1, &mut o, &mut det);
        assert_eq!(s, RM_FORTRANIO_INVALID_INPUT);
        // bad format and null handle
        let mut h: *mut rm_fortranio_format = null_mut();
        let s = rm_fortranio_format_parse(b"(I".as_ptr().cast(), 2, &mut h, &mut det);
        assert_eq!(s, RM_FORTRANIO_INVALID_INPUT);
        assert!(h.is_null());
        let s = rm_fortranio_format_write(null(), null(), 0, null_mut(), 0, &mut need, &mut det);
        assert_eq!(s, RM_FORTRANIO_NULL_POINTER);
        // unknown kind code
        let v = rm_fortranio_value {
            kind: 99,
            i: 0,
            re: 0.0,
            im: 0.0,
            text: null_mut(),
            text_len: 0,
        };
        let s = rm_fortranio_list_read(
            b"1".as_ptr().cast(),
            1,
            0,
            &v as *const _ as *mut _,
            1,
            null_mut(),
            &mut det,
        );
        assert_eq!(s, RM_FORTRANIO_INVALID_INPUT);
        // bad layout
        let mut r: *mut rm_fortranio_records = null_mut();
        assert_eq!(
            rm_fortranio_records_new(null(), 0, 3, 0, &mut r, null_mut()),
            RM_FORTRANIO_INVALID_INPUT
        );
        assert!(r.is_null());
    }
}

#[test]
fn records_round_trip_and_list_and_compare() {
    unsafe {
        let mut det = std::mem::zeroed::<rm_fortranio_detail>();
        let mut w: *mut rm_fortranio_writer = null_mut();
        assert_eq!(rm_fortranio_writer_new(4, 0, &mut w, &mut det), 0);
        assert_eq!(
            rm_fortranio_writer_write(w, b"abc".as_ptr(), 3, &mut det),
            0
        );
        assert_eq!(rm_fortranio_writer_write(w, null(), 0, &mut det), 0);
        let mut buf = [0u8; 64];
        let mut need = 0usize;
        assert_eq!(
            rm_fortranio_writer_bytes(w, buf.as_mut_ptr(), 64, &mut need, &mut det),
            0
        );
        assert_eq!(need, 4 + 3 + 4 + 8);
        let mut r: *mut rm_fortranio_records = null_mut();
        assert_eq!(
            rm_fortranio_records_new(buf.as_ptr(), need, 4, 0, &mut r, &mut det),
            0
        );
        let (mut out, mut n, mut has) = ([0u8; 8], 0usize, 0i32);
        assert_eq!(
            rm_fortranio_records_next(r, out.as_mut_ptr(), 2, &mut n, &mut has, &mut det),
            RM_FORTRANIO_LENGTH
        );
        assert_eq!(n, 3);
        assert_eq!(
            rm_fortranio_records_next(r, out.as_mut_ptr(), 8, &mut n, &mut has, &mut det),
            0
        );
        assert_eq!((has, n, &out[..3]), (1, 3, &b"abc"[..]));
        assert_eq!(
            rm_fortranio_records_next(r, out.as_mut_ptr(), 8, &mut n, &mut has, &mut det),
            0
        );
        assert_eq!((has, n), (1, 0));
        assert_eq!(
            rm_fortranio_records_next(r, out.as_mut_ptr(), 8, &mut n, &mut has, &mut det),
            0
        );
        assert_eq!(has, 0);
        rm_fortranio_records_free(r);
        rm_fortranio_writer_free(w);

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
            rm_fortranio_list_read(
                b"7 2.5".as_ptr().cast(),
                5,
                0,
                v.as_mut_ptr(),
                2,
                null_mut(),
                &mut det
            ),
            0
        );
        assert_eq!((v[0].i, v[1].re), (7, 2.5));
        let mut out = [0u8; 100];
        assert_eq!(
            rm_fortranio_list_write(
                v.as_ptr(),
                2,
                0,
                out.as_mut_ptr().cast(),
                100,
                &mut need,
                &mut det
            ),
            0
        );
        assert_eq!(cstr(&out), "           7   2.5000000000000000     \n");

        // compare
        let (a, b) = ("1.0 2.0\n", "1.0 2.5\n");
        let mut eq = 9i32;
        let mut rep = [0u8; 1000];
        let s = rm_fortranio_compare_text(
            a.as_ptr().cast(),
            a.len(),
            b.as_ptr().cast(),
            b.len(),
            null(),
            rep.as_mut_ptr().cast(),
            1000,
            &mut need,
            &mut eq,
            &mut det,
        );
        assert_eq!((s, eq), (0, 0));
        assert!(cstr(&rep).starts_with("DIFFERENT"));
    }
}

#[test]
fn four_threads_get_the_same_results() {
    let hs: Vec<_> = (0..4)
        .map(|t| {
            std::thread::spawn(move || {
                for k in 0..2000 {
                    let text = format!("{}.{}E{}", t + 1, k, k % 7);
                    let mut o = 0f64;
                    let mut det = unsafe { std::mem::zeroed::<rm_fortranio_detail>() };
                    let s = unsafe {
                        rm_fortranio_parse_real_free(
                            text.as_ptr().cast(),
                            text.len(),
                            &mut o,
                            &mut det,
                        )
                    };
                    assert_eq!(s, 0);
                    assert_eq!(
                        o.to_bits(),
                        number::parse_real_free(&text).unwrap().to_bits()
                    );
                    let mut bad = 0f64;
                    let s = unsafe {
                        rm_fortranio_parse_real_free(b"x".as_ptr().cast(), 1, &mut bad, &mut det)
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
