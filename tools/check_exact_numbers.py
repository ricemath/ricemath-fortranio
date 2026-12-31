"""Check that a new decimal literal in a Rust file is an exact number or is marked.

Rule: an exact number stays exact; a fraction is two integers (`1.0 / 3.0`), never rounded
decimal text. A decimal literal passes when its value is an integer or has a power of two as
denominator, or when a mark applies. Marks (a `//` comment that starts with the mark and has text):
`cited: SOURCE` (one line), `// cited-begin: SOURCE` to `// cited-end` (a measured number),
`exact-ok: REASON` (a tolerance or a limit), `// exact-ok-begin: REASON` to `// exact-ok-end`
(a table of constants). Code stops at a line `#[cfg(test)]`. Scope: tools/exact_scope.txt.
Standard library only. Usage: python3 -I tools/check_exact_numbers.py [--self-test]
"""

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCOPE = "tools/exact_scope.txt"
TOKEN = re.compile(
    r"[A-Za-z_]\w*|0[xob][0-9A-Fa-f_]+\w*"
    r"|\d[\d_]*(?:\.(?![.A-Za-z_])[\d_]*)?(?:[eE][+-]?[\d_]+)?[A-Za-z0-9_]*",
)
VALUE = re.compile(r"(\d*\.?\d*)(?:[eE]([+-]?\d+))?(f32|f64|[iu]\w*)?")
MARKS = ("cited", "exact-ok")


def raw_end(text: str, i: int) -> int:
    """Return the index after a raw string that starts at i, or -1 when none starts there."""
    j = i + 1 if text[i] == "r" else i + 2
    if text[i : i + 2] == "br" or text[i] == "r":
        k = j
        while k < len(text) and text[k] == "#":
            k += 1
        if k < len(text) and text[k] == '"':
            close = '"' + "#" * (k - j)
            end = text.find(close, k + 1)
            return len(text) if end < 0 else end + len(close)
    return -1


def quoted_end(text: str, i: int) -> int:
    """Return the index after the string literal whose quote is at i."""
    i += 1
    while i < len(text) and text[i] != '"':
        i += 2 if text[i] == "\\" else 1
    return min(i + 1, len(text))


def char_end(text: str, i: int) -> int:
    """Return the index after a character literal at i, or -1 for a lifetime."""
    if text[i + 1 : i + 2] == "\\":
        end = text.find("'", i + 3)
        return -1 if end < 0 else end + 1
    if text[i + 2 : i + 3] == "'":
        return i + 3
    return -1


def block_end(text: str, i: int) -> int:
    """Return the index after the nested block comment that starts at i."""
    depth = 0
    while i < len(text):
        if text.startswith("/*", i):
            depth += 1
            i += 2
        elif text.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return i


def skip_at(text: str, i: int) -> int:
    """Return the end of a string, char literal or block comment at i, or -1 when none."""
    c = text[i]
    prev_ok = i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")
    end = -1
    if c == '"':
        end = quoted_end(text, i)
    elif c in "rb" and prev_ok:
        end = raw_end(text, i)
    elif c == "'":
        end = char_end(text, i)
    elif text.startswith("/*", i):
        end = block_end(text, i)
    return end


def split_code(text: str) -> tuple[list[str], dict[int, str]]:
    """Return the code lines (strings and comments blanked) and the `//` comments by line."""
    code: list[str] = []
    comments: dict[int, str] = {}
    out: list[str] = []
    i = 0
    while i < len(text):
        if text.startswith("//", i):
            end = text.find("\n", i)
            end = len(text) if end < 0 else end
            comments[len(code) + 1] = text[i + 2 : end]
            i = end
            continue
        end = skip_at(text, i)
        if end > i:
            out.append("".join(ch for ch in text[i:end] if ch == "\n") or " ")
            i = end
            continue
        out.append(text[i])
        i += 1
    for line in "".join(out).split("\n"):
        code.append(line)
    return code, comments


def is_decimal(token: str) -> Fraction | None:
    """Return the value of a decimal literal token, or None when it is not a decimal literal."""
    if token[0] in "xob" or token[:2] in ("0x", "0b", "0o"):
        return None
    m = VALUE.fullmatch(token.replace("_", ""))
    if m is None:
        return None
    mant, exp, suffix = m.groups()
    if "." not in mant and exp is None and suffix not in ("f32", "f64"):
        return None
    if suffix and suffix[0] in "iu":
        return None
    return Fraction((mant.rstrip(".") or "0") + ("." in mant and ".0" or "")) * Fraction(10) ** int(exp or 0)


def exact(value: Fraction) -> bool:
    """Tell whether the denominator of value is a power of two."""
    d = value.denominator
    return d & (d - 1) == 0


def mark_text(comment: str, name: str) -> str | None:
    """Return the text after `name:` when the comment starts with it, else None."""
    c = comment.lstrip()
    if c.startswith(name + ":"):
        return c[len(name) + 1 :].strip()
    return None


def decimals(line: str) -> list[str]:
    """Return the decimal literals of one code line that are not exact."""
    bad = []
    for m in TOKEN.finditer(line):
        tok = m.group()
        if tok[0].isdigit() and (m.start() == 0 or line[m.start() - 1] != "."):
            value = is_decimal(tok)
            if value is not None and not exact(value):
                bad.append(tok)
    return bad


def update_state(comment: str, state: dict[str, bool], name: str) -> str | None:
    """Apply begin and end marks of a comment to state; return an error text or None."""
    for kind in MARKS:
        text = mark_text(comment, kind + "-begin")
        if text is not None:
            if not text:
                return f"mark {kind}-begin has no text"
            state[kind] = True
    return None


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the Rust text of a file."""
    lines = text.split("\n")
    for n, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            lines = lines[:n]
            break
    code, comments = split_code("\n".join(lines))
    errors: list[str] = []
    state = {"cited": False, "exact-ok": False}
    for n, line in enumerate(code, 1):
        comment = comments.get(n, "")
        err = update_state(comment, state, name)
        errors += [f"{name}:{n}: {err}"] if err else []
        errors += line_errors(name, n, line, comment, state)
        for kind in MARKS:
            if mark_text(comment, kind + "-end") is not None or comment.strip() == kind + "-end":
                state[kind] = False
    return errors


def line_errors(name: str, n: int, line: str, comment: str, state: dict[str, bool]) -> list[str]:
    """Return the errors of one code line."""
    errors = []
    allowed = any(state.values())
    for kind in MARKS:
        text = mark_text(comment, kind)
        if text is not None:
            if text:
                allowed = True
            else:
                errors.append(f"{name}:{n}: mark {kind} has no text")
    if allowed:
        return errors
    errors += [f"{name}:{n}: literal {t} is not exact; use a fraction or mark" for t in decimals(line)]
    return errors


def run_scope() -> int:
    """Check each file of the scope; return the exit code."""
    errors: list[str] = []
    for raw in (ROOT / SCOPE).read_text().split("\n"):
        path = raw.strip()
        if not path:
            continue
        f = ROOT / path
        if not f.is_file():
            print(f"{path}: not a file")
            return 1
        errors += check_text(path, f.read_text())
    for e in errors:
        print(e)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


PASSES = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1;",
    "let a = 0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\nlet a = 0.3;\n// exact-ok-end",
    "let a = 7 + 0xFF + 0b1 + 0o7 + 1_000;",
    "let a = pair.0 + pair.1.0; let r = 1..2; let m = 1.max(2); let u = 3u8;",
    'let s = "0.1"; // 0.1 here\n/* a /* 0.1 */ 0.2 */ let r = r#"0.3"#;',
    "let a = 3f64 + 2_f32 + 1_000.5;",
    "let a = 1.0;\n#[cfg(test)]\nlet b = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
    "let c = '\\''; let d = 'x'; let e = 1.0;",
]
FAILS = [
    ("let a = 0.3333333333333333;", "x:1: literal 0.3333333333333333 is not exact; use a fraction or mark"),
    ("\nlet a = 0.1_f64;", "x:2: literal 0.1_f64 is not exact"),
    ("let a = 0.1f32;", "literal 0.1f32"),
    ("let a = 1e-7;", "literal 1e-7"),
    ("let a = 2.5e-3;", "literal 2.5e-3"),
    ("let a = 3.1_41;", "literal 3.1_41"),
    ("let a = 1_000.1;", "literal 1_000.1"),
    ("let a = 1.1e0;", "literal 1.1e0"),
    ("let a = 0.1; // cited:", "mark cited has no text"),
    ("let a = 0.1; // exact-ok:", "mark exact-ok has no text"),
    ("// cited-begin:\nlet a = 1.0;", "mark cited-begin has no text"),
    ("// cited-end\nlet a = 0.1;", "x:2: literal 0.1"),
    ("let a = 0.1; // note: cited: x", "literal 0.1"),
]


def self_test() -> int:
    """Run the cases in memory; return the exit code."""
    bad = []
    for text in PASSES:
        errs = check_text("x", text)
        if errs:
            bad.append(f"must pass: {text!r}: {errs}")
    for text, want in FAILS:
        errs = check_text("x", text)
        if not any(want in e for e in errs):
            bad.append(f"must fail with {want!r}: {text!r}: {errs}")
    for b in bad:
        print(b)
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def main() -> int:
    """Run the self-test or the check of the scope."""
    return self_test() if sys.argv[1:] == ["--self-test"] else run_scope()


if __name__ == "__main__":
    sys.exit(main())
