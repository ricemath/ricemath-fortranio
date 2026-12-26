//! Tests for Format::parse: parts of each edit descriptor, the normal form, errors and limits.
#![expect(
    clippy::pedantic,
    reason = "test and port code; pedantic style lints are not worth the noise here"
)]

use ricemath_fortranio::format::{Format, Item, Node};
use ricemath_fortranio::value::ErrorKind;

fn one(text: &str) -> Node {
    let f = Format::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert_eq!(f.items.len(), 1, "{text}");
    f.items[0].clone()
}

fn real(letter: char, mode: Option<char>, w: u32, d: u32, e: Option<u32>) -> Item {
    Item::Real {
        letter,
        mode,
        w,
        d,
        e,
    }
}

fn int(letter: char, w: u32, m: Option<u32>) -> Item {
    Item::Int { letter, w, m }
}

#[test]
fn each_descriptor_has_the_right_parts() {
    let cases: Vec<(&str, u32, Item)> = vec![
        ("I5", 1, int('I', 5, None)),
        ("3i5.2", 3, int('I', 5, Some(2))),
        ("B8", 1, int('B', 8, None)),
        ("O8.3", 1, int('O', 8, Some(3))),
        ("Z4.4", 1, int('Z', 4, Some(4))),
        ("F8.3", 1, real('F', None, 8, 3, None)),
        ("F0.3", 1, real('F', None, 0, 3, None)),
        ("2E12.4", 2, real('E', None, 12, 4, None)),
        ("E12.4E3", 1, real('E', None, 12, 4, Some(3))),
        ("D12.4", 1, real('D', None, 12, 4, None)),
        ("EN12.3", 1, real('E', Some('N'), 12, 3, None)),
        ("ES12.3", 1, real('E', Some('S'), 12, 3, None)),
        ("EX12.3", 1, real('E', Some('X'), 12, 3, None)),
        ("ES12.3E2", 1, real('E', Some('S'), 12, 3, Some(2))),
        ("G12.4", 1, real('G', None, 12, 4, None)),
        ("G12.4E2", 1, real('G', None, 12, 4, Some(2))),
        ("G0", 1, Item::G0 { d: None }),
        ("G0.5", 1, Item::G0 { d: Some(5) }),
        ("L2", 1, Item::Logical { w: 2 }),
        ("A", 1, Item::Char { w: None }),
        ("A10", 1, Item::Char { w: Some(10) }),
        ("4X", 1, Item::X(4)),
        ("X", 1, Item::X(1)),
        ("T10", 1, Item::T(10)),
        ("TL3", 1, Item::TL(3)),
        ("TR 3", 1, Item::TR(3)),
        ("/", 1, Item::Slash),
        ("2/", 2, Item::Slash),
        (":", 1, Item::Colon),
        ("S", 1, Item::Sign("S")),
        ("SP", 1, Item::Sign("SP")),
        ("SS", 1, Item::Sign("SS")),
        ("2P", 1, Item::Scale(2)),
        ("-1P", 1, Item::Scale(-1)),
        ("0P", 1, Item::Scale(0)),
        ("BN", 1, Item::Blank("BN")),
        ("bz", 1, Item::Blank("BZ")),
        ("DC", 1, Item::Decimal("DC")),
        ("DP", 1, Item::Decimal("DP")),
        ("RU", 1, Item::Round("RU")),
        ("RD", 1, Item::Round("RD")),
        ("RZ", 1, Item::Round("RZ")),
        ("RN", 1, Item::Round("RN")),
        ("RC", 1, Item::Round("RC")),
        ("RP", 1, Item::Round("RP")),
        ("'it''s'", 1, Item::Text("it's".into())),
        ("\"say \"\"x\"\"\"", 1, Item::Text("say \"x\"".into())),
        ("5HAB CD", 1, Item::Text("AB CD".into())),
    ];
    for (text, repeat, item) in cases {
        for variant in [text.to_string(), format!("({text})")] {
            let n = one(&variant);
            assert_eq!(
                n,
                Node {
                    repeat,
                    item: item.clone()
                },
                "{variant}"
            );
            let again = Format::parse(&Format::parse(&variant).unwrap().to_string()).unwrap();
            assert_eq!(
                again,
                Format::parse(&variant).unwrap(),
                "normal form of {variant}"
            );
        }
    }
}

#[test]
fn groups_unlimited_and_normal_form() {
    let f = Format::parse(" ( i 5 , 2 ( f8.3 , 1x ) , ( a ) , * ( i2 ) ) ").unwrap();
    assert_eq!(f.to_string(), "(I5,2(F8.3,1X),(A),*(I2))");
    let f = Format::parse(" ( i 5 , 2 ( f8.3 , 1x ) , ( a ) ) ").unwrap();
    assert_eq!(f.to_string(), "(I5,2(F8.3,1X),(A))");
    let f = Format::parse("I3,*(F8.2,/)").unwrap();
    assert_eq!(f.to_string(), "(I3,*(F8.2,/))");
    assert!(matches!(f.items[1].item, Item::Unlimited(_)));
    assert_eq!(Format::parse("()").unwrap().items.len(), 0);
}

#[test]
fn comma_is_optional_only_where_fortran_allows() {
    for ok in [
        "I5/I5", "I5//", "/I5", "I5:I5", "2PF8.3", "1PE12.4", "I5,/,I5", "3/", "-2PD10.3",
    ] {
        assert!(Format::parse(ok).is_ok(), "{ok}");
    }
    for (bad, pos) in [
        ("I5 I5", 3),
        ("I5,,I5", 3),
        ("I5,", 3),
        (",I5", 0),
        ("F8", 2),
        ("F8.", 3),
        ("I", 1),
    ] {
        let e = Format::parse(bad).unwrap_err();
        assert_eq!(e.kind, ErrorKind::BadFormat, "{bad}");
        assert_eq!(e.position, pos, "{bad}: {}", e.reason);
        assert!(!e.reason.is_empty());
    }
    assert!(Format::parse("(I5").unwrap_err().reason.contains("')'"));
    assert!(
        Format::parse("'abc")
            .unwrap_err()
            .reason
            .contains("closing quote")
    );
    assert!(Format::parse("Q5").is_err());
    assert!(Format::parse("0I5").is_err());
    assert!(Format::parse("3X5").is_err());
    assert!(Format::parse("*(I2),I3").is_err());
    assert!(Format::parse("(I5))").is_err());
    assert!(Format::parse("3HAB").is_err());
}

#[test]
fn limits() {
    let nest = |n: usize| format!("{}I1{}", "(".repeat(n), ")".repeat(n));
    // the outer parentheses and 8 nested groups
    assert!(Format::parse(&nest(9)).is_ok());
    assert_eq!(Format::parse(&nest(10)).unwrap_err().kind, ErrorKind::Limit);
    assert!(Format::parse("100000(I1)").is_ok());
    assert_eq!(
        Format::parse("100001(I1)").unwrap_err().kind,
        ErrorKind::Limit
    );
    assert_eq!(
        Format::parse("I99999999999").unwrap_err().kind,
        ErrorKind::Limit
    );
}
