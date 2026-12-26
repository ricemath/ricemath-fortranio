#!/usr/bin/env python3
"""Makes docs/validation-report.json from the gfortran fixtures in tests/data.

Use: python3 -I tools/validation_report.py --write   (write the file)
     python3 -I tools/validation_report.py --check   (fail when the file differs)

The report has no date and no machine name, so a second run gives the same bytes.
Each fixture case is compared exactly by the tests (bit patterns for numbers, whole text for output). The gate runs
those tests before it runs this check, so the largest error of a case that passes is 0. The report records that rule in
`error_rule`; a function with a failing case never reaches the report.
"""
import json
import os
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
DATA = os.path.join(ROOT, "tests", "data")
OUT = os.path.join(ROOT, "docs", "validation-report.json")

NUMREAD = {
    "FREE": "number::parse_real_free", "FREE4": "number::parse_real_free_f32",
    "FIELD": "number::parse_real_field", "INT": "number::parse_int_field",
    "LOGICAL": "number::parse_logical_field", "RADIX": "number::parse_radix_field",
    "FIXED": "number::digits_fixed", "EXP": "number::digits_exp",
}


def lines(name):
    with open(os.path.join(DATA, name), encoding="utf-8", errors="replace", newline="") as handle:
        return handle.read().split("\n")[:-1]


def build():
    counts = {}

    def add(function, fixture, n):
        entry = counts.setdefault(function, {"fixtures": set(), "cases": 0})
        entry["fixtures"].add(fixture)
        entry["cases"] += n

    for line in lines("numread.out"):
        add(NUMREAD[line.split("|")[0]], "numread.out", 1)
    add("format::write::write_formatted", "fmtwrite.out", len(lines("fmtwrite.out")))
    add("list::read_list", "listin.out", len(lines("listin.out")))
    add("list::write_list", "listout.out", sum(1 for l in lines("listout.out") if l.startswith("#")))
    for layout in ("m4be", "m4le", "m8be", "m8le"):
        name = f"unfmt_{layout}.out"
        add("unformatted::RecordReader", name, sum(1 for l in lines(name) if l.startswith("DATA ")))
        add("unformatted::detect_layout", name, sum(1 for l in lines(name) if l.startswith("FILE ")))
    add("compare::compare_text", "compare.out", len(lines("compare.out")))
    add("capture::replay", "capture.out", sum(1 for l in lines("capture.out") if l.startswith("FILE ")))
    rows = [
        {"function": f, "fixtures": sorted(counts[f]["fixtures"]), "cases": counts[f]["cases"], "largest_error": 0}
        for f in sorted(counts)
    ]
    with open(os.path.join(DATA, "VERSION"), encoding="utf-8") as handle:
        version = handle.read().strip()
    report = {
        "reference": "gfortran " + version,
        "error_rule": "exact: bit patterns for numbers, whole text for output; a case that differs fails the tests",
        "total_cases": sum(r["cases"] for r in rows),
        "functions": rows,
    }
    return json.dumps(report, indent=2) + "\n"


def main():
    text = build()
    if sys.argv[1:] == ["--write"]:
        with open(OUT, "w", encoding="utf-8") as handle:
            handle.write(text)
        print("validation report written")
    elif sys.argv[1:] == ["--check"]:
        try:
            with open(OUT, encoding="utf-8") as handle:
                have = handle.read()
        except OSError:
            sys.exit("validation report: docs/validation-report.json is missing")
        if have != text:
            sys.exit("validation report: docs/validation-report.json is out of date; run tools/validation_report.py --write")
        print("validation report: up to date")
    else:
        sys.exit("use: validation_report.py --write | --check")


main()
