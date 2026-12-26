"""Tests for high-level API: read_unformatted, Namelist, compare_files, CLI, and README example."""

from __future__ import annotations

import contextlib
import io
import re
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import pyrmathfortranio as fio
from pyrmathfortranio.__main__ import main as cli_main

REPO_ROOT = Path(__file__).resolve().parents[2]
DATA_DIR = REPO_ROOT / "tests" / "data"


class TestHighLevel(unittest.TestCase):
    def test_read_unformatted_autodetect_subrecords_and_numpy(self) -> None:
        # Load the gfortran m4be fixture (which has subrecords and big-endian 4-byte markers)
        table: dict[str, bytearray] = {}
        for line in (DATA_DIR / "unfmt_m4be.out").read_text(encoding="utf-8").splitlines():
            parts = line.split()
            key = f"{parts[0]} {parts[1]}"
            buf = table.setdefault(key, bytearray())
            if len(parts) > 2:
                buf.extend(bytes.fromhex(parts[2]))
        seq_bytes = bytes(table["FILE SEQ"])

        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "seq.bin"
            p.write_bytes(seq_bytes)
            recs = list(fio.read_unformatted(p))
            self.assertEqual(len(recs), 6)
            self.assertEqual(recs[0], bytes(table["DATA S1"]))

            # Test 8-byte marker file with float64 array & optional NumPy decoding
            arr_bytes = struct.pack(">3d", 1.5, -2.25, 3.75)
            p8 = Path(tmp) / "arr8be.bin"
            p8.write_bytes(fio.write_records([arr_bytes], marker=8, endian="big"))
            raw_recs = list(fio.read_unformatted(p8))
            self.assertEqual(raw_recs, [arr_bytes])

            try:
                import numpy as np
            except ImportError:
                np = None
            if np is not None:
                np_recs = list(fio.read_unformatted(p8, dtype="f8"))
                self.assertEqual(len(np_recs), 1)
                self.assertEqual(list(np_recs[0]), [1.5, -2.25, 3.75])

    def test_namelist_dict_like_and_roundtrip(self) -> None:
        src = """
        ! Comment before group
        &CONTROL
          nstep = 100,
          dt = 2.5D-3, ! inline comment
          weights = 3*0.25,
          label = 'run ''A''',
          z = (1.0, -2.0),
          verbose = .TRUE.,
        /
        """
        nml = fio.Namelist.parse(src)
        self.assertEqual(nml.name, "control")
        self.assertEqual(nml["NSTEP"], 100)
        self.assertAlmostEqual(nml["dt"], 0.0025)
        self.assertEqual(nml["weights"], [0.25, 0.25, 0.25])
        self.assertEqual(nml["label"], "run 'A'")
        self.assertEqual(nml["z"], complex(1.0, -2.0))
        self.assertIs(nml["verbose"], True)
        self.assertIn("nstep", nml)
        self.assertEqual(len(nml), 6)

        nml["extra"] = 7
        del nml["verbose"]
        again = fio.Namelist.parse(nml.to_fortran())
        self.assertEqual(again["extra"], 7)
        self.assertEqual(again["label"], "run 'A'")
        self.assertNotIn("verbose", again)

    def test_compare_files_and_cli(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            a = Path(tmp) / "old.txt"
            b = Path(tmp) / "new.txt"
            a.write_text("alpha = 1.00000\nbeta = 2.00000\n", encoding="utf-8")
            b.write_text("alpha = 1.00001\nbeta = 2.00000\n", encoding="utf-8")

            rep_ok = fio.compare_files(a, b, rel=1e-4, abs=1e-4)
            self.assertTrue(rep_ok.ok)
            self.assertTrue(bool(rep_ok))
            self.assertIsInstance(str(rep_ok), str)

            rep_bad = fio.compare_files(a, b, rel=1e-9, abs=1e-9)
            self.assertFalse(rep_bad.ok)
            self.assertIn("1.00000", str(rep_bad))

            # In-process CLI check
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                rc_ok = cli_main(["compare", str(a), str(b), "--abs", "1e-4"])
            self.assertEqual(rc_ok, 0)

            buf2 = io.StringIO()
            with contextlib.redirect_stdout(buf2):
                rc_bad = cli_main(["compare", str(a), str(b)])
            self.assertEqual(rc_bad, 1)
            self.assertTrue(len(buf2.getvalue()) > 0)

            # Subprocess `python -m pyrmathfortranio compare old new`
            proc = subprocess.run(
                [sys.executable, "-m", "pyrmathfortranio", "compare", str(a), str(b), "--abs", "1e-4"],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, proc.stderr)

    def test_readme_example_matches_output(self) -> None:
        readme = (REPO_ROOT / "python" / "README.md").read_text(encoding="utf-8")
        m_code = re.search(r"```python\n(.*?)```", readme, re.DOTALL)
        m_out = re.search(r"Output:\n\n```text\n(.*?)```", readme, re.DOTALL)
        self.assertIsNotNone(m_code)
        self.assertIsNotNone(m_out)
        assert m_code is not None and m_out is not None
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            exec(m_code.group(1), {})  # noqa: S102
        self.assertEqual(buf.getvalue(), m_out.group(1))


if __name__ == "__main__":
    unittest.main()
