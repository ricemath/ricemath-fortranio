//! NAMELIST read, write and check, compared with the output of tests/oracle/namelist.f90 and
//! tests/oracle/namelist_write.f90 (gfortran).
#![expect(
    clippy::pedantic,
    clippy::type_complexity,
    reason = "test and port code; pedantic style lints are not worth the noise here; test table type"
)]

use ricemath_fortranio::namelist::*;

const READ: &str = include_str!("data/namelist.out");
const WRITE: &str = include_str!("data/namelist_write.out");

fn hex8(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn entry(name: &str, ty: Type, shape: &[usize]) -> Entry {
    Entry {
        name: name.into(),
        ty,
        shape: shape.to_vec(),
        min: None,
        max: None,
        unit: String::new(),
    }
}

fn schema() -> Schema {
    Schema {
        entries: vec![
            entry("a", Type::Real, &[5]),
            entry("b", Type::Real, &[]),
            entry("i", Type::Int, &[]),
            entry("j", Type::Int, &[4]),
            entry("m", Type::Int, &[3, 2]),
            entry("l", Type::Logical, &[]),
            entry("c", Type::Text, &[]),
            entry("z", Type::Complex, &[]),
            entry("s%x", Type::Real, &[]),
            entry("s%y", Type::Real, &[]),
        ],
    }
}

fn field<'a>(fields: &'a str, name: &str) -> &'a str {
    let pat = format!("{name}=");
    let start = fields.split(';').find(|f| f.starts_with(&pat)).unwrap();
    &start[pat.len()..]
}

fn hexes(s: &str) -> Vec<f64> {
    s.split('#').map(hex8).collect()
}

#[test]
fn read_matches_gfortran() {
    let mut bad = Vec::new();
    let mut n = 0;
    for line in READ.lines() {
        let mut p = line.splitn(3, '|');
        let (input, ios, fields) = (p.next().unwrap(), p.next().unwrap(), p.next().unwrap());
        let text = input.replace('~', "\n");
        n += 1;
        let r = Namelist::parse(&text);
        let mut errs = r.is_err();
        let mut got = String::new();
        if let Ok(nl) = &r {
            errs |= !nl.check(&schema()).is_empty();
            let mut cmp = |what: &str, ok: Result<String, _>, want: String| match ok {
                Ok(g) if g == want => {}
                Ok(g) => got += &format!(" {what}: want {want} got {g};"),
                Err(_) => errs = true,
            };
            let hx = |v: Vec<f64>| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            let a: Result<Vec<f64>, _> = nl.get_array("a", &[5], hex8("C08F380000000000"));
            cmp(
                "a",
                a.map(|v| format!("{:?}", hx(v))),
                format!("{:?}", hx(hexes(field(fields, "a")))),
            );
            let b = nl.get_real("b", -999.0);
            cmp(
                "b",
                b.map(|v| format!("{}", v.to_bits())),
                format!("{}", hex8(field(fields, "b")).to_bits()),
            );
            let i = nl.get_int("i", -999);
            cmp(
                "i",
                i.map(|v| v.to_string()),
                field(fields, "i").to_string(),
            );
            let j: Result<Vec<i64>, _> = nl.get_array("j", &[4], -999);
            let wj: Vec<i64> = field(fields, "j")
                .split('#')
                .map(|x| x.parse().unwrap())
                .collect();
            cmp("j", j.map(|v| format!("{v:?}")), format!("{wj:?}"));
            let m: Result<Vec<i64>, _> = nl.get_array("m", &[3, 2], -999);
            let wm: Vec<i64> = field(fields, "m")
                .split('#')
                .map(|x| x.parse().unwrap())
                .collect();
            cmp("m", m.map(|v| format!("{v:?}")), format!("{wm:?}"));
            let l = nl.get_logical("l", false);
            cmp(
                "l",
                l.map(|v| v.to_string()),
                (field(fields, "l") == "T").to_string(),
            );
            let c = nl.get_text("c", "unset");
            cmp(
                "c",
                c.map(|v| v.trim_end().to_string()),
                field(fields, "c").trim_end().to_string(),
            );
            let z = nl.get_complex("z", (-999.0, -999.0));
            let wz = hexes(field(fields, "z"));
            cmp(
                "z",
                z.map(|v| format!("{:?}", (v.0.to_bits(), v.1.to_bits()))),
                format!("{:?}", (wz[0].to_bits(), wz[1].to_bits())),
            );
            for (g, w) in [("x", "sx"), ("y", "sy")] {
                let one = nl.get_real(&format!("s(2)%{g}"), -999.0);
                cmp(
                    w,
                    one.map(|v| v.to_bits().to_string()),
                    hex8(field(fields, w)).to_bits().to_string(),
                );
            }
        }
        if (ios == "ERR") != errs || !got.is_empty() {
            bad.push(format!("{input}: gfortran {ios}, ours errs={errs};{got}"));
        }
    }
    assert!(n >= 30);
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.join("\n"));
}

/// The values of a namelist as (group, name, values with repeat), without positions.
fn flat(n: &Namelist) -> Vec<(String, Vec<Part>, Vec<(usize, Raw)>)> {
    let mut v = Vec::new();
    for g in &n.groups {
        for a in &g.assignments {
            v.push((
                g.name.clone(),
                a.parts.clone(),
                a.values.iter().map(|x| (x.repeat, x.raw.clone())).collect(),
            ));
        }
    }
    v
}

fn texts() -> Vec<String> {
    let mut t: Vec<String> = READ
        .lines()
        .map(|l| l.split('|').next().unwrap().replace('~', "\n"))
        .collect();
    t.push(
        "&g a(2:4:2)=1,,3 s(2)%y=(1,2) c='it''s', \"q\" z=2*, 3*T /\n$old a=1 $end &x b=2 &end"
            .into(),
    );
    let mut cur = String::new();
    for l in WRITE.lines() {
        if l.starts_with('#') {
            continue;
        }
        cur += l;
        cur.push('\n');
        if l == " /" {
            t.push(core::mem::take(&mut cur));
        }
    }
    t
}

#[test]
fn plain_form_reads_back_the_same_values() {
    let mut parsed = 0;
    for text in texts() {
        let Ok(n) = Namelist::parse(&text) else {
            continue;
        };
        parsed += 1;
        let w = n.write(&WriteOptions::default());
        let again = Namelist::parse(&w).unwrap_or_else(|e| panic!("{e}: {w}"));
        assert_eq!(flat(&n), flat(&again), "{text}\n{w}");
    }
    assert!(parsed > 30);
}

#[test]
fn gfortran_form_matches_gfortran() {
    let mut cases = 0;
    let mut cur = String::new();
    let mut bad = Vec::new();
    for l in WRITE.lines() {
        if l.starts_with('#') {
            continue;
        }
        cur += l;
        cur.push('\n');
        if l == " /" {
            let n = Namelist::parse(&cur).unwrap();
            let w = n.write(&WriteOptions {
                form: Form::Gfortran,
                ..WriteOptions::default()
            });
            if w != cur {
                bad.push(format!("want:\n{cur}got:\n{w}"));
            }
            cases += 1;
            cur.clear();
        }
    }
    assert!(cases >= 6);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn check_reports_position_and_nearest_name() {
    let n = Namelist::parse("&g\n  a = 1\n    bb = 2, 3\n  i = 1.5\n  j = 1,2,3,4,5\n /").unwrap();
    let f = n.check(&schema());
    assert_eq!(
        (f[0].kind, f[0].line, f[0].column, f[0].nearest.as_deref()),
        (FindingKind::UnknownName, 3, 5, Some("b"))
    );
    assert_eq!(
        (f[1].kind, f[1].line, f[1].column),
        (FindingKind::WrongType, 4, 7)
    );
    assert_eq!(
        (f[2].kind, f[2].line, f[2].column),
        (FindingKind::TooManyValues, 5, 15)
    );
    assert_eq!(f.len(), 3);
    let mut s = schema();
    s.entries[0].max = Some(10.0);
    s.entries[0].unit = "m".into();
    let f = Namelist::parse("&g a = 1, 11 /").unwrap().check(&s);
    assert_eq!(
        (f[0].kind, f[0].line, f[0].column),
        (FindingKind::OutOfRange, 1, 11)
    );
}

#[test]
fn datcom_dialect() {
    let o = ParseOptions {
        dialect: Dialect::Datcom,
    };
    let t = "CASEID TEST\n $FLTCON NMACH=2.,MACH(1)=0.2,0.3,\n   ALT(1)=0.$ $WGPLNF CHRDR=5.,\n SSPN=7.$\nNEXT CASE\n $BODY X(1)=1.0$\n";
    let n = Namelist::parse_with(t, &o).unwrap_or_else(|e| panic!("{e}"));
    let names: Vec<&str> = n.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["fltcon", "wgplnf", "body"]);
    assert_eq!(n.get_array::<f64>("mach", &[2], 0.0).unwrap(), [0.2, 0.3]);
    assert_eq!(n.get_real("sspn", 0.0).unwrap(), 7.0);
    let w = n.write(&WriteOptions {
        dialect: Dialect::Datcom,
        ..WriteOptions::default()
    });
    assert_eq!(flat(&Namelist::parse_with(&w, &o).unwrap()), flat(&n));
}

#[test]
fn old_forms_and_order() {
    let n = Namelist::parse("$A x=1 $END\n&a x=2 &end\n&B x=3 /").unwrap();
    assert_eq!(n.groups.len(), 3);
    assert_eq!(n.get_int("x", 0).unwrap(), 3);
    assert_eq!(n.select("a").get_int("x", 0).unwrap(), 2);
    assert_eq!(
        n.get_array_from::<i64>("v", &[2, 2], &[0, 5], 7).unwrap(),
        [7, 7, 7, 7]
    );
    let n = Namelist::parse("&g v(1,6)=4 v(0,5)=1 /").unwrap();
    assert_eq!(
        n.get_array_from::<i64>("v", &[2, 2], &[0, 5], 7).unwrap(),
        [1, 7, 7, 4]
    );
}

#[test]
fn bad_input_gives_positions() {
    for t in [
        "&g a=1",
        "&g a /",
        "&g a(1 =1 /",
        "&g c='x /",
        "&g a=0*1 /",
        "&g a=(1 /",
        "&g a(99999999999999999999)=1 /",
    ] {
        let e = Namelist::parse(t).unwrap_err();
        assert!(e.position <= t.len(), "{t}: {e}");
    }
}

#[test]
fn random_bytes_never_panic() {
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let alphabet: &[u8] = b"&$/=,()%:*'\"! \n\tabgnsxzTF.019+-eEdD";
    let nl = |d| ParseOptions { dialect: d };
    for round in 0..3000 {
        let len = (next() % 80) as usize;
        let bytes: Vec<u8> = (0..len)
            .map(|_| {
                if round % 3 == 0 {
                    (next() & 0xff) as u8
                } else {
                    alphabet[(next() % alphabet.len() as u64) as usize]
                }
            })
            .collect();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let text = if round % 2 == 0 {
            format!("&g {text} /")
        } else {
            text
        };
        for d in [Dialect::Standard, Dialect::Datcom] {
            if let Ok(n) = Namelist::parse_with(&text, &nl(d)) {
                let _ = n.get_real("a", 0.0);
                let _ = n.get_int("a(2)", 0);
                let _ = n.get_logical("l", false);
                let _ = n.get_text("c", "");
                let _ = n.get_complex("z", (0.0, 0.0));
                let _ = n.get_array::<f64>("a", &[3, 2], 0.0);
                let _ = n.get_array_from::<i64>("a", &[4], &[-2], 0);
                let _ = n.check(&schema());
                for form in [Form::Gfortran, Form::Plain] {
                    let w = n.write(&WriteOptions { form, dialect: d });
                    if form == Form::Plain {
                        let _ = Namelist::parse_with(&w, &nl(d));
                    }
                }
            }
        }
    }
}
