//! Number reading and exact digits, checked against the output of tests/oracle/numread.f90 (gfortran).

use ricemath_fortranio::number::{
    Blanks, digits_exp, digits_fixed, parse_int_field, parse_logical_field, parse_radix_field,
    parse_real_field, parse_real_free, parse_real_free_f32,
};

const DATA: &str = include_str!("data/numread.out");

fn bits64(r: Result<f64, ricemath_fortranio::value::Error>) -> String {
    r.map_or_else(
        |_| "ERR".into(),
        |v| {
            if v.is_nan() {
                "NAN".into()
            } else {
                format!("{:016X}", v.to_bits())
            }
        },
    )
}

fn blanks(m: &str) -> Blanks {
    if m == "Z" { Blanks::Zero } else { Blanks::Null }
}

#[test]
fn readers_match_gfortran() {
    let mut count = 0;
    for line in DATA.lines() {
        let p: Vec<&str> = line.split('|').collect();
        let (got, want) = match p[0] {
            "FREE" => (bits64(parse_real_free(p[1])), p[2].to_string()),
            "FREE4" => {
                let g = parse_real_free_f32(p[1])
                    .map_or("ERR".into(), |v| format!("{:08X}", v.to_bits()));
                (g, p[2].to_string())
            }
            "FIELD" => {
                let (k, w, d): (i32, usize, usize) = (
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                    p[4].parse().unwrap(),
                );
                (
                    bits64(parse_real_field(p[5], w, d, k, blanks(p[1]))),
                    p[6].to_string(),
                )
            }
            "INT" => {
                let w: usize = p[2].parse().unwrap();
                (
                    parse_int_field(p[3], w, blanks(p[1])).map_or("ERR".into(), |v| v.to_string()),
                    p[4].to_string(),
                )
            }
            "RADIX" => {
                let (base, w): (u32, usize) = (p[1].parse().unwrap(), p[2].parse().unwrap());
                let g = parse_radix_field(p[3], w, base, Blanks::Null)
                    .map_or("ERR".into(), |v| format!("{v:016X}"));
                (g, p[4].to_string())
            }
            "LOGICAL" => {
                let w: usize = p[1].parse().unwrap();
                let g = parse_logical_field(p[2], w).map_or("ERR", |v| if v { "T" } else { "F" });
                (g.to_string(), p[3].to_string())
            }
            _ => continue,
        };
        assert_eq!(got, want, "line: {line}");
        count += 1;
    }
    assert!(count > 500);
}

fn bits_of(h: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(h, 16).unwrap())
}

#[test]
fn digits_match_gfortran() {
    let mut count = 0;
    for line in DATA.lines() {
        let p: Vec<&str> = line.split('|').collect();
        match p[0] {
            "FIXED" => {
                let d: usize = p[2].parse().unwrap();
                assert_eq!(
                    digits_fixed(bits_of(p[1]), d),
                    p[3].trim_end_matches('.'),
                    "line: {line}"
                );
            }
            "EXP" => {
                let n: usize = p[2].parse().unwrap();
                let (mant, exp) = p[3].split_once('E').unwrap();
                let digits = mant.replace('.', "");
                assert_eq!(
                    digits_exp(bits_of(p[1]), n),
                    (digits, exp.parse::<i32>().unwrap()),
                    "line: {line}"
                );
            }
            _ => continue,
        }
        count += 1;
    }
    assert!(count > 400);
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn digits_equal_exact_rounding_for_100000_values() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    for i in 0..100_000u32 {
        let exp = 1023 + (r.next() % 120) - 60;
        let mut x = f64::from_bits((exp << 52) | (r.next() & ((1 << 52) - 1)));
        if i % 7 == 0 {
            // a short binary fraction: many exact ties
            x = f64::from((r.next() % 4000) as u32) / 64.0;
        }
        let d = (r.next() % 14) as usize;
        let n = 1 + (r.next() % 20) as usize;
        // core::fmt with a precision is exact, and ties go to even; here it is the cross-check
        assert_eq!(digits_fixed(x, d), format!("{x:.d$}"), "fixed {x:e} {d}");
        let want = format!("{:.*e}", n - 1, x);
        let (m, e) = want.split_once('e').unwrap();
        assert_eq!(
            digits_exp(x, n),
            (m.replace('.', ""), e.parse::<i32>().unwrap()),
            "exp {x:e} {n}"
        );
    }
}

#[test]
fn ties_go_to_even() {
    assert_eq!(digits_fixed(0.25, 1), "0.2");
    assert_eq!(digits_fixed(0.35, 1), "0.3");
    assert_eq!(digits_fixed(0.75, 1), "0.8");
    assert_eq!(digits_fixed(2.5, 0), "2");
    assert_eq!(digits_fixed(0.0, 2), "0.00");
    assert_eq!(digits_exp(0.0, 3), ("000".into(), 0));
    assert_eq!(digits_fixed(f64::NAN, 2), "");
}

#[test]
fn specific_rules() {
    assert_eq!(
        parse_real_field("  1234", 6, 2, 0, Blanks::Null).unwrap(),
        12.34
    );
    assert!(parse_real_free("").is_err());
    assert_eq!(parse_real_free("1.5x").unwrap_err().position, 3);
    assert_eq!(
        parse_int_field("9223372036854775808", 19, Blanks::Null)
            .unwrap_err()
            .kind,
        ricemath_fortranio::value::ErrorKind::Overflow
    );
}

#[test]
fn random_input_never_panics() {
    let mut r = Rng(0x1234_5678_9ABC_DEF1);
    let alphabet = b" 0123456789.+-eEdDqQ()infINFnaNTtFf,*'/\x80\xff";
    for _ in 0..30_000 {
        let len = (r.next() % 24) as usize;
        let bytes: Vec<u8> = (0..len)
            .map(|_| {
                if r.next() % 4 == 0 {
                    u8::try_from(r.next() & 0xff).unwrap_or_default()
                } else {
                    alphabet[usize::try_from(r.next() % alphabet.len() as u64).unwrap_or_default()]
                }
            })
            .collect();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let w = (r.next() % 30) as usize;
        let d = (r.next() % 8) as usize;
        let k = (r.next() % 9) as i32 - 4;
        let b = if r.next() % 2 == 0 {
            Blanks::Null
        } else {
            Blanks::Zero
        };
        let _ = parse_real_free(&text);
        let _ = parse_real_free_f32(&text);
        let _ = parse_real_field(&text, w, d, k, b);
        let _ = parse_int_field(&text, w, b);
        let _ = parse_logical_field(&text, w);
        for radix in [2, 8, 16, 7] {
            let _ = parse_radix_field(&text, w, radix, b);
        }
        let _ = ricemath_fortranio::format::Format::parse(&text);
        let x = f64::from_bits(r.next());
        let _ = digits_fixed(x, d);
        let _ = digits_exp(x, d);
    }
}
