"""The package holds assistant.json, equal to docs/assistant/functions.json."""

from __future__ import annotations

import importlib.resources
import json
import unittest
from pathlib import Path

import pyrmathfortranio as fio

SOURCE = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


class AssistantTest(unittest.TestCase):
    """Tests of the copy of the description file in the package."""

    def test_package_file_equals_docs(self) -> None:
        """The packaged file has the bytes of the file in docs/assistant/."""
        packaged = importlib.resources.files("pyrmathfortranio").joinpath("assistant.json")
        assert packaged.read_bytes() == SOURCE.read_bytes()

    def test_entries_are_public_functions(self) -> None:
        """Each entry names a function of the package."""
        packaged = importlib.resources.files("pyrmathfortranio").joinpath("assistant.json")
        data = json.loads(packaged.read_text(encoding="utf-8"))
        for entry in data["functions"]:
            assert callable(getattr(fio, entry["function"])), entry["function"]


if __name__ == "__main__":
    unittest.main()
