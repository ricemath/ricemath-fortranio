"""Command-line entry point: ``python -m pyrmathfortranio compare old new``."""

from __future__ import annotations

import argparse
import sys
from collections.abc import Sequence

from ._high import compare_files
from ._lib import FortranioError


def main(argv: Sequence[str] | None = None) -> int:
    """Run the pyrmathfortranio command-line interface."""
    parser = argparse.ArgumentParser(
        prog="python -m pyrmathfortranio",
        description="Fortran I/O utilities backed by ricemath-fortranio.",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    cmp_p = sub.add_parser("compare", help="Compare two text files by their numbers.")
    cmp_p.add_argument("old", help="Reference (old) output file.")
    cmp_p.add_argument("new", help="Candidate (new) output file.")
    cmp_p.add_argument("--abs", dest="abs_tol", type=float, default=0.0, help="Absolute tolerance.")
    cmp_p.add_argument("--rel", dest="rel_tol", type=float, default=0.0, help="Relative tolerance.")
    cmp_p.add_argument(
        "--printed-digits",
        action="store_true",
        help="Agree to one unit in the last printed decimal place.",
    )
    cmp_p.add_argument(
        "--nan-equal",
        action="store_true",
        help="Treat NaN as equal to NaN.",
    )
    cmp_p.add_argument(
        "--exact-blanks",
        action="store_true",
        help="Do not collapse runs of spaces when comparing non-numeric text.",
    )

    args = parser.parse_args(list(argv) if argv is not None else None)
    if args.command == "compare":
        try:
            report = compare_files(
                args.old,
                args.new,
                rel=args.rel_tol,
                abs=args.abs_tol,
                printed_digits=args.printed_digits,
                nan_equal=args.nan_equal,
                exact_blanks=args.exact_blanks,
            )
        except (OSError, FortranioError) as exc:
            print(f"error: {exc}", file=sys.stderr)
            return 2
        if report.text:
            print(report.text, end="" if report.text.endswith("\n") else "\n")
        return 0 if report.ok else 1
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
