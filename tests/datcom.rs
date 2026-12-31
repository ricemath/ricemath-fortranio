//! DATCOM input and output: the 11 samples of the report AFFDL-TR-79-3032 (docs/sources/datcom/).
#![cfg(all(feature = "datcom", feature = "std"))]

use ricemath_fortranio::datcom::{Cell, DatcomDeck, DatcomOutput, Page, Table};

fn read(name: &str) -> String {
    std::fs::read_to_string(format!("docs/sources/datcom/{name}")).expect("sample file")
}

fn page<'a>(o: &'a DatcomOutput, title: &str, mach: f64) -> &'a Page {
    o.pages
        .iter()
        .find(|p| {
            p.title.contains(title)
                && p.condition
                    .as_ref()
                    .is_some_and(|c| c.cells[0] == Cell::Num(mach))
                && !p.tables.is_empty()
        })
        .expect("page")
}

fn col(t: &Table, name: &str) -> usize {
    t.names.iter().position(|n| n == name).expect("column")
}

fn num(t: &Table, row: usize, name: &str) -> f64 {
    match t.rows[row][col(t, name)] {
        Cell::Num(v) => v,
        ref other => panic!("{name} row {row} is {other:?}"),
    }
}

// (cases, conditions, tables, rows) of each sample, counted from the text with grep and by eye.
const COUNTS: [(usize, usize, usize, usize); 11] = [
    (4, 7, 6, 66),
    (3, 14, 12, 132),
    (5, 47, 52, 436),
    (2, 2, 2, 10),
    (2, 6, 4, 33),
    (2, 4, 4, 28),
    (2, 3, 4, 31),
    (2, 2, 4, 36),
    (1, 1, 1, 6),
    (1, 0, 0, 0),
    (1, 3, 6, 30),
];

#[test]
fn counts_of_all_samples() {
    for (i, want) in COUNTS.iter().enumerate() {
        let text = read(&format!("ex{}.out", i + 1));
        let o = DatcomOutput::parse(&text).unwrap();
        let conds = o.pages.iter().filter(|p| p.condition.is_some()).count();
        let tables: usize = o.pages.iter().map(|p| p.tables.len()).sum();
        let rows: usize = o
            .pages
            .iter()
            .flat_map(|p| &p.tables)
            .map(|t| t.rows.len())
            .sum();
        assert_eq!(
            (o.case_titles().len(), conds, tables, rows),
            *want,
            "ex{}",
            i + 1
        );
        // the conditions in the text: heading lines of the two forms
        let heads =
            text.matches("FLIGHT CONDITIONS").count() + text.matches("MACH NUMBER=").count();
        assert_eq!(heads, conds, "ex{} condition lines", i + 1);
    }
}

#[test]
fn no_cell_is_lost() {
    for i in 1..=11 {
        let text = read(&format!("ex{i}.out"));
        let lines: Vec<&str> = text.lines().collect();
        let o = DatcomOutput::parse(&text).unwrap();
        for t in o
            .pages
            .iter()
            .flat_map(|p| &p.tables)
            .filter(|t| t.caption.is_empty())
        {
            let words: usize = lines[t.last_line - t.rows.len()..t.last_line]
                .iter()
                .map(|l| l.split_whitespace().count())
                .sum();
            let cells: usize = t
                .rows
                .iter()
                .flatten()
                .filter(|c| !matches!(c, Cell::Blank | Cell::Same))
                .count();
            assert_eq!(words, cells, "ex{i} table at line {}", t.line);
            assert!(t.rows.iter().all(|r| r.len() == t.names.len()));
        }
    }
}

#[test]
fn static_tables_have_mach_and_the_angles_of_the_deck() {
    for i in 1..=11 {
        let o = DatcomOutput::parse(&read(&format!("ex{i}.out"))).unwrap();
        let deck = DatcomDeck::parse(&read(&format!("ex{i}.inp"))).unwrap();
        let mut lists: Vec<Vec<f64>> = Vec::new();
        for c in 0..deck.cases.len() {
            for g in deck.resolved(c) {
                for v in g.vars.iter().filter(|v| v.name == "ALSCHD") {
                    let a: Vec<f64> = v
                        .values
                        .iter()
                        .map(|x| match &x.1 {
                            ricemath_fortranio::datcom::Value::Word(w) => w.parse().unwrap(),
                            _ => panic!(),
                        })
                        .collect();
                    lists.push(a);
                }
            }
        }
        for p in &o.pages {
            for t in p
                .tables
                .iter()
                .filter(|t| t.names.len() >= 4 && t.names[..4] == ["ALPHA", "CD", "CL", "CM"])
            {
                assert!(
                    matches!(p.condition.as_ref().unwrap().cells[0], Cell::Num(_)),
                    "ex{i} mach"
                );
                let alphas: Vec<f64> = t
                    .rows
                    .iter()
                    .filter_map(|r| {
                        if let Cell::Num(v) = r[0] {
                            Some(v)
                        } else {
                            None
                        }
                    })
                    .collect();
                // the program can stop at the angle where the method ends: the angles are the start of the list
                assert!(
                    lists.iter().any(|l| l.starts_with(&alphas)),
                    "ex{i} line {}: {alphas:?}",
                    t.line
                );
                let ndm_rows = t.rows.len() - alphas.len();
                assert!(ndm_rows <= 1);
            }
        }
    }
}

#[test]
fn thirty_values_read_by_eye() {
    let o = DatcomOutput::parse(&read("ex1.out")).unwrap();
    // ex1.out, "CASE 2", Mach 0.600 (page at line 461)
    let p = page(&o, "CASE 2", 0.6);
    check_case2_page(p);
    let t = &p.tables[0];
    assert_eq!(
        t.names,
        [
            "ALPHA", "CD", "CL", "CM", "CN", "CA", "XCP", "CLA", "CMA", "CYB", "CNB", "CLB"
        ]
    );
    assert_eq!(t.rows.len(), 11);
    let first = [
        -6.0, 0.022, -0.012, -0.0237, -0.014, 0.021, 1.638, 3.227e-3, 4.077e-3, -3.227e-3,
        -2.363e-3, 0.0,
    ];
    for (k, v) in first.iter().enumerate() {
        assert_eq!(t.rows[0][k], Cell::Num(*v), "row 0 column {k}");
    }
    assert_eq!(num(t, 9, "ALPHA"), 20.0);
    assert_eq!(num(t, 9, "CD"), 0.048);
    assert_eq!(num(t, 9, "CL"), 0.061);
    assert_eq!(num(t, 9, "CM"), 0.0772);
    assert_eq!(num(t, 9, "XCP"), 1.045);
    assert_eq!(num(t, 9, "CLA"), 4.473e-3);
    // the last row is the NDM row
    assert_eq!(t.rows[10][0], Cell::Ndm);
    assert_eq!(num(t, 10, "CD"), 0.021);
    assert_eq!(num(t, 10, "XCP"), 0.145);
    assert_eq!(num(t, 10, "CMA"), 3.723e-3);
}

#[test]
fn hypersonic_values_read_by_eye() {
    // ex11.out: the hypersonic table has the value 3.40E+38 and glued fields
    let o = DatcomOutput::parse(&read("ex11.out")).unwrap();
    let t = o.pages[1]
        .tables
        .iter()
        .find(|t| t.caption.contains("PITCHING MOMENT DUE TO NORMAL"))
        .unwrap();
    assert_eq!(t.names[1], "DELTA=0.0");
    assert_eq!(t.rows[0][2], Cell::Num(-2.40e-2));
    assert_eq!(t.rows[2][2], Cell::Num(-7.57e-2));
    let t = &o.pages[2].tables[0];
    assert_eq!(t.rows[0][1], Cell::Num(3.40e38));
    assert_eq!(t.rows[0][2], Cell::Num(-9.99e-1));
    assert_eq!(
        o.pages[0].condition.as_ref().unwrap().cells[0],
        Cell::Num(10.0)
    );
}

#[test]
fn cells_that_are_not_numbers_have_their_own_kind() {
    // ex1.out, "CASE 3", Mach 0.900: NDM, blank cells, and blank derivatives
    let o = DatcomOutput::parse(&read("ex1.out")).unwrap();
    let t = &page(&o, "CASE 3", 0.9).tables[0];
    assert_eq!(t.rows[0][col(t, "CD")], Cell::Ndm);
    assert_eq!(t.rows[0][col(t, "CN")], Cell::Ndm);
    assert_eq!(t.rows[0][col(t, "XCP")], Cell::Num(0.995));
    assert_eq!(t.rows[1][col(t, "CL")], Cell::Blank);
    assert_eq!(t.rows[1][col(t, "XCP")], Cell::Blank);
    assert_eq!(t.rows[1][col(t, "CLA")], Cell::Same);
    assert_eq!(t.rows[1][col(t, "CLB")], Cell::Num(0.0));
    assert_ne!(t.rows[1][col(t, "CL")], Cell::Num(0.0));
    // ex4.out: asterisks, and a derivative that does not change
    let o = DatcomOutput::parse(&read("ex4.out")).unwrap();
    let t = &page(&o, "CASE 1", 0.6).tables[0];
    assert_eq!(t.rows[0][col(t, "XCP")], Cell::Stars);
    assert_eq!(t.rows[1][col(t, "CYB")], Cell::Same);
    assert_eq!(t.rows[1][col(t, "CLB")], Cell::Num(-7.737e-4));
    // NA in a table
    let text = "1   AUTOMATED STABILITY AND CONTROL METHODS\n  A\n  B\n  C\n0 ALPHA     CD       CL\n0\n    1.0    NA     0.500\n    2.0   *****     NDM\n";
    let o = DatcomOutput::parse(text).unwrap();
    let r = &o.pages[0].tables[0].rows;
    assert_eq!(
        (&r[0][1], &r[1][1], &r[1][2]),
        (&Cell::Na, &Cell::Stars, &Cell::Ndm)
    );
}

#[test]
fn unknown_pages_have_line_numbers() {
    let text = read("ex2.out");
    let o = DatcomOutput::parse(&text).unwrap();
    assert!(
        o.unknown
            .iter()
            .any(|u| u.first_line == 1 && u.head.starts_with("THIS SOFTWARE"))
    );
    let dump = o
        .unknown
        .iter()
        .find(|u| u.head.starts_with("A("))
        .expect("dump page");
    assert!(dump.first_line < dump.last_line && dump.last_line <= text.lines().count());
    assert!(
        text.lines()
            .nth(dump.first_line - 1)
            .unwrap()
            .starts_with('1')
    );
}

#[test]
fn csv_and_json() {
    let o = DatcomOutput::parse(&read("ex1.out")).unwrap();
    let csv = o.to_csv();
    let lines: Vec<&str> = csv.lines().collect();
    assert!(lines[0].ends_with("mach,ALPHA,CD,CL,CM,CN,CA,XCP,CLA,CMA,CYB,CNB,CLB"));
    assert!(
        lines
            .iter()
            .any(|l| l.contains(",0.6,-6,0.022,-0.012,-0.0237,"))
    );
    assert!(lines.iter().any(|l| l.contains(",NDM,0.021,0.005,")));
    let json = o.to_json();
    assert!(json.starts_with("{\"pages\":[{\"line\":"));
    assert!(json.contains("\"NDM\"") && json.contains("\"BLANK\"") && json.contains("\"SAME\""));
    assert_eq!(json.matches('{').count(), json.matches('}').count());
    assert_eq!(json.matches('[').count(), json.matches(']').count());
}

#[test]
fn deck_round_trip_of_all_samples() {
    for i in 1..=11 {
        let text = read(&format!("ex{i}.inp"));
        let deck = DatcomDeck::parse(&text).unwrap();
        let written = deck.write();
        assert_eq!(DatcomDeck::parse(&written).unwrap(), deck, "ex{i}");
        assert_eq!(
            DatcomDeck::parse(&written).unwrap().write(),
            written,
            "ex{i} stable"
        );
        for l in written.lines() {
            assert!(l.len() <= 80, "ex{i}: {l}");
            if l.contains('$') && l.trim_start().starts_with('$') {
                assert!(l.starts_with(" $"), "group starts in column 2: {l}");
            }
        }
    }
}

#[test]
fn deck_structure_and_save() {
    let deck = DatcomDeck::parse(&read("ex1.inp")).unwrap();
    assert_eq!(deck.cases.len(), 4);
    // case 2 has SAVE of case 1: FLTCON and OPTINS are still there
    let g = deck.resolved(1);
    assert!(g.iter().any(|g| g.name == "FLTCON") && g.iter().any(|g| g.name == "SYNTHS"));
    // case 3 has a new FLTCON that replaces MACH and NMACH
    let g = deck.resolved(2);
    let f = g.iter().find(|g| g.name == "FLTCON").unwrap();
    assert!(f.vars.iter().any(|v| v.name == "NMACH"
        && v.values[0].1 == ricemath_fortranio::datcom::Value::Word("3.0".into())));
    // case 3 has SAVE too: case 4 keeps SYNTHS and replaces RNNUB of FLTCON
    let g = deck.resolved(3);
    assert!(g.iter().any(|g| g.name == "SYNTHS"));
    let f = g.iter().find(|g| g.name == "FLTCON").unwrap();
    assert!(f.vars.iter().any(|v| v.name == "HYPERS"));
    // a case without SAVE gives nothing to the next one
    let d = DatcomDeck::parse("$FLTCON NMACH=1.0$\nNEXT CASE\n$OPTINS SREF=1.0$\n").unwrap();
    assert_eq!(d.resolved(1).len(), 1);
    let d = DatcomDeck::parse("NACA-W-4-2412\nDIM M\nDERIV RAD\nBUILD\nPLOT\n").unwrap();
    assert_eq!(d.write(), "NACA-W-4-2412\nDIM M\nDERIV RAD\nBUILD\nPLOT\n");
}

#[test]
fn check_of_the_samples_and_of_bad_decks() {
    for i in 1..=11 {
        let d = DatcomDeck::parse(&read(&format!("ex{i}.inp"))).unwrap();
        for f in d.check() {
            assert!(
                f.message.starts_with(&format!("card {}:", f.card)),
                "{}",
                f.message
            );
        }
    }
    assert_eq!(DatcomDeck::parse(&read("ex2.inp")).unwrap().check(), vec![]);
    let text = " $FLTCON NMACH=2.0, MACH(1)=0.6, NALPHA=3, ALSCHD(1)=1.,2.,3.,\n   FOO=1.0$\n $OPTINS SREF=1., SREF2=2.$\n $BODY NX=2.0, X(1)=1.,2.,3.$\n $XYZ A=1.$\n";
    let f = DatcomDeck::parse(text).unwrap().check();
    let m: Vec<&str> = f.iter().map(|f| f.message.as_str()).collect();
    assert!(
        m.contains(&"card 1: NMACH is 2 but MACH has 1 values"),
        "{m:?}"
    );
    assert!(
        m.contains(&"card 1: NALPHA = 3 needs a decimal point"),
        "{m:?}"
    );
    assert!(m.contains(&"card 2: unknown name FOO in $FLTCON"), "{m:?}");
    assert!(
        m.contains(&"card 3: unknown name SREF2 in $OPTINS"),
        "{m:?}"
    );
    assert!(
        m.iter()
            .any(|s| s.starts_with("card 4: NX is 2 but X has 3 values")),
        "{m:?}"
    );
    assert!(
        m.iter()
            .any(|s| s.starts_with("card 4: X holds 20 values") || s.starts_with("card 4: NX")),
        "{m:?}"
    );
    assert!(m.contains(&"card 5: unknown group $XYZ"), "{m:?}");
    assert!(m.iter().any(|s| s.contains("has no $SYNTHS")));
    let f = DatcomDeck::parse(" $SYNTHS XCG=1.0$\n").unwrap().check();
    assert_eq!(f.len(), 1);
    assert!(f[0].message.contains("has no $FLTCON"));
    let many = format!(
        " $FLTCON MACH(1)={}$\n $SYNTHS XCG=1.$\n",
        vec!["0.5"; 21].join(",")
    );
    let f = DatcomDeck::parse(&many).unwrap().check();
    assert!(
        f[0].message
            .starts_with("card 1: MACH holds 20 values: 21 given"),
        "{}",
        f[0].message
    );
    let f = DatcomDeck::parse(" $FLTCON NMACH=1.0, MACH(1)=0.6$ $SYNTHS XCG=1.0, ZCG=1.,2.$\n")
        .unwrap()
        .check();
    assert!(f[0].message.contains("ZCG is not an array"));
}

#[test]
fn parse_errors_have_a_position() {
    let e = DatcomDeck::parse("SAVE\nFROB 1\n").unwrap_err();
    assert_eq!(e.position, 2);
    let e = DatcomDeck::parse("\n\n $BODY X(1)=1.\n").unwrap_err();
    assert_eq!(e.position, 3);
}

#[test]
fn small_random_test_with_a_fixed_seed() {
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let alphabet = b" \n\t$=,.()*0123456789EeDd+-'\"!&/ABCNMXYZ_NDMNA1";
    let samples = [
        read("ex9.out"),
        read("ex11.out"),
        read("ex9.inp"),
        read("ex10.inp"),
        read("ex4.inp"),
    ];
    for round in 0..600 {
        let len = usize::try_from(next() % 300).unwrap();
        let bytes: Vec<u8> = (0..len)
            .map(|_| {
                if next() % 4 == 0 {
                    next().to_le_bytes()[0]
                } else {
                    alphabet[usize::try_from(next() % alphabet.len() as u64).unwrap()]
                }
            })
            .collect();
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        if round % 2 == 1 {
            let s = &samples[round % samples.len()];
            let mut b = s.as_bytes().to_vec();
            for _ in 0..(next() % 20) {
                let at = (random_index(next())) % b.len();
                b[at] = alphabet[usize::try_from(next() % alphabet.len() as u64).unwrap()];
            }
            b.truncate((random_index(next())) % (b.len() + 1));
            text = String::from_utf8_lossy(&b).into_owned();
        }
        if let Ok(d) = DatcomDeck::parse(&text) {
            let _ = d.check();
            let _ = d.resolved(0);
            let _ = DatcomDeck::parse(&d.write());
        } else if let Err(e) = DatcomDeck::parse(&text) {
            assert!(e.position <= text.lines().count().max(1) + text.len());
        }
        if let Ok(o) = DatcomOutput::parse(&text) {
            let _ = o.to_csv();
            let _ = o.to_json();
        }
    }
}

/// The register keeps the SHA-256 of namelist.pdf; the PDF itself is not in git.
#[test]
fn namelist_pdf_hash_is_registered() {
    const SHA: &str = "66a8c356eabe238d3ec8a626044df3072302b0facc037804178eb549622a9ad6";
    let register = std::fs::read_to_string("PROVENANCE.d/last-points.md").expect("register part");
    assert!(register.contains(SHA));
    assert!(register.contains("https://www.pdas.com/packages/datcom.zip"));
}

fn random_index(value: u64) -> usize {
    let bytes = value.to_le_bytes();
    let mut native = [0; size_of::<usize>()];
    for (out, byte) in native.iter_mut().zip(bytes) {
        *out = byte;
    }
    usize::from_le_bytes(native)
}

fn check_case2_page(p: &Page) {
    let c = p.condition.as_ref().unwrap();
    assert_eq!(c.cells[5], Cell::Num(4.28e6));
    assert_eq!(c.cells[6], Cell::Num(8.85));
    assert_eq!(c.cells[7], Cell::Num(2.48));
    assert_eq!(c.cells[8], Cell::Num(4.28));
    assert_eq!(c.cells[9], Cell::Num(4.14));
    assert_eq!(c.cells[10], Cell::Num(-0.2));
    assert_eq!(c.cells[1], Cell::Blank);
    assert_eq!(c.units[0], "FT");
    assert_eq!(c.units[3], "DEG R");
    assert_eq!(p.config, "DATCOM BODY ALONE CONFIGURATION");
    assert_eq!(p.kind, "CHARACTERISTICS AT ANGLE OF ATTACK AND IN SIDESLIP");
}
