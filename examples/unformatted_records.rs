//! Prints the records of an unformatted sequential file: the number, the length, and the first values.
//!
//! Use: `cargo run --features std --example unformatted_records -- FILE "i4, 3*r8" [4le|4be|8le|8be]`
//! Without the third argument the layout of the markers is detected.
use ricemath_fortranio::unformatted::{
    Detection, Endian, FileRecords, Layout, MarkerSize, RecordReader, detect_layout, parse_layout,
};
use std::io::{Read, Write};

fn main() -> std::io::Result<()> {
    let mut output = std::io::stdout().lock();
    let args: Vec<String> = std::env::args().collect();
    let (Some(path), Some(spec)) = (args.get(1), args.get(2)) else {
        let _ = writeln!(
            std::io::stderr().lock(),
            "use: unformatted_records FILE LAYOUT [4le|4be|8le|8be]"
        );
        std::process::exit(2);
    };
    let specs = parse_layout(spec).unwrap_or_else(|e| {
        let _ = writeln!(std::io::stderr().lock(), "layout: {e}");
        std::process::exit(2);
    });
    let mut file = std::fs::File::open(path).unwrap_or_else(|e| {
        let _ = writeln!(std::io::stderr().lock(), "{}: {e}", path);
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
                    let _ = writeln!(
                        std::io::stderr().lock(),
                        "several layouts fit: {}",
                        v.iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join("; ")
                    );
                    *v.first()
                        .ok_or_else(|| std::io::Error::other("no layout fits"))?
                }
                Detection::NoMatch => {
                    let _ = writeln!(std::io::stderr().lock(), "no layout fits this file");
                    std::process::exit(1);
                }
            }
        }
    };
    writeln!(output, "layout: {layout}")?;
    let records = FileRecords::new(file, layout).unwrap_or_else(|e| {
        let _ = writeln!(std::io::stderr().lock(), "{e}");
        std::process::exit(2);
    });
    for (i, rec) in records.enumerate() {
        match rec {
            Ok(bytes) => {
                let mut r = RecordReader::new(&bytes, layout.endian).for_record(i + 1);
                let values = r.read_fields(&specs, 8);
                writeln!(output, "{} {} {values:?}", i + 1, bytes.len())?;
            }
            Err(e) => {
                writeln!(output, "error: {e}")?;
                std::process::exit(1);
            }
        }
    }
    Ok(())
}
