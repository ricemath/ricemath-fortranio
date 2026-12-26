//! Prints the records of an unformatted sequential file: the number, the length, and the first values.
//!
//! Use: `cargo run --features std --example unformatted_records -- FILE "i4, 3*r8" [4le|4be|8le|8be]`
//! Without the third argument the layout of the markers is detected.
#![expect(
    clippy::indexing_slicing,
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "test code: unwrap, indexing and casts stop a failing test at once"
)]
use ricemath_fortranio::unformatted::{
    Detection, Endian, FileRecords, Layout, MarkerSize, RecordReader, detect_layout, parse_layout,
};
use std::io::Read;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("use: unformatted_records FILE LAYOUT [4le|4be|8le|8be]");
        std::process::exit(2);
    }
    let specs = parse_layout(&args[2]).unwrap_or_else(|e| {
        eprintln!("layout: {e}");
        std::process::exit(2);
    });
    let mut file = std::fs::File::open(&args[1]).unwrap_or_else(|e| {
        eprintln!("{}: {e}", args[1]);
        std::process::exit(2);
    });
    let len = file.metadata().map_or(0, |m| m.len());
    let layout = match args.get(3).map(String::as_str) {
        Some("4le") => Layout::new(MarkerSize::Four, Endian::Little),
        Some("4be") => Layout::new(MarkerSize::Four, Endian::Big),
        Some("8le") => Layout::new(MarkerSize::Eight, Endian::Little),
        Some("8be") => Layout::new(MarkerSize::Eight, Endian::Big),
        _ => {
            let mut first = Vec::new();
            let _ = (&mut file).take(65536).read_to_end(&mut first);
            match detect_layout(&first, len) {
                Detection::One(l) => l,
                Detection::Several(v) => {
                    eprintln!(
                        "several layouts fit: {}",
                        v.iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join("; ")
                    );
                    v[0]
                }
                Detection::NoMatch => {
                    eprintln!("no layout fits this file");
                    std::process::exit(1);
                }
            }
        }
    };
    println!("layout: {layout}");
    let records = FileRecords::new(file, layout).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2);
    });
    for (i, rec) in records.enumerate() {
        match rec {
            Ok(bytes) => {
                let mut r = RecordReader::new(&bytes, layout.endian).for_record(i + 1);
                let values = r.read_fields(&specs, 8);
                println!("{} {} {values:?}", i + 1, bytes.len());
            }
            Err(e) => {
                println!("error: {e}");
                std::process::exit(1);
            }
        }
    }
}
