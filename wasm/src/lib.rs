//! WebAssembly exports of `ricemath-fortranio` with a plain numbered ABI and no wasm-bindgen.
//!
//! The caller (see `wasm/js/index.js`) calls `input(n)`, writes `n` bytes at the returned address,
//! calls one function, reads the result bytes with `out_ptr()` and `out_len()`, and then calls
//! `release()`. A function returns 0 for success, or the error kind (1 or more). On error the result
//! bytes are `argument NUL reason`, and `err_position()` gives the byte position.
//! This crate has no `unsafe` block. Only the `no_mangle` attribute of each export is flagged by the lint.
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
#![expect(clippy::similar_names, reason = "paired names of records and values")]
#![expect(unsafe_code, reason = "kept from before lint standard v1")]

use core::cell::RefCell;
use ricemath_fortranio::format::Format;
use ricemath_fortranio::format::read::read_formatted;
use ricemath_fortranio::format::write::write_formatted;
use ricemath_fortranio::number::{self, Blanks};
use ricemath_fortranio::value::{Error, ErrorKind, Kind, Value};

/// Error kind of an argument that the wrapper cannot decode (not UTF-8, unknown type name).
pub const BAD_ARGUMENT: i32 = 10;

#[derive(Default)]
struct State {
    input: Vec<u8>,
    out: Vec<u8>,
    position: usize,
}

thread_local! {
    static ST: RefCell<State> = RefCell::new(State::default());
}

struct E {
    kind: i32,
    arg: &'static str,
    reason: String,
    position: usize,
}

type R = Result<Vec<u8>, E>;

fn code(k: ErrorKind) -> i32 {
    match k {
        ErrorKind::BadNumber => 1,
        ErrorKind::Overflow => 2,
        ErrorKind::BadLogical => 3,
        ErrorKind::BadFormat => 4,
        ErrorKind::Limit => 5,
        ErrorKind::Mismatch => 6,
        ErrorKind::NoData => 7,
        ErrorKind::Unsupported => 8,
        ErrorKind::EndOfInput => 9,
    }
}

fn from_err(arg: &'static str, x: &Error) -> E {
    E {
        kind: code(x.kind),
        arg,
        reason: x.reason.clone(),
        position: x.position,
    }
}

fn bad(arg: &'static str, reason: &str) -> E {
    E {
        kind: BAD_ARGUMENT,
        arg,
        reason: reason.to_string(),
        position: 0,
    }
}

fn finish(r: R) -> i32 {
    ST.with(|s| {
        let mut s = s.borrow_mut();
        match r {
            Ok(v) => {
                s.out = v;
                0
            }
            Err(e) => {
                let mut v = e.arg.as_bytes().to_vec();
                v.push(0);
                v.extend_from_slice(e.reason.as_bytes());
                s.out = v;
                s.position = e.position;
                e.kind
            }
        }
    })
}

/// Reads the next `len` bytes of the input at `*at` as text.
fn take(at: &mut usize, len: usize, arg: &'static str) -> Result<String, E> {
    ST.with(|s| {
        let s = s.borrow();
        let end = at.checked_add(len).filter(|&n| n <= s.input.len());
        let end = end.ok_or_else(|| bad(arg, "the input is shorter than its length"))?;
        let t = core::str::from_utf8(&s.input[*at..end])
            .map_err(|_| bad(arg, "the text is not UTF-8"))?;
        *at = end;
        Ok(t.to_string())
    })
}

fn blanks(b: i32) -> Blanks {
    if b == 0 { Blanks::Null } else { Blanks::Zero }
}

fn us(arg: &'static str, n: i32) -> Result<usize, E> {
    usize::try_from(n).map_err(|_| bad(arg, "the value is negative"))
}

/// Gives the address of an input area of `len` bytes. The old input is gone.
#[unsafe(no_mangle)]
pub extern "C" fn input(len: i32) -> *const u8 {
    ST.with(|s| {
        let mut s = s.borrow_mut();
        s.input = vec![0; usize::try_from(len).unwrap_or(0)];
        s.input.as_ptr()
    })
}

/// Address of the result bytes of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn out_ptr() -> *const u8 {
    ST.with(|s| s.borrow().out.as_ptr())
}

/// Length of the result bytes of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn out_len() -> i32 {
    ST.with(|s| i32::try_from(s.borrow().out.len()).unwrap_or(i32::MAX))
}

/// Byte position of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn err_position() -> i32 {
    ST.with(|s| i32::try_from(s.borrow().position).unwrap_or(i32::MAX))
}

/// Gives all memory of the input and the result back. Call it after each call, also after an error.
#[unsafe(no_mangle)]
pub extern "C" fn release() {
    ST.with(|s| *s.borrow_mut() = State::default());
}

/// Size in bytes of the memory held by the input and result areas (0 after `release`).
#[unsafe(no_mangle)]
pub extern "C" fn held() -> i32 {
    ST.with(|s| {
        let s = s.borrow();
        i32::try_from(s.input.capacity() + s.out.capacity()).unwrap_or(i32::MAX)
    })
}

/// Result: 8 bytes, the `f64` in little-endian order.
#[unsafe(no_mangle)]
pub extern "C" fn parse_real_free(len: i32) -> i32 {
    finish((|| {
        let t = take(&mut 0, us("text", len)?, "text")?;
        let v = number::parse_real_free(&t).map_err(|x| from_err("text", &x))?;
        Ok(v.to_le_bytes().to_vec())
    })())
}

/// Result: 4 bytes, the `f32` in little-endian order.
#[unsafe(no_mangle)]
pub extern "C" fn parse_real_free_f32(len: i32) -> i32 {
    finish((|| {
        let t = take(&mut 0, us("text", len)?, "text")?;
        let v = number::parse_real_free_f32(&t).map_err(|x| from_err("text", &x))?;
        Ok(v.to_le_bytes().to_vec())
    })())
}

/// Result: 8 bytes, the `f64`.
#[unsafe(no_mangle)]
pub extern "C" fn parse_real_field(len: i32, w: i32, d: i32, scale: i32, blanks_mode: i32) -> i32 {
    finish((|| {
        let t = take(&mut 0, us("text", len)?, "text")?;
        let v = number::parse_real_field(&t, us("w", w)?, us("d", d)?, scale, blanks(blanks_mode))
            .map_err(|x| from_err("text", &x))?;
        Ok(v.to_le_bytes().to_vec())
    })())
}

/// Result: 4 bytes, the `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn parse_real_field_f32(
    len: i32,
    w: i32,
    d: i32,
    scale: i32,
    blanks_mode: i32,
) -> i32 {
    finish((|| {
        let t = take(&mut 0, us("text", len)?, "text")?;
        let v =
            number::parse_real_field_f32(&t, us("w", w)?, us("d", d)?, scale, blanks(blanks_mode))
                .map_err(|x| from_err("text", &x))?;
        Ok(v.to_le_bytes().to_vec())
    })())
}

/// Result: 8 bytes, the `i64`.
#[unsafe(no_mangle)]
pub extern "C" fn parse_int_field(len: i32, w: i32, blanks_mode: i32) -> i32 {
    finish((|| {
        let t = take(&mut 0, us("text", len)?, "text")?;
        let v = number::parse_int_field(&t, us("w", w)?, blanks(blanks_mode))
            .map_err(|x| from_err("text", &x))?;
        Ok(v.to_le_bytes().to_vec())
    })())
}

/// Result: 8 bytes, the `u64`.
#[unsafe(no_mangle)]
pub extern "C" fn parse_radix_field(len: i32, w: i32, radix: i32, blanks_mode: i32) -> i32 {
    finish((|| {
        let t = take(&mut 0, us("text", len)?, "text")?;
        let radix = u32::try_from(radix).map_err(|_| bad("radix", "the value is negative"))?;
        let v = number::parse_radix_field(&t, us("w", w)?, radix, blanks(blanks_mode))
            .map_err(|x| from_err("text", &x))?;
        Ok(v.to_le_bytes().to_vec())
    })())
}

/// Result: 1 byte, 1 for true and 0 for false.
#[unsafe(no_mangle)]
pub extern "C" fn parse_logical_field(len: i32, w: i32) -> i32 {
    finish((|| {
        let t = take(&mut 0, us("text", len)?, "text")?;
        let v = number::parse_logical_field(&t, us("w", w)?).map_err(|x| from_err("text", &x))?;
        Ok(vec![u8::from(v)])
    })())
}

/// Result: the digits as text.
#[unsafe(no_mangle)]
pub extern "C" fn digits_fixed(x: f64, d: i32) -> i32 {
    finish((|| Ok(number::digits_fixed(x, us("d", d)?).into_bytes()))())
}

/// Result: 4 bytes, the decimal exponent (`i32`, little-endian), then the digits as text.
#[unsafe(no_mangle)]
pub extern "C" fn digits_exp(x: f64, n: i32) -> i32 {
    finish((|| {
        let (s, e) = number::digits_exp(x, us("n", n)?);
        let mut v = e.to_le_bytes().to_vec();
        v.extend_from_slice(s.as_bytes());
        Ok(v)
    })())
}

/// Result: the line with tabs replaced by blanks.
#[unsafe(no_mangle)]
pub extern "C" fn expand_tabs(len: i32) -> i32 {
    finish((|| {
        let t = take(&mut 0, us("line", len)?, "line")?;
        Ok(ricemath_fortranio::fixed::expand_tabs(&t).into_bytes())
    })())
}

/// Result: the text without the blanks at its end.
#[unsafe(no_mangle)]
pub extern "C" fn trim(len: i32) -> i32 {
    finish((|| {
        let t = take(&mut 0, us("text", len)?, "text")?;
        Ok(ricemath_fortranio::trim(&t).into_bytes())
    })())
}

fn unescape(s: &str) -> String {
    let mut o = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => o.push('\n'),
                Some('t') => o.push('\t'),
                Some(x) => o.push(x),
                None => o.push('\\'),
            }
        } else {
            o.push(c);
        }
    }
    o
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

fn parse_kind(t: &str) -> Result<Kind, E> {
    let n = |r: &str| {
        r.parse::<usize>()
            .map_err(|_| bad("kinds", "the text length is not a number"))
    };
    Ok(match t {
        "i4" => Kind::Int4,
        "i8" => Kind::Int8,
        "r4" => Kind::Real4,
        "r8" => Kind::Real8,
        "c4" => Kind::Complex4,
        "c8" => Kind::Complex8,
        "l" => Kind::Logical,
        _ => match t.strip_prefix('a') {
            Some(r) => Kind::Text(n(r)?),
            None => {
                return Err(bad(
                    "kinds",
                    &format!("unknown type '{t}'; use i4 i8 r4 r8 c4 c8 l aN"),
                ));
            }
        },
    })
}

fn hex32(s: &str, arg: &'static str) -> Result<f32, E> {
    u32::from_str_radix(s, 16)
        .map(f32::from_bits)
        .map_err(|_| bad(arg, "bad number bits"))
}

fn hex64(s: &str, arg: &'static str) -> Result<f64, E> {
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| bad(arg, "bad number bits"))
}

fn decode_value(line: &str) -> Result<Value, E> {
    let p: Vec<&str> = line.split('\t').collect();
    let need = |n: usize| {
        if p.len() == n {
            Ok(())
        } else {
            Err(bad("values", "a value has the wrong shape"))
        }
    };
    let int = |s: &str| {
        s.parse::<i64>()
            .map_err(|_| bad("values", "an integer is not valid"))
    };
    match p[0] {
        "i4" => {
            need(2)?;
            i32::try_from(int(p[1])?)
                .map(Value::Int4)
                .map_err(|_| bad("values", "an i4 value does not fit 32 bits"))
        }
        "i8" => {
            need(2)?;
            Ok(Value::Int(int(p[1])?))
        }
        "r4" => {
            need(2)?;
            Ok(Value::Real4(hex32(p[1], "values")?))
        }
        "r8" => {
            need(2)?;
            Ok(Value::Real8(hex64(p[1], "values")?))
        }
        "c4" => {
            need(3)?;
            Ok(Value::Complex4(
                hex32(p[1], "values")?,
                hex32(p[2], "values")?,
            ))
        }
        "c8" => {
            need(3)?;
            Ok(Value::Complex8(
                hex64(p[1], "values")?,
                hex64(p[2], "values")?,
            ))
        }
        "l" => {
            need(2)?;
            Ok(Value::Logical(p[1] == "1"))
        }
        "a" => {
            need(2)?;
            Ok(Value::Text(unescape(p[1])))
        }
        _ => Err(bad("values", "unknown value type")),
    }
}

fn encode_value(v: &Value) -> String {
    match v {
        Value::Int4(i) => format!("i4\t{i}"),
        Value::Int(i) => format!("i8\t{i}"),
        Value::Real4(f) => format!("r4\t{:08X}", f.to_bits()),
        Value::Real8(f) => format!("r8\t{:016X}", f.to_bits()),
        Value::Complex4(a, b) => format!("c4\t{:08X}\t{:08X}", a.to_bits(), b.to_bits()),
        Value::Complex8(a, b) => format!("c8\t{:016X}\t{:016X}", a.to_bits(), b.to_bits()),
        Value::Logical(b) => format!("l\t{}", u8::from(*b)),
        Value::Text(t) => format!("a\t{}", escape(t)),
    }
}

/// Input: format text (`flen` bytes), kinds `i4,r8,a5` (`klen` bytes), `nrec` records
/// (escaped, joined by a new line; `rlen` bytes). Result: one line per value (each ends with a new line), fields split by a tab.
#[unsafe(no_mangle)]
pub extern "C" fn format_read(flen: i32, klen: i32, nrec: i32, rlen: i32) -> i32 {
    finish((|| {
        let mut at = 0;
        let f = take(&mut at, us("format", flen)?, "format")?;
        let k = take(&mut at, us("kinds", klen)?, "kinds")?;
        let r = take(&mut at, us("records", rlen)?, "records")?;
        let fmt = Format::parse(&f).map_err(|x| from_err("format", &x))?;
        let kinds = if k.is_empty() {
            Vec::new()
        } else {
            k.split(',')
                .map(parse_kind)
                .collect::<Result<Vec<_>, _>>()?
        };
        let recs: Vec<String> = if nrec == 0 {
            Vec::new()
        } else {
            r.split('\n').map(unescape).collect()
        };
        if recs.len() != us("nrec", nrec)? {
            return Err(bad(
                "records",
                "the record count does not agree with the records",
            ));
        }
        let refs: Vec<&str> = recs.iter().map(String::as_str).collect();
        let mut out = Vec::new();
        read_formatted(&fmt, &refs, &kinds, &mut out).map_err(|x| from_err("records", &x))?;
        let lines: Vec<String> = out.iter().map(encode_value).collect();
        Ok(lines
            .iter()
            .flat_map(|l| [l.as_str(), "\n"])
            .collect::<String>()
            .into_bytes())
    })())
}

/// Input: format text (`flen` bytes), then `nvals` values, one per line (`vlen` bytes).
/// Result: the records, each ends with a new line (text is escaped).
#[unsafe(no_mangle)]
pub extern "C" fn format_write(flen: i32, nvals: i32, vlen: i32) -> i32 {
    finish((|| {
        let mut at = 0;
        let f = take(&mut at, us("format", flen)?, "format")?;
        let v = take(&mut at, us("values", vlen)?, "values")?;
        let fmt = Format::parse(&f).map_err(|x| from_err("format", &x))?;
        let vals: Vec<Value> = if nvals == 0 {
            Vec::new()
        } else {
            v.split('\n').map(decode_value).collect::<Result<_, _>>()?
        };
        if vals.len() != us("nvals", nvals)? {
            return Err(bad(
                "values",
                "the value count does not agree with the values",
            ));
        }
        let refs: Vec<_> = vals.iter().map(Value::as_ref).collect();
        let recs = write_formatted(&fmt, &refs).map_err(|x| from_err("values", &x))?;
        let recs: Vec<String> = recs.iter().map(|r| escape(r)).collect();
        Ok(recs
            .iter()
            .flat_map(|l| [l.as_str(), "\n"])
            .collect::<String>()
            .into_bytes())
    })())
}
