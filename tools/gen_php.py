"""Make php/src/declarations.h from the C headers of the capi crate."""

import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_fortranio.h"
OUTPUT = ROOT / "php" / "src" / "declarations.h"
BANNER = "/* Made by tools/gen_php.py from capi/include/ricemath_fortranio.h. Do not edit. */\n"


def strip(text: str) -> str:
    """Remove comments, preprocessor lines and the C++ guard from the header text."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    text = re.sub(r"#ifdef __cplusplus.*?#endif", "", text, flags=re.DOTALL)
    lines = [ln.rstrip() for ln in text.splitlines() if not ln.lstrip().startswith("#")]
    return re.sub(r"\n{3,}", "\n\n", "\n".join(lines)).strip() + "\n"


def type_names(text: str) -> list[str]:
    """Return the names that a typedef declares."""
    flags = re.MULTILINE | re.DOTALL
    names = re.findall(r"^\s*typedef\s+struct\s+\w+\s*\{.*?\}\s*(\w+);", text, flags)
    names += re.findall(r"^\s*typedef\s+struct\s+\w+\s+(\w+);", text, re.MULTILINE)
    return names


def build(header: pathlib.Path) -> str:
    """Return the text of the declarations file for one header."""
    body = strip(header.read_text(encoding="utf-8"))
    names = type_names(body)
    repeated = sorted({n for n in names if names.count(n) > 1})
    if repeated:
        message = "type declared twice: " + ", ".join(repeated)
        raise SystemExit(message)
    if not names or "rm_fortranio_" not in body:
        message = "no declaration found in " + str(header)
        raise SystemExit(message)
    return BANNER + "\n" + body


def main() -> int:
    """Write the file, or with --check compare it."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when the file is stale")
    args = parser.parse_args()
    want = build(HEADER)
    if args.check:
        have = OUTPUT.read_text(encoding="utf-8") if OUTPUT.exists() else ""
        if have != want:
            sys.stderr.write("php/src/declarations.h is stale: run python3 tools/gen_php.py\n")
            return 1
        return 0
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(want, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
