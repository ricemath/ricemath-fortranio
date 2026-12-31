//! gfortran reads what the crate wrote: unformatted files, with the reader tests/oracle/rw/unfread.f90.
//! This file starts gfortran and reads a file of the repository, so the crate package leaves it out.
#![cfg(test)]
#![cfg(feature = "std")]

use ricemath_fortranio::unformatted::*;
use std::process::Command;
// ---- gfortran reads what the crate wrote ----

fn gfortran() -> Command {
    let home = std::env::var("HOME").unwrap_or_default();
    let path = std::env::var("PATH").unwrap_or_default();
    let mut c = Command::new("gfortran");
    c.env("PATH", format!("{home}/.local/rlang/bin:{path}"));
    c
}

/// True when `name` starts. A missing program ends the test with a SKIP line,
/// unless RICEMATH_REPO_TESTS=1 (the gate sets it): then it is an error.
fn tool_present(name: &str) -> bool {
    let found = gfortran_probe(name);
    if !found {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "{name} is not installed (RICEMATH_REPO_TESTS=1)"
        );
        println!("SKIP: {name} is not installed");
    }
    found
}

fn gfortran_probe(name: &str) -> bool {
    let mut c = gfortran();
    c.arg("--version");
    if name != "gfortran" {
        c = Command::new(name);
        c.arg("--version");
    }
    c.output().is_ok()
}

fn le_hex8(x: f64, endian: Endian) -> String {
    let _ = endian;
    format!("{:016X}", x.to_bits())
}

#[test]
fn gfortran_reads_what_the_crate_wrote() {
    if !tool_present("gfortran") {
        return;
    }
    let src = std::fs::canonicalize("tests/oracle/rw/unfread.f90").unwrap();
    let base = std::env::temp_dir().join(format!("fortranio_rw_{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let write_files = |dir: &std::path::Path, marker, endian| {
        let layout = Layout::new(marker, endian);
        let mut w = RecordWriter::new(layout).with_max_subrecord(16);
        let rec = |f: &dyn Fn(&mut RecordEncoder)| {
            let mut e = RecordEncoder::new(endian);
            f(&mut e);
            e.into_bytes()
        };
        let r8 = [1.5f64, -2.25, 1e100];
        w.write_record(&rec(&|e| {
            e.put_text("ABCDEFGHIJKLMNOPQRST", 20);
        }));
        w.write_record(&rec(&|e| {
            e.put(7i32);
        }));
        w.write_record(&rec(&|e| {
            e.put(42i32).put_slice(&r8);
        }));
        w.write_record(&[]);
        w.write_record(&rec(&|e| {
            e.put_slice(&[1i32, 2, 3, 4, 5, 6, 7, 8]);
        }));
        w.write_record(&rec(&|e| {
            e.put_logical(4, true)
                .unwrap()
                .put_logical(4, false)
                .unwrap()
                .put_complex(1.0f32, -2.0f32)
                .put(-3i16)
                .put(-1i8)
                .put(1_234_567_890_123_i64);
        }));
        std::fs::write(dir.join("rw_seq.bin"), w.as_bytes()).unwrap();
        let mut dir_bytes = Vec::new();
        let df = DirectFile::new(16);
        df.write_record(
            &mut dir_bytes,
            1,
            &rec(&|e| {
                e.put_slice(&[1i64, 2]);
            }),
        )
        .unwrap();
        df.write_record(
            &mut dir_bytes,
            2,
            &rec(&|e| {
                e.put_slice(&[3.5f64, -0.125]);
            }),
        )
        .unwrap();
        df.write_record(
            &mut dir_bytes,
            3,
            &rec(&|e| {
                e.put_text("abcdefghijklmnop", 16);
            }),
        )
        .unwrap();
        std::fs::write(dir.join("rw_dir.bin"), dir_bytes).unwrap();
        std::fs::write(
            dir.join("rw_str.bin"),
            rec(&|e| {
                e.put(7i32).put(2.5f64).put_text("xyz", 3);
            }),
        )
        .unwrap();
    };
    for (name, flags, marker, endian) in [
        (
            "m4le",
            vec!["-fmax-subrecord-length=16"],
            MarkerSize::Four,
            Endian::Little,
        ),
        (
            "m8be",
            vec![
                "-fconvert=big-endian",
                "-frecord-marker=8",
                "-fmax-subrecord-length=16",
            ],
            MarkerSize::Eight,
            Endian::Big,
        ),
    ] {
        let dir = base.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("unfread");
        let st = gfortran()
            .args(["-std=gnu", "-O0"])
            .args(&flags)
            .arg(&src)
            .arg("-o")
            .arg(&exe)
            .status()
            .expect("gfortran is required");
        assert!(st.success());
        let r8 = [1.5f64, -2.25, 1e100];
        write_files(&dir, marker, endian);
        let out = Command::new(&exe).current_dir(&dir).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let got = String::from_utf8(out.stdout).unwrap();
        let want = format!(
            "S1 ABCDEFGHIJKLMNOPQRST\nS2 7\nS3 42 {} {} {}\nS4\nS5 1 2 3 4 5 6 7 8\nS6  T F 3F800000 C0000000 -3 -1 1234567890123\nD1  1 2\nD2  {} {}\nD3 abcdefghijklmnop\nT1 7 {} xyz\n",
            le_hex8(r8[0], endian),
            le_hex8(r8[1], endian),
            le_hex8(r8[2], endian),
            le_hex8(3.5, endian),
            le_hex8(-0.125, endian),
            le_hex8(2.5, endian)
        );
        let norm = |s: &str| {
            s.lines()
                .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(norm(&got), norm(&want), "{name}");
    }
    let _ = std::fs::remove_dir_all(&base);
}
