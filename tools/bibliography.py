#!/usr/bin/env python3
"""Register of sources and methods for the public functions.

  python3 -I tools/bibliography.py --check   fail when the register and the code disagree
  python3 -I tools/bibliography.py --write   write the generated files
  python3 -I tools/bibliography.py --gaps    print the gap lines of functions with no entry

The form of the files is in docs/bibliography/README.md. `--root DIR` works on another tree (tests use it).
"""
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READ_RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "direct": "read directly",
    "via": "not read; known through another work",
    "none": "not read",
}
BEGIN = "<!-- bibliography:begin -->"
END = "<!-- bibliography:end -->"
SRC_TAG = "<!-- bibliography -->"
PAID = "only a paid standard; closed by the owner's decision of 2026-12-25"

IMPL = re.compile(r"^impl(?:<.*?>)?\s+(?:(?P<tr>[\w:]+)(?:<.*?>)?\s+for\s+)?(?P<ty>\w+)")
PUBFN = re.compile(r"^(?P<ind>\s*)pub (?:const )?fn (?P<name>\w+)")


def load_toml(path):
    if not path.is_file():
        return {}
    with path.open("rb") as handle:
        return tomllib.load(handle)


def slug(heading):
    text = re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower())
    return text.replace(" ", "-")


def public_functions(root):
    """Return {name: (relative path, line index)} for the public functions of src/."""
    found = {}
    for path in sorted((root / "src").rglob("*.rs")):
        current = None
        rel = path.relative_to(root).as_posix()
        for index, line in enumerate(path.read_text().split("\n")):
            if line.startswith("}"):
                current = None
                continue
            match = IMPL.match(line)
            if match:
                current = None if match.group("tr") else match.group("ty")
                continue
            match = PUBFN.match(line)
            if not match:
                continue
            if match.group("ind") == "":
                found[match.group("name")] = (rel, index)
            elif current and match.group("ind") == "    ":
                found[f"{current}::{match.group('name')}"] = (rel, index)
    return found


class Register:
    def __init__(self, root):
        self.root = root
        self.works = load_toml(root / "docs/bibliography/works.toml")
        self.entries = load_toml(root / "docs/bibliography/functions.toml")
        self.functions = public_functions(root)
        self.errors = []

    def fail(self, name, text):
        self.errors.append(f"{name}: {text}")

    def entry_of(self, name):
        if name in self.entries:
            return name, self.entries[name]
        if "::" in name:
            wild = name.split("::")[0] + "::*"
            if wild in self.entries:
                return wild, self.entries[wild]
        return None, None

    def headings(self, method):
        """The method text 'docs/methods/x.md#h' gives the file text and the anchor, or None."""
        if "#" not in method:
            return None
        file, anchor = method.split("#", 1)
        path = self.root / file
        if not file.startswith("docs/methods/") or not path.is_file():
            return None
        slugs = {slug(m.group(1)) for m in re.finditer(r"^#+\s+(.*)$", path.read_text(), re.M)}
        return anchor in slugs

    def complete(self, name, seen=()):
        key, entry = self.entry_of(name)
        if entry is None or name in seen:
            return False
        kind = entry.get("kind")
        if kind == "same-as":
            return self.complete(entry.get("of", ""), seen + (name,))
        if kind in ("definition", "derived"):
            return self.headings(entry.get("method", "")) is True
        if self.headings(entry.get("method", "")) is not True:
            return False
        return any(
            r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
            for r in entry.get("refs", [])
        )

    def gap_list(self):
        path = self.root / "docs/missing-citations.txt"
        out = {}
        if path.is_file():
            for line in path.read_text().splitlines():
                if line.strip():
                    name, _, reason = line.partition("\t")
                    out[name] = reason
        return out

    def first_gaps(self):
        path = self.root / "docs/bibliography/first-gaps.txt"
        return {l.strip() for l in path.read_text().splitlines() if l.strip()} if path.is_file() else set()

    # ---- checks -------------------------------------------------------------------------------------------
    def check_works(self):
        for key, work in self.works.items():
            if work.get("kind") not in WORK_KINDS:
                self.fail(key, f"work needs `kind` as one of {sorted(WORK_KINDS)}")
            if not isinstance(work.get("authors"), list):
                self.fail(key, "work needs `authors` as a list")
            if not work.get("title"):
                self.fail(key, "work needs a `title`")
            if not work.get("checked"):
                self.fail(key, 'work needs `checked` (where and when the data were checked, or "no")')

    def check_entries(self):
        for name, entry in self.entries.items():
            if name.endswith("::*"):
                if not any(f.startswith(name[:-1]) for f in self.functions):
                    self.fail(name, "no public function of this type in src/; remove the entry")
            elif name not in self.functions:
                self.fail(name, "no public function of this name in src/; remove or rename the entry")
            kind = entry.get("kind")
            if kind not in KINDS:
                self.fail(name, f"`kind` must be one of {sorted(KINDS)}")
                continue
            if kind == "same-as":
                if entry.get("of") not in self.functions and entry.get("of") not in self.entries:
                    self.fail(name, "same-as entry needs `of` = the plain function")
                if entry.get("refs"):
                    self.fail(name, "a same-as entry has no refs; delete them")
                continue
            method = entry.get("method")
            if not method:
                self.fail(name, 'write `method = "docs/methods/<module>.md#<heading>"`')
            elif self.headings(method) is not True:
                self.fail(name, f"heading missing: write a section for {method}")
            for ref in entry.get("refs", []):
                work, read = ref.get("work"), ref.get("read")
                if work not in self.works:
                    self.fail(name, f"ref names no work: add [{work}] to works.toml")
                    continue
                if read not in READS:
                    self.fail(name, f"ref to {work}: `read` must be direct, via or none")
                    continue
                if ref.get("role") not in ROLES:
                    self.fail(name, f"ref to {work}: `role` must be one of {sorted(ROLES)}")
                if read == "via" and ref.get("via") not in self.works:
                    self.fail(name, f"ref to {work}: `via` must name the work that was read")
                if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
                    self.fail(name, f"ref to {work}: write the locator, or set read = \"none\"")
                if read == "direct" and self.works[work].get("checked", "no") == "no":
                    self.fail(name, f"ref to {work}: read is direct but the register says checked = \"no\"")
            if kind in ("published", "textbook") and not entry.get("refs"):
                self.fail(name, f"kind {kind} needs at least one ref")

    def check_gaps(self):
        gaps, first = self.gap_list(), self.first_gaps()
        for name in sorted(self.functions):
            key, entry = self.entry_of(name)
            done = self.complete(name)
            if entry is None and name not in gaps:
                self.fail(name, f"no entry: add it to functions.toml, or add `{name}<TAB>reason` to docs/missing-citations.txt")
            elif entry is not None and not done and name not in gaps:
                self.fail(name, "not complete: write its source and method, or add it to docs/missing-citations.txt")
        for name in gaps:
            if name not in self.functions:
                self.fail(name, "gap name does not exist in src/; remove the line")
            elif self.complete(name):
                self.fail(name, "complete, but in docs/missing-citations.txt; remove the line")
            if name not in first:
                self.fail(name, "gap name is not in docs/bibliography/first-gaps.txt; the list only gets shorter")

    def check_spec(self):
        spec = self.root / "spec"
        if not spec.is_dir():
            return
        for path in sorted(spec.rglob("*.md")):
            for number, line in enumerate(path.read_text().splitlines(), 1):
                match = re.search(r"\bwork:\s*`?([\w-]+)`?", line)
                if not match:
                    continue
                where = f"{path.relative_to(self.root).as_posix()}:{number}"
                work = self.works.get(match.group(1))
                if work is None:
                    self.fail(where, f"spec citation names no work: add [{match.group(1)}] to works.toml")
                    continue
                read = re.search(r"\bread:\s*`?(direct|via|none)\b", line)
                if read and READ_RANK[read.group(1)] > (0 if work.get("checked", "no") == "no" else 2):
                    self.fail(where, f"read is {read.group(1)} but the register says checked = \"{work.get('checked')}\"")

    def check_written(self):
        for rel, text in self.generated().items():
            path = self.root / rel
            if not path.is_file() or path.read_text() != text:
                self.fail(rel, "differs from what --write gives; run python3 -I tools/bibliography.py --write")

    # ---- generated text -------------------------------------------------------------------------------------
    def counts(self):
        total = len(self.functions)
        done = sum(1 for n in self.functions if self.complete(n))
        return total, done

    def work_label(self, key):
        work = self.works[key]
        who = ", ".join(work.get("authors", [])) or "no author named"
        year = f" ({work['year']})" if "year" in work else ""
        return f"{who}{year}, {work['title']}"

    def lines_for(self, name):
        key, entry = self.entry_of(name)
        gaps = self.gap_list()
        out = []
        if entry is None:
            return [f"Source gap: {gaps.get(name) or 'no entry yet'}."]
        out.append(f"Kind: {entry['kind']}.")
        if entry["kind"] == "same-as":
            out.append(f"Same method as `{entry['of']}`.")
        if entry.get("method"):
            out.append(f"Method: {entry['method']}")
        for ref in entry.get("refs", []):
            text = f"{self.work_label(ref['work'])}; {ref['locator']}; {READ_WORDS[ref['read']]}"
            if ref["read"] == "via":
                text += f" ({self.work_label(ref['via'])})"
            out.append(f"{text}; role: {ref['role']}.")
        if name in gaps:
            out.append(f"Source gap: {gaps[name]}.")
        if entry.get("note"):
            out.append(f"Note: {entry['note']}")
        return out

    def rust_files(self):
        """New text of each src file with the `# References` blocks."""
        by_file = {}
        for name, (rel, _) in self.functions.items():
            by_file.setdefault(rel, []).append(name)
        result = {}
        for rel, names in by_file.items():
            lines = (self.root / rel).read_text().split("\n")
            lines = strip_blocks(lines)
            current = None
            order = []
            for index, line in enumerate(lines):
                if line.startswith("}"):
                    current = None
                    continue
                match = IMPL.match(line)
                if match:
                    current = None if match.group("tr") else match.group("ty")
                    continue
                match = PUBFN.match(line)
                if match:
                    if match.group("ind") == "":
                        order.append((index, match.group("name"), ""))
                    elif current and match.group("ind") == "    ":
                        order.append((index, f"{current}::{match.group('name')}", "    "))
            for index, name, indent in reversed(order):
                if self.entry_of(name)[1] is None:
                    continue
                at = index
                while at > 0 and lines[at - 1].strip().startswith("#["):
                    at -= 1
                block = [f"{indent}///", f"{indent}/// # References", f"{indent}/// {BEGIN}"]
                block.append(f"{indent}/// ```text")
                block += [f"{indent}/// {l}" for l in self.lines_for(name)]
                block.append(f"{indent}/// ```")
                block.append(f"{indent}/// {END}")
                lines[at:at] = block
            result[rel] = "\n".join(lines)
        return result

    def bib(self):
        out = []
        for key in sorted(self.works):
            work = self.works[key]
            entry_type = {"paper": "article", "book": "book", "report": "techreport"}.get(work["kind"], "misc")
            fields = [("author", " and ".join(work["authors"]) or None), ("title", work["title"]),
                      ("year", work.get("year")), ("journal" if entry_type == "article" else "howpublished",
                                                    work.get("container")),
                      ("volume", work.get("volume")), ("number", work.get("issue")), ("pages", work.get("pages")),
                      ("publisher", work.get("publisher")), ("edition", work.get("edition")),
                      ("doi", work.get("doi")), ("url", work.get("url")), ("note", f"checked: {work['checked']}")]
            out.append(f"@{entry_type}{{{key},")
            out += [f"  {k} = {{{v}}}," for k, v in fields if v not in (None, "")]
            out.append("}\n")
        return "\n".join(out)

    def page(self):
        total, done = self.counts()
        users = {key: [] for key in self.works}
        for name in sorted(self.functions):
            _, entry = self.entry_of(name)
            for ref in (entry or {}).get("refs", []):
                users[ref["work"]].append((name, ref))
        out = ["# Bibliography", "",
               f"{done} of {total} public functions have a complete source and method. The others are in "
               "`docs/missing-citations.txt`.", ""]
        for key in sorted(self.works):
            work = self.works[key]
            out += [f"## {key}", "", f"{self.work_label(key)} ({work['kind']}).", "",
                    f"Checked: {work['checked']}.", ""]
            for field in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
                if field in work:
                    out.append(f"- {field}: {work[field]}")
            out += ["", "Used by:"]
            for name, ref in users[key]:
                out.append(f"- `{name}`: {ref['locator']}; {READ_WORDS[ref['read']]}; role: {ref['role']}")
            if not users[key]:
                out.append("- no function")
            out.append("")
        out += ["## Functions with a gap", ""]
        gaps = self.gap_list()
        for name in sorted(gaps):
            out.append(f"- `{name}`: {gaps[name]}")
        return "\n".join(out) + "\n"

    def readme(self):
        path = self.root / "README.md"
        if not path.is_file():
            return None
        total, done = self.counts()
        line = (f"Sources: {done} of {total} public functions show a complete source and method; the others are "
                "listed as gaps. See [the bibliography](docs/pages/bibliography.md).")
        block = [BEGIN, line, END]
        lines = path.read_text().split("\n")
        if BEGIN in lines and END in lines:
            a, b = lines.index(BEGIN), lines.index(END)
            lines[a:b + 1] = block
        else:
            at = next((i for i, l in enumerate(lines) if l.startswith("Licensed under")), len(lines))
            lines[at:at] = block + [""]
        return "\n".join(lines)

    def functions_page(self):
        path = self.root / "docs/pages/functions.md"
        if not path.is_file():
            return None
        lines = [l for l in path.read_text().split("\n") if not l.endswith(SRC_TAG)]
        sections, current = [], None
        for index, line in enumerate(lines):
            if line.startswith("#"):
                if current:
                    sections.append(current)
                current = [index, line, index]
            elif current and line.strip():
                current[2] = index
        if current:
            sections.append(current)
        for start, head, last in reversed(sections):
            names = re.findall(r"`([^`]+)`", head) if head.startswith("###") else []
            parts = []
            for name in [n for n in names if n in self.functions]:
                _, entry = self.entry_of(name)
                if name in self.gap_list():
                    parts.append(f"`{name}` is a source gap: {self.gap_list()[name]}")
                elif entry is None:
                    parts.append(f"`{name}` is a source gap")
                else:
                    parts.append(f"`{name}`: {entry['kind']}" + (f", {entry['method']}" if entry.get("method") else ""))
            if parts:
                lines.insert(last + 1, "Sources: " + "; ".join(parts) + f". {SRC_TAG}")
        return "\n".join(lines)

    def generated(self):
        out = {"docs/bibliography/works.bib": self.bib(), "docs/pages/bibliography.md": self.page()}
        for rel, text in self.rust_files().items():
            out[rel] = text
        for rel, text in (("README.md", self.readme()), ("docs/pages/functions.md", self.functions_page())):
            if text is not None:
                out[rel] = text
        return out


def strip_blocks(lines):
    """Remove the generated `# References` blocks."""
    out, skip = [], False
    for line in lines:
        if line.strip().endswith(BEGIN) and line.lstrip().startswith("///"):
            skip = True
            while out and out[-1].strip() in ("///", "/// # References"):
                out.pop()
            continue
        if skip:
            if line.strip().endswith(END):
                skip = False
            continue
        out.append(line)
    return out


def main(argv):
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    reg = Register(root)
    if "--gaps" in argv:
        for name in sorted(reg.functions):
            if reg.entry_of(name)[1] is None:
                print(f"{name}\tno entry yet")
        return 0
    if "--write" in argv:
        reg.check_works()
        reg.check_entries()
        if reg.errors:
            for error in reg.errors:
                print("bibliography FAIL: " + error)
            return 1
        for rel, text in reg.generated().items():
            path = root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.is_file() or path.read_text() != text:
                path.write_text(text)
        print("bibliography: written")
        return 0
    if "--check" in argv:
        reg.check_works()
        reg.check_entries()
        reg.check_gaps()
        reg.check_spec()
        if not reg.errors:
            reg.check_written()
        if reg.errors:
            for error in reg.errors:
                print("bibliography FAIL: " + error)
            return 1
        total, done = reg.counts()
        print(f"bibliography ok: {done} of {total} public functions complete")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
