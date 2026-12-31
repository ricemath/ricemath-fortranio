//! Tests of src/capture.rs: the case files written by gfortran (tests/data/capture.out), the example in
//! examples/replay/, and reading of bad input.

#[path = "../examples/replay/port.rs"]
mod port;

use ricemath_fortranio::capture::*;
use ricemath_fortranio::compare::Tolerance;

const CASES: &[u8] = include_bytes!("../examples/replay/cases.rmcase");

/// The bytes of one file in tests/data/capture.out (hex lines after `FILE <label> <size>`).
fn oracle_file(label: &str) -> Vec<u8> {
    let text = include_str!("data/capture.out");
    let mut lines = text.lines();
    let size: usize = loop {
        let l = lines.next().expect("file section");
        let mut w = l.split_whitespace();
        if w.next() == Some("FILE") && w.next() == Some(label) {
            break w.next().unwrap().parse().unwrap();
        }
    };
    let mut out = Vec::new();
    while out.len() < size {
        let l = lines.next().unwrap().trim();
        out.extend(
            (0..l.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&l[i..i + 2], 16).unwrap()),
        );
    }
    out
}

fn tol() -> Tolerances {
    Tolerances {
        default: Tolerance {
            abs: None,
            rel: Some(1e-14),
        },
        args: vec![],
    }
}

fn run(wrong: bool) -> ReplayReport {
    let mut r = CaseReader::new(CASES).unwrap();
    let mut p = port::Port::new(wrong);
    replay(&mut r, &tol(), |c| p.call(c)).unwrap()
}

#[test]
fn gfortran_file_reads_all_kinds() {
    let file = oracle_file("A");
    let mut r = CaseReader::new(&file[..]).unwrap();
    let c = r.next_call().unwrap().unwrap();
    assert_eq!(
        (c.name.as_str(), c.number, c.args.len()),
        ("ALLKINDS", 1, 11)
    );
    let by = |n: &str| c.args.iter().find(|a| a.name == n).unwrap();
    assert_eq!((by("I4").kind, by("I4").dir), (Kind::I4, Dir::In));
    assert_eq!(by("I4").before_data().unwrap(), Data::Int(vec![7]));
    assert_eq!(
        (by("I8").lower.clone(), by("I8").shape.clone()),
        (vec![0], vec![2])
    );
    assert_eq!(by("I8").before_data().unwrap(), Data::Int(vec![10, -20]));
    assert_eq!(by("R4").before_data().unwrap(), Data::Real(vec![1.5]));
    assert_eq!(by("R3").lower, vec![-1, 0, 1]);
    assert_eq!(by("R3").shape, vec![2, 2, 2]);
    assert_eq!(by("L4").before_data().unwrap(), Data::Logical(vec![true]));
    assert_eq!(
        by("T").before_data().unwrap(),
        Data::Text(vec![b"AB   ".to_vec()])
    );
    assert_eq!(
        by("C8").after_data().unwrap(),
        Data::Complex(vec![1.0, -2.0])
    );
    assert_eq!(by("C16").kind, Kind::C16);
    assert_eq!(
        by("C16").after_data().unwrap(),
        Data::Complex(vec![3.0, 4.0, 5.0, 6.0])
    );
    assert_eq!(
        by("TA").after_data().unwrap(),
        Data::Text(vec![b"xy   ".to_vec(), b"zzzzz".to_vec()])
    );
    assert_eq!(
        (
            by("/BLK/N").dir,
            by("/BLK/N").before_data().unwrap(),
            by("/BLK/N").after_data().unwrap()
        ),
        (Dir::InOut, Data::Int(vec![3]), Data::Int(vec![4]))
    );
    let c2 = r.next_call().unwrap().unwrap();
    assert_eq!((c2.name.as_str(), c2.number), ("SECOND", 2));
    assert!(r.next_call().unwrap().is_none());
}

#[test]
fn gfortran_limit_every_second_at_most_two() {
    let file = oracle_file("B");
    let mut r = CaseReader::new(&file[..]).unwrap();
    let mut numbers = vec![];
    while let Some(c) = r.next_call().unwrap() {
        numbers.push(c.number);
    }
    assert_eq!(numbers, vec![1, 3]);
}

#[test]
fn rust_writer_matches_gfortran_bytes() {
    let file = oracle_file("A");
    let mut r = CaseReader::new(&file[..]).unwrap();
    let mut out = encode_header();
    while let Some(c) = r.next_call().unwrap() {
        out.extend(encode_call(&c));
    }
    let body = |f: &[u8]| f[f.windows(5).position(|w| w == b"data\n").unwrap() + 5..].to_vec();
    assert_eq!(body(&out), body(&file));
}

#[test]
fn example_replays_equal_within_tolerance() {
    let rep = run(false);
    assert!(rep.equal());
    assert_eq!(rep.calls, 5);
    assert!(rep.args.iter().all(|a| a.equal_bits));
    assert_eq!(rep.to_text(), include_str!("../examples/replay/report.txt"));
}

#[test]
fn wrong_branch_names_argument_call_and_subscript() {
    let rep = run(true);
    assert!(!rep.equal());
    let y = rep.args.iter().find(|a| a.name == "Y").unwrap();
    assert!(y.outside > 0 && !y.equal_bits);
    assert!(y.max_abs_call >= 1 && y.max_abs_call <= 5);
    assert_eq!(y.max_abs_subscript.len(), 1);
    assert!((0..8).contains(&y.max_abs_subscript[0]));
    assert_eq!(
        y.first_bad_call,
        Some(y.max_abs_call.min(y.first_bad_call.unwrap()))
    );
    // the other arguments still agree
    assert!(
        rep.args
            .iter()
            .filter(|a| a.name != "Y")
            .all(ArgReport::equal)
    );
    assert!(rep.to_text().contains("argument Y:"));
}

#[test]
fn reduce_keeps_largest_and_ranges_and_extract_copies() {
    let rep = run(true);
    let keep = reduce(&rep, 1);
    assert!(keep.len() >= 2 && keep.len() <= 5);
    let worst = rep
        .summaries
        .iter()
        .max_by(|a, b| a.max_abs.partial_cmp(&b.max_abs).unwrap())
        .unwrap();
    assert!(keep.contains(&worst.number));
    let mut r = CaseReader::new(CASES).unwrap();
    let small = extract(&mut r, &keep).unwrap();
    let mut r2 = CaseReader::new(&small[..]).unwrap();
    let mut n = 0;
    while r2.next_call().unwrap().is_some() {
        n += 1;
    }
    assert_eq!(n, keep.len());
}

#[test]
fn bad_header_and_data_give_positions() {
    assert_eq!(
        CaseReader::new(&b"rmcase 2\n"[..]).err().unwrap().position,
        0
    );
    assert!(CaseReader::new(&b"rmcase 1\nbyte-order big\ndata\n"[..]).is_err());
    assert!(CaseReader::new(&b"rmcase 1\n"[..]).is_err());
    let mut f = encode_header();
    let n = f.len() as u64;
    f.extend_from_slice(b"CALX");
    let e = CaseReader::new(&f[..]).unwrap().next_call().err().unwrap();
    assert_eq!(e.position, n);
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
}

fn drain(bytes: &[u8]) {
    if let Ok(mut r) = CaseReader::new(bytes) {
        while let Ok(Some(c)) = r.next_call() {
            for a in &c.args {
                let _ = a.before_data();
                let _ = a.after_data();
            }
        }
    }
}

#[test]
fn fuzz_random_and_mutated_bytes_never_panic() {
    let mut g = Lcg(12345);
    let head = encode_header();
    for _ in 0..2000 {
        let len = usize::try_from(g.next() % 200).unwrap();
        let mut v: Vec<u8> = (0..len).map(|_| g.next().to_le_bytes()[0]).collect();
        drain(&v);
        let mut w = head.clone();
        w.append(&mut v);
        drain(&w);
    }
    for _ in 0..2000 {
        let mut m = CASES.to_vec();
        for _ in 0..4 {
            let i = (random_index(g.next())) % m.len();
            m[i] = g.next().to_le_bytes()[0];
        }
        let cut = (random_index(g.next())) % (m.len() + 1);
        m.truncate(cut);
        drain(&m);
    }
    // huge counts must not allocate
    let mut f = head.clone();
    f.extend_from_slice(b"CALL\x01\0\0\0F\x01\0\0\0\xff\xff\xff\xff");
    drain(&f);
}

fn random_index(value: u64) -> usize {
    let bytes = value.to_le_bytes();
    let mut native = [0; core::mem::size_of::<usize>()];
    for (out, byte) in native.iter_mut().zip(bytes) {
        *out = byte;
    }
    usize::from_le_bytes(native)
}

#[test]
fn gfortran_real_array_bits() {
    let file = oracle_file("A");
    let mut r = CaseReader::new(&file[..]).unwrap();
    let c = r.next_call().unwrap().unwrap();
    let by = |n: &str| c.args.iter().find(|a| a.name == n).unwrap();
    let r8 = by("R8");
    assert_eq!((r8.dir, r8.shape.clone()), (Dir::InOut, vec![2, 3]));
    let (Data::Real(b), Data::Real(a)) = (r8.before_data().unwrap(), r8.after_data().unwrap())
    else {
        panic!()
    };
    assert!(
        b.iter()
            .enumerate()
            .all(|(i, v)| v.to_bits() == (1.5 * f64::from(u32::try_from(i + 1).unwrap())).to_bits())
    );
    assert!(
        a.iter()
            .zip(&b)
            .all(|(x, y)| x.to_bits() == (2.0 * *y).to_bits())
    );
}
