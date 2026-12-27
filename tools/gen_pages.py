"""Add the language line and the footer to each user page.

`python3 -I tools/gen_pages.py --write` changes the pages; `--check` fails when a page differs.
Other generators import `fix_page` from this file by path, so their output keeps the form.
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-fortranio/blob/main/"
MARK = "<!-- user-page -->"
FOOTER_START = "---\n**[justanyone.com](https://justanyone.com)**"
# name, folder, page, anchor
LANGUAGES = (
    ("Rust", ".", "README.md", "rust"),
    ("Go", "go", "go/README.md", "go"),
    ("Python", "python", "python/README.md", "python"),
    ("JavaScript and TypeScript", "wasm", "wasm/js/README.md", "js"),
    ("C", "capi", "docs/c-api.md", "c"),
    ("R", "r", "r/README.md", "r"),
    ("Perl", "perl", ("docs/perl.md", "perl/README.md"), "perl"),
    ("Java", "java", "java/README.md", "java"),
    ("Ada", "ada", ("docs/ada.md", "ada/README.md"), "ada"),
    ("Kotlin", "kotlin", "kotlin/README.md", "kotlin"),
    ("Fortran", "fortran", "fortran/README.md", "fortran"),
    ("COBOL", "cobol", "cobol/README.md", "cobol"),
    ("MATLAB and Octave", "matlab", ("docs/matlab.md", "matlab/README.md"), "matlab"),
    ("C# and .NET", "csharp", "csharp/README.md", "csharp"),
    ("Excel", "excel", ("docs/excel.md", "excel/README.md"), "excel"),
    ("PHP", "php", "php/README.md", "php"),
    ("Swift", "swift", "swift/README.md", "swift"),
    ("Visual Basic", "vb", "vb/README.md", "vb"),
)
PAGES = (
    "README.md", "docs/pages/functions.md", "docs/pages/under-construction.md", "docs/c-api.md",
    "go/README.md", "python/README.md", "wasm/js/README.md", "r/README.md", "perl/README.md",
    "java/README.md", "ada/README.md", "fortran/README.md", "cobol/README.md", "matlab/README.md",
    "csharp/README.md", "excel/README.md", "excel-xll/README.md", "kotlin/README.md",
    "php/README.md", "swift/README.md", "vb/README.md",
)
FOOTER = (
    f"{FOOTER_START} is the home page of Kevin J. Rice, who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n{MARK}\n"
)


def language_line(root: pathlib.Path = ROOT) -> str:
    """Return the one-line list of languages."""
    parts = []
    for name, folder, page, anchor in LANGUAGES:
        if (root / folder).is_dir():
            pages = (page,) if isinstance(page, str) else page
            found = [p for p in pages if (root / p).is_file()]
            parts.append(f"[{name}]({BASE}{found[0] if found else pages[-1]})")
        else:
            target = f"{BASE}docs/pages/under-construction.md#{anchor}"
            parts.append(f"[{name} (under construction)]({target})")
    return "**Languages:** " + " | ".join(parts)


def strip_page(text: str) -> str:
    """Remove the language line, the mark and the footer."""
    cut = text.find("\n" + FOOTER_START)
    if cut >= 0:
        text = text[:cut]
    lines = [
        line
        for line in text.split("\n")
        if line != MARK and not line.startswith("**Languages:**")
    ]
    return "\n".join(lines).strip("\n") + "\n"


def fix_page(text: str, root: pathlib.Path = ROOT) -> str:
    """Return the page with one language line below the title and the footer at the end."""
    lines = strip_page(text).split("\n")
    at = next(i for i, line in enumerate(lines) if line.startswith("# "))
    while lines[at + 1 : at + 2] == [""]:
        del lines[at + 1]
    lines[at + 1 : at + 1] = ["", language_line(root), ""]
    return "\n".join(lines).rstrip("\n") + "\n\n" + FOOTER


def main() -> None:
    """Write or check the pages."""
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    bad = []
    for name in PAGES:
        path = ROOT / name
        if not path.is_file():
            continue
        old = path.read_text(encoding="utf-8")
        new = fix_page(old)
        if new != old:
            bad.append(name)
            if mode == "--write":
                path.write_text(new, encoding="utf-8")
    if bad and mode != "--write":
        sys.exit("pages differ from the generator: " + ", ".join(bad))
    print("pages: ok" if not bad or mode != "--write" else "pages: written " + ", ".join(bad))


if __name__ == "__main__":
    main()
