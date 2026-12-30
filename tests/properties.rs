//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_fortranio::compare::{Options, compare_arrays, compare_text};
use ricemath_fortranio::fixed::expand_tabs;
use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::read::read_formatted;
use ricemath_fortranio::format::write::write_formatted;
use ricemath_fortranio::list::{read_list, write_list};
use ricemath_fortranio::number::{digits_exp, digits_fixed, parse_real_free};
use ricemath_fortranio::unformatted::*;
use ricemath_fortranio::value::{Kind, Value, ValueRef};

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// A whole number from a number of the generator, rounded to the nearest.
fn whole(x: f64) -> usize {
    format!("{x:.0}").parse().unwrap()
}

/// The nearest `f32`.
fn single(x: f64) -> f32 {
    format!("{x:e}").parse().unwrap()
}

/// The text of a digit string with its decimal exponent, as a number.
fn from_digits((digits, exp): (String, i32)) -> f64 {
    let text = format!("0.{digits}e{}", exp + 1);
    parse_real_free(&text).unwrap()
}

#[test]
fn the_shortest_text_of_a_real_reads_back_to_the_same_bits() {
    law(13, [(-300.0, 300.0), (-1.0, 1.0)], |[e, m]| {
        let x = m * 10f64.powf(e);
        let got = parse_real_free(&format!("{x:e}")).unwrap();
        assert_eq!(got.to_bits(), x.to_bits(), "{x:e}");
        let got = parse_real_free(&format!("{x:?}")).unwrap();
        assert_eq!(got.to_bits(), x.to_bits(), "{x:?}");
    });
}

#[test]
fn seventeen_digits_of_a_real_read_back_to_the_same_bits() {
    law(29, [(-300.0, 300.0), (0.1, 1.0)], |[e, m]| {
        let x = m * 10f64.powf(e);
        let back = from_digits(digits_exp(x, 17));
        assert_eq!(back.to_bits(), x.to_bits(), "{x:e}");
    });
}

#[test]
fn digits_fixed_is_within_half_a_unit_of_the_last_digit() {
    law(31, [(0.0, 1.0e6), (0.0, 8.0)], |[x, d]| {
        let d = whole(d);
        let got = parse_real_free(&digits_fixed(x, d)).unwrap();
        let half = 0.5 * 10f64.powi(-i32::try_from(d).unwrap());
        assert!(
            (got - x).abs() <= half + 4.0 * f64::EPSILON * x,
            "{x} with {d}: {got}"
        );
    });
}

#[test]
fn a_formatted_real_with_enough_digits_reads_back_to_the_same_bits() {
    let write = Format::parse("(ES26.17E3)").unwrap();
    let read = Format::parse("(ES26.17E3)").unwrap();
    law(37, [(-300.0, 300.0), (-1.0, 1.0)], |[e, m]| {
        let x = m * 10f64.powf(e);
        let lines = write_formatted(&write, &[ValueRef::Real8(x)]).unwrap();
        let mut out = Vec::new();
        let line: Vec<&str> = lines.iter().map(String::as_str).collect();
        read_formatted(&read, &line, &[Kind::Real8], &mut out).unwrap();
        assert_eq!(out, [Value::Real8(x)], "{x:e}");
    });
}

#[test]
fn a_list_output_of_a_real_reads_back_to_the_same_bits() {
    law(41, [(-300.0, 300.0), (-1.0, 1.0)], |[e, m]| {
        let x = m * 10f64.powf(e);
        let lines = write_list(&[ValueRef::Real8(x), ValueRef::Real8(-x)], 132);
        let mut out = [Value::Real8(0.0), Value::Real8(0.0)];
        read_list(&lines.join("\n"), &[Kind::Real8; 2], &mut out).unwrap();
        assert_eq!(out, [Value::Real8(x), Value::Real8(-x)], "{x:e}");
    });
}

#[test]
fn a_record_encoded_in_either_byte_order_reads_back_the_same() {
    law(43, [(-1.0e300, 1.0e300), (-1.0e6, 1.0e6)], |[a, b]| {
        for endian in [Endian::Little, Endian::Big] {
            let mut enc = RecordEncoder::new(endian);
            enc.put(a).put(single(b)).put_complex(a, b);
            let bytes = enc.into_bytes();
            let mut r = RecordReader::new(&bytes, endian);
            assert_eq!(r.get::<f64>().unwrap().to_bits(), a.to_bits());
            assert_eq!(r.get::<f32>().unwrap().to_bits(), (single(b)).to_bits());
            assert_eq!(r.complex::<f64>().unwrap(), (a, b));
            r.finish().unwrap();
        }
    });
}

#[test]
fn records_written_with_any_subrecord_limit_read_back_and_the_layout_is_found() {
    law(47, [(1.0, 40.0), (4.0, 20.0)], |[n, limit]| {
        let data: Vec<u8> = (0..u8::try_from(whole(n)).unwrap()).collect();
        for marker in [MarkerSize::Four, MarkerSize::Eight] {
            let layout = Layout {
                marker,
                endian: Endian::Little,
            };
            let mut w = RecordWriter::new(layout).with_max_subrecord(whole(limit));
            w.write_record(&data);
            w.write_record(&data);
            let bytes = w.into_bytes();
            let got: Vec<Vec<u8>> = Records::new(&bytes, layout)
                .map(|r| r.unwrap().into_owned())
                .collect();
            assert_eq!(got, [data.clone(), data.clone()]);
        }
    });
}

#[test]
fn a_direct_access_record_reads_back_at_its_offset() {
    law(53, [(1.0, 20.0), (1.0, 16.0)], |[n, len]| {
        let file = DirectFile::new(whole(len));
        let data: Vec<u8> = (0..u8::try_from(whole(len)).unwrap()).collect();
        let mut out = Vec::new();
        file.write_record(&mut out, u64::try_from(whole(n)).unwrap(), &data)
            .unwrap();
        assert_eq!(
            file.offset(u64::try_from(whole(n)).unwrap()).unwrap(),
            (u64::try_from(whole(n)).unwrap() - 1) * u64::try_from(whole(len)).unwrap()
        );
        assert_eq!(
            file.record(&out, u64::try_from(whole(n)).unwrap()).unwrap(),
            &data[..]
        );
        assert_eq!(
            file.record_count(u64::try_from(out.len()).unwrap()),
            u64::try_from(whole(n)).unwrap()
        );
    });
}

#[test]
fn a_comparison_is_equal_to_itself_and_symmetric() {
    law(59, [(-1.0e3, 1.0e3), (-1.0e-3, 1.0e-3)], |[x, dx]| {
        let a = format!("v {x:e} {}\n", x + dx);
        let b = format!("v {:e} {}\n", x + dx, x);
        let options = Options::default();
        assert!(compare_text(&a, &a, &options).equal);
        assert_eq!(
            compare_text(&a, &b, &options).equal,
            compare_text(&b, &a, &options).equal
        );
        let report = compare_arrays(&[x, dx], &[x, dx], &[2], &options).unwrap();
        assert_eq!(report.difference_count(), 0);
        let there = compare_arrays(&[x], &[x + dx], &[1], &options).unwrap();
        let back = compare_arrays(&[x + dx], &[x], &[1], &options).unwrap();
        assert_eq!(there.difference_count(), back.difference_count());
    });
}

#[test]
fn expanding_tabs_twice_is_the_same_as_once() {
    law(61, [(0.0, 20.0), (0.0, 5.0), (0.0, 20.0)], |[a, t, b]| {
        let line = format!(
            "{}{}{}",
            "x".repeat(whole(a)),
            "\t".repeat(whole(t)),
            "y".repeat(whole(b))
        );
        let once = expand_tabs(&line);
        assert_eq!(expand_tabs(&once), once);
        assert!(!once.contains('\t'));
    });
}
