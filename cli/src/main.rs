//! `fortranio-compare old.txt new.txt [--abs X] [--rel X] [--rules FILE] [--json] [--printed-digits]
//! [--nan-equal] [--exact-blanks]`. Result code: 0 equal, 1 different, 2 error.
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a command line tool: the report goes to the output streams"
)]
#![expect(
    clippy::indexing_slicing,
    reason = "the line before checks that two files were named"
)]
use ricemath_fortranio::compare::{Options, Rules, compare_text};
use std::process::ExitCode;

fn number(args: &mut core::slice::Iter<'_, String>, name: &str) -> Result<f64, String> {
    let text = args.next().ok_or_else(|| format!("{name} needs a value"))?;
    match ricemath_fortranio::number::parse_real_free(text) {
        Ok(v) if v.is_finite() && v >= 0.0 => Ok(v),
        _ => Err(format!("{name}: bad number {text:?}")),
    }
}

fn run(args: &[String]) -> Result<bool, String> {
    let mut opts = Options::default();
    let mut files = Vec::new();
    let mut json = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--abs" => opts.abs_tol = number(&mut it, "--abs")?,
            "--rel" => opts.rel_tol = number(&mut it, "--rel")?,
            "--rules" => {
                let path = it.next().ok_or("--rules needs a file")?;
                let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
                opts.rules = Rules::parse(&text).map_err(|e| format!("{path}: {}", e.reason))?;
            }
            "--json" => json = true,
            "--printed-digits" => opts.printed_digits = true,
            "--nan-equal" => opts.nan_equal = true,
            "--exact-blanks" => opts.exact_blanks = true,
            s if s.starts_with("--") => return Err(format!("unknown option {s}")),
            _ => files.push(a.clone()),
        }
    }
    if files.len() != 2 {
        return Err(
            "usage: fortranio-compare old.txt new.txt [--abs X] [--rel X] [--rules FILE] [--json]"
                .into(),
        );
    }
    let read = |p: &String| {
        std::fs::read(p)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .map_err(|e| format!("{p}: {e}"))
    };
    let (a, b) = (read(&files[0])?, read(&files[1])?);
    let report = compare_text(&a, &b, &opts);
    if json {
        println!("{}", report.to_json());
    } else {
        print!("{}", report.to_text());
    }
    Ok(report.equal)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("fortranio-compare: {e}");
            ExitCode::from(2)
        }
    }
}
