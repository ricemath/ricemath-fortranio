"""The built wheel holds the C library, and a fresh process finds it without a variable."""

from __future__ import annotations

import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

PY_DIR = Path(__file__).resolve().parent.parent
REPO_DIR = PY_DIR.parent
LIB_NAMES = (
    "libricemath_fortranio_capi.so",
    "libricemath_fortranio_capi.dylib",
    "ricemath_fortranio_capi.dll",
)


def _find_built_library() -> Path | None:
    env = os.environ.get("RICEMATH_FORTRANIO_LIB")
    if env and Path(env).is_file():
        return Path(env)
    for name in LIB_NAMES:
        candidate = REPO_DIR / "target" / "debug" / name
        if candidate.is_file():
            return candidate
    return None


class WheelHoldsLibraryTest(unittest.TestCase):
    def test_wheel_has_library_and_loader_finds_it(self) -> None:
        if importlib.util.find_spec("setuptools") is None:
            print("wheel test: setuptools is not installed; skipped")
            return
        lib = _find_built_library()
        if lib is None:
            print("wheel test: C library not built; skipped")
            return

        work = Path(tempfile.mkdtemp(prefix="fio-wheel-"))
        try:
            src = work / "python"
            shutil.copytree(
                PY_DIR,
                src,
                ignore=shutil.ignore_patterns("__pycache__", "*.pyc", "tests", "_lib"),
            )
            lib_dir = src / "pyrmathfortranio" / "_lib"
            lib_dir.mkdir(parents=True)
            shutil.copy2(lib, lib_dir / lib.name)

            out = work / "dist"
            build = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "pip",
                    "wheel",
                    "--no-build-isolation",
                    "--no-deps",
                    "--no-index",
                    "-w",
                    str(out),
                    str(src),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(build.returncode, 0, build.stdout + build.stderr)
            wheels = sorted(out.glob("*.whl"))
            self.assertEqual(len(wheels), 1, wheels)

            with zipfile.ZipFile(wheels[0]) as zf:
                names = zf.namelist()
                self.assertIn(
                    f"pyrmathfortranio/_lib/{lib.name}",
                    names,
                    "the wheel has no C library",
                )
                unpack = work / "unpacked"
                unpack.mkdir()
                zf.extractall(unpack)

            env = {
                k: v
                for k, v in os.environ.items()
                if k not in ("RICEMATH_FORTRANIO_LIB", "CARGO_TARGET_DIR", "PYTHONPATH")
            }
            code = (
                "import pyrmathfortranio as f\n"
                "print(f.expand_tabs('a\\tb') == 'a' + ' ' * 7 + 'b')\n"
            )
            run = subprocess.run(
                [sys.executable, "-c", code],
                cwd=unpack,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(run.returncode, 0, run.stderr)
            self.assertEqual(run.stdout.strip(), "True")
        finally:
            shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    unittest.main()
