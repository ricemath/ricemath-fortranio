"""Coverage test: every public Rust function has a Python function with type hints and docstring."""

from __future__ import annotations

import inspect
import re
import unittest
from pathlib import Path
from typing import get_type_hints

import pyrmathfortranio as fio

REPO_ROOT = Path(__file__).resolve().parents[2]
SRC_DIR = REPO_ROOT / "src"
PUB_FN_RE = re.compile(r"^pub fn ([A-Za-z_][A-Za-z0-9_]*)\b")


def rust_public_functions() -> list[str]:
    names: list[str] = []
    for rs_file in sorted(SRC_DIR.rglob("*.rs")):
        for line in rs_file.read_text(encoding="utf-8").splitlines():
            m = PUB_FN_RE.match(line)
            if m:
                names.append(m.group(1))
    return sorted(set(names))


class TestCoverage(unittest.TestCase):
    def test_every_rust_public_function_is_wrapped_with_hints_and_docstring(self) -> None:
        names = rust_public_functions()
        self.assertGreaterEqual(len(names), 27)
        for name in names:
            with self.subTest(function=name):
                self.assertTrue(
                    hasattr(fio, name),
                    f"Rust public function {name!r} is missing from pyrmathfortranio",
                )
                fn = getattr(fio, name)
                self.assertTrue(callable(fn), f"{name!r} is not callable")
                doc = inspect.getdoc(fn) or ""
                self.assertGreaterEqual(len(doc), 20, f"{name!r} is missing a docstring")
                self.assertIn("Example:", doc, f"{name!r} docstring has no Example section")
                sig = inspect.signature(fn)
                hints = get_type_hints(fn)
                self.assertIn("return", hints, f"{name!r} is missing a return type hint")
                for param in sig.parameters:
                    self.assertIn(
                        param,
                        hints,
                        f"{name!r} parameter {param!r} is missing a type hint",
                    )


if __name__ == "__main__":
    unittest.main()
