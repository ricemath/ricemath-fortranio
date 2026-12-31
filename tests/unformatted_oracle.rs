//! Unformatted files, checked against the output of tests/oracle/unfmt.f90 and the reader
//! tests/oracle/rw/unfread.f90 (both gfortran).
#![cfg(feature = "std")]

use ricemath_fortranio::unformatted::*;
use ricemath_fortranio::value::Value;
use std::collections::HashMap;

const VARIANTS: [(&str, MarkerSize, Endian); 4] = [
    ("m4le", MarkerSize::Four, Endian::Little),
    ("m8le", MarkerSize::Eight, Endian::Little),
    ("m4be", MarkerSize::Four, Endian::Big),
    ("m8be", MarkerSize::Eight, Endian::Big),
];

fn load(v: &str) -> HashMap<String, Vec<u8>> {
    let text = std::fs::read_to_string(format!("tests/data/unfmt_{v}.out")).unwrap();
    let mut m: HashMap<String, Vec<u8>> = HashMap::new();
    for line in text.lines() {
        let mut p = line.split_whitespace();
        let key = format!("{} {}", p.next().unwrap(), p.next().unwrap());
        let e = m.entry(key).or_default();
        if let Some(hex) = p.next() {
            for i in (0..hex.len()).step_by(2) {
                e.push(u8::from_str_radix(&hex[i..i + 2], 16).unwrap());
            }
        }
    }
    m
}

#[test]
fn sequential_records_match_gfortran() {
    for (v, marker, endian) in VARIANTS {
        let d = load(v);
        let file = &d["FILE SEQ"];
        let layout = Layout::new(marker, endian);
        let recs: Vec<_> = Records::new(file, layout)
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(recs.len(), 6, "{v}");
        for (i, rec) in recs.iter().enumerate() {
            assert_eq!(
                &rec[..],
                &d[&format!("DATA S{}", i + 1)][..],
                "{v} record {}",
                i + 1
            );
        }
        // the 20-byte record is joined from two subrecords, the 4-byte record is borrowed
        assert!(matches!(recs[0], std::borrow::Cow::Owned(_)));
        assert!(matches!(recs[1], std::borrow::Cow::Borrowed(_)));
        // the writer gives the same file as gfortran
        let mut w = RecordWriter::new(layout).with_max_subrecord(16);
        for rec in &recs {
            w.write_record(rec);
        }
        assert_eq!(w.as_bytes(), &file[..], "{v} writer");
        // the file reader gives the same records
        let f = FileRecords::new(std::io::Cursor::new(file.clone()), layout).unwrap();
        let again: Vec<Vec<u8>> = f.collect::<Result<_, _>>().unwrap();
        assert_eq!(again.len(), 6);
        assert_eq!(again[0], recs[0].to_vec());
    }
}

#[test]
fn layout_is_detected() {
    for (v, marker, endian) in VARIANTS {
        let d = load(v);
        let file = &d["FILE SEQ"];
        let want = Layout::new(marker, endian);
        assert_eq!(
            detect_layout(file, file.len() as u64),
            Detection::One(want),
            "{v}"
        );
        // only the first bytes, with the length of the whole file
        assert_eq!(
            detect_layout(&file[..40], file.len() as u64),
            Detection::One(want),
            "{v} prefix"
        );
    }
    assert_eq!(detect_layout(&[], 0), Detection::NoMatch);
    // a file of empty records fits several layouts
    assert!(matches!(detect_layout(&[0; 16], 16), Detection::Several(_)));
}

#[test]
fn wrong_markers_give_record_and_position() {
    let (_, marker, endian) = VARIANTS[0];
    let layout = Layout::new(marker, endian);
    let d = load("m4le");
    let file = d["FILE SEQ"].clone();
    // record 1 is -16, 16 bytes, 16, 4, 4 bytes, -4: damage the last marker
    let rec2_start = 4 + 16 + 4;
    let mut bad = file.clone();
    let after = rec2_start + 4 + 4 + 4; // marker, subrecord of 4 bytes; the second marker follows
    bad[after - 4] ^= 1;
    let e = Records::new(&bad, layout).find_map(Result::err).unwrap();
    assert_eq!(e.kind, UnformattedErrorKind::MarkerMismatch);
    // record 1 has two subrecords (-16, 16 / 4, -4): the damaged marker is in record 1's second subrecord
    assert_eq!(e.record, 1);
    assert!(e.position > 0);
    // a marker larger than the file
    let mut big = file.clone();
    big[3] = 0x7F;
    let e = Records::new(&big, layout).find_map(Result::err).unwrap();
    assert_eq!(
        (e.kind, e.record, e.position),
        (UnformattedErrorKind::MarkerTooLarge, 1, 0)
    );
    // the file ends inside a record
    let cut = &file[..30];
    let e = Records::new(cut, layout).find_map(Result::err).unwrap();
    assert_eq!((e.kind, e.record), (UnformattedErrorKind::Truncated, 1));
    // a plain second record with a wrong second marker has its own number and position
    let mut w = RecordWriter::new(layout);
    w.write_record(&[1, 2, 3]);
    w.write_record(&[4, 5]);
    let mut b = w.into_bytes();
    let n = b.len();
    b[n - 1] = 9;
    let e = Records::new(&b, layout).find_map(Result::err).unwrap();
    assert_eq!(
        (e.kind, e.record, e.position),
        (UnformattedErrorKind::MarkerMismatch, 2, (n - 4) as u64)
    );
    // the file reader reports the same
    let e = FileRecords::new(std::io::Cursor::new(b), layout)
        .unwrap()
        .find_map(Result::err)
        .unwrap();
    assert_eq!(
        (e.kind, e.record, e.position),
        (UnformattedErrorKind::MarkerMismatch, 2, (n - 4) as u64)
    );
}

#[test]
fn empty_record_is_valid() {
    // gfortran writes `write(10)` as two markers of 0; this is read as a record of 0 bytes
    let layout = Layout::new(MarkerSize::Four, Endian::Little);
    let recs: Vec<_> = Records::new(&[0; 8], layout)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(recs.len(), 1);
    assert!(recs[0].is_empty());
    let mut r = RecordReader::new(&recs[0], Endian::Little).for_record(1);
    let e = r.get::<i32>().unwrap_err();
    assert_eq!(
        (e.kind, e.record, e.position),
        (UnformattedErrorKind::EndOfRecord, 1, 0)
    );
    r.finish().unwrap();
}

#[test]
fn direct_and_stream_match_gfortran() {
    for (v, _, endian) in VARIANTS {
        let d = load(v);
        let dir = &d["FILE DIR"];
        let df = DirectFile::new(16);
        for n in 1..=3u64 {
            assert_eq!(
                df.record(dir, n).unwrap(),
                &d[&format!("DATA D{n}")][..],
                "{v} D{n}"
            );
        }
        assert_eq!(df.record_count(dir.len() as u64), 3);
        assert_eq!(
            df.record(dir, 4).unwrap_err().kind,
            UnformattedErrorKind::Truncated
        );
        let mut out = Vec::new();
        for n in 1..=3u64 {
            df.write_record(&mut out, n, &d[&format!("DATA D{n}")])
                .unwrap();
        }
        assert_eq!(&out, dir);
        let mut c = std::io::Cursor::new(dir.clone());
        assert_eq!(df.read_from(&mut c, 2).unwrap(), d["DATA D2"]);
        // values of a direct record
        let mut r = RecordReader::new(df.record(dir, 1).unwrap(), endian);
        assert_eq!(r.get_array::<i64>(2).unwrap(), vec![1, 2]);
        r.finish().unwrap();

        // the stream file: decode with a layout, encode again, same bytes
        let s = &d["FILE STR"];
        let specs = parse_layout("i4, r8, a3").unwrap();
        let mut r = StreamCursor::new(s, endian);
        let vals = r.read_fields(&specs, 10).unwrap();
        r.finish().unwrap();
        assert_eq!(vals.len(), 3);
        let mut e = RecordEncoder::new(endian);
        match (&vals[0], &vals[1], &vals[2]) {
            (Value::Int(a), Value::Real8(b), Value::Text(t)) => {
                e.put(i32::try_from(*a).unwrap()).put(*b).put_text(t, 3);
            }
            _ => panic!("types"),
        }
        assert_eq!(e.as_bytes(), &s[..]);
        r.seek(4).unwrap();
        assert_eq!(
            r.get::<f64>().unwrap(),
            match vals[1] {
                Value::Real8(x) => x,
                _ => 0.0,
            }
        );
    }
}

#[test]
fn record_items_decode_and_encode() {
    for (v, _, endian) in VARIANTS {
        let d = load(v);
        let specs = parse_layout("l4, l4, c4, i2, i1, i8").unwrap();
        let rec = &d["DATA S6"];
        let mut r = RecordReader::new(rec, endian);
        let vals = r.read_fields(&specs, 10).unwrap();
        r.finish().unwrap();
        assert_eq!(vals[0], Value::Logical(true));
        assert_eq!(vals[1], Value::Logical(false));
        let mut e = RecordEncoder::new(endian);
        e.put_logical(4, true)
            .unwrap()
            .put_logical(4, false)
            .unwrap();
        if let Value::Complex4(a, b) = vals[2] {
            e.put_complex(a, b);
        }
        if let (Value::Int(a), Value::Int(b), Value::Int(c)) = (&vals[3], &vals[4], &vals[5]) {
            e.put(i16::try_from(*a).unwrap())
                .put(i8::try_from(*b).unwrap())
                .put(*c);
        }
        assert_eq!(e.as_bytes(), &rec[..], "{v}");
        // i4, 3*r8 (record 3), and an array of 8 integers (record 5)
        let mut r = RecordReader::new(&d["DATA S3"], endian);
        let vals = r
            .read_fields(&parse_layout("i4, 3*r8").unwrap(), 4)
            .unwrap();
        assert_eq!(vals.len(), 4);
        r.finish().unwrap();
        let mut r = RecordReader::new(&d["DATA S5"], endian);
        let a = r.get_array::<i32>(8).unwrap();
        let mut e = RecordEncoder::new(endian);
        e.put_slice(&a);
        assert_eq!(e.as_bytes(), &d["DATA S5"][..]);
        // bytes left
        let mut r = RecordReader::new(&d["DATA S5"], endian);
        r.get_array::<i32>(7).unwrap();
        assert_eq!(
            r.finish().unwrap_err().kind,
            UnformattedErrorKind::BytesLeft
        );
        // text
        assert_eq!(
            RecordReader::new(&d["DATA S1"], endian).text(20).unwrap(),
            "ABCDEFGHIJKLMNOPQRST"
        );
    }
}

#[test]
fn layout_text_errors() {
    assert!(parse_layout("i4, 3*r8, a10, c8, l1").is_ok());
    for bad in [
        "",
        "i3",
        "r",
        "0*i4",
        "x*i4",
        "a0",
        "i4,,r8",
        "q4",
        "1000001*i4",
    ] {
        assert!(parse_layout(bad).is_err(), "{bad:?}");
    }
    assert_eq!(parse_layout("i4, z9").unwrap_err().position, 4);
}

// ---- no input makes a function panic (fixed seed) ----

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
fn random_input_never_panics() {
    let mut rng = Rng(0x2026_1225_0000_0001);
    for round in 0..3000 {
        let n = (rng.next() % 80) as usize;
        let mut b: Vec<u8> = (0..n).map(|_| rng.next().to_le_bytes()[0]).collect();
        if round % 2 == 0 && n >= 8 {
            // small markers make more inputs go deeper into the readers
            for k in [0, 4] {
                b[k..k + 3].fill(0);
            }
        }
        for l in Layout::ALL {
            for r in Records::new(&b, l) {
                let _ = r;
            }
            let _ = FileRecords::new(std::io::Cursor::new(b.clone()), l)
                .unwrap()
                .count();
        }
        let _ = detect_layout(&b, b.len() as u64 + rng.next() % 3);
        let _ = detect_layout(&b, rng.next());
        for endian in [Endian::Little, Endian::Big] {
            let mut r = RecordReader::new(&b, endian);
            let _ = r.read_fields(
                &parse_layout("i4, 3*r8, c8, l2, a5, i1, i2, i8, r4, c4, l1, l4, l8").unwrap(),
                100,
            );
            let _ = r.get_array::<f64>(random_index(rng.next()));
            let _ = r.logical(rng.next().to_le_bytes()[0]);
            let _ = r.text(random_index(rng.next()) % 50);
            let _ = r.seek(random_index(rng.next()));
            let _ = r.finish();
            let _ = DirectFile {
                record_length: (rng.next() % 40) as usize,
                unit_bytes: (rng.next() % 5) as usize,
            }
            .record(&b, rng.next() % 6);
            let _ = DirectFile::new(random_index(rng.next())).offset(rng.next());
            let _ =
                DirectFile::new(8).read_from(&mut std::io::Cursor::new(b.clone()), rng.next() % 12);
        }
        let text: String = (0..(rng.next() % 20))
            .map(|_| char::from(b" ,*0123456789iracl-A"[(rng.next() % 20) as usize]))
            .collect();
        let _ = parse_layout(&text);
    }
}

fn random_index(value: u64) -> usize {
    let bytes = value.to_le_bytes();
    let mut native = [0; size_of::<usize>()];
    for (out, byte) in native.iter_mut().zip(bytes) {
        *out = byte;
    }
    usize::from_le_bytes(native)
}
