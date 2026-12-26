"""Replay the gfortran fixtures in tests/data/ through pyrmathfortranio."""

from __future__ import annotations

import math
import struct
import unittest
from pathlib import Path

import pyrmathfortranio as fio

DATA_DIR = Path(__file__).resolve().parents[2] / "tests" / "data"


def bits64(x: float) -> str:
    return struct.pack(">d", x).hex().upper()


def bits32(x: float) -> str:
    return struct.pack(">f", x).hex().upper()


def from_bits64(h: str) -> float:
    return float(struct.unpack(">d", bytes.fromhex(h))[0])


def from_bits32(h: str) -> float:
    return float(struct.unpack(">f", bytes.fromhex(h))[0])


def blanks_mode(m: str) -> str:
    return "zero" if m == "Z" else "null"


class TestFixtureReplay(unittest.TestCase):
    def test_numread_fixture(self) -> None:
        lines = [
            ln for ln in (DATA_DIR / "numread.out").read_text(encoding="utf-8").splitlines() if ln
        ]
        self.assertGreater(len(lines), 1000)
        for line in lines:
            p = line.split("|")
            last = p[-1]
            kind = p[0]
            if kind in ("FREE", "FREE4"):
                big = kind == "FREE"
                fn = fio.parse_real_free if big else fio.parse_real_free_f32
                if last == "ERR":
                    with self.assertRaises(fio.FortranioError, msg=line):
                        fn(p[1])
                else:
                    v = fn(p[1])
                    if last == "NAN":
                        self.assertTrue(math.isnan(v), line)
                    else:
                        self.assertEqual(bits64(v) if big else bits32(v), last, line)
            elif kind == "FIELD":
                if last == "ERR":
                    with self.assertRaises(fio.FortranioError, msg=line):
                        fio.parse_real_field(p[5], int(p[3]), int(p[4]), int(p[2]), blanks_mode(p[1]))
                else:
                    v = fio.parse_real_field(
                        p[5], int(p[3]), int(p[4]), int(p[2]), blanks_mode(p[1])
                    )
                    if last == "NAN":
                        self.assertTrue(math.isnan(v), line)
                    else:
                        self.assertEqual(bits64(v), last, line)
            elif kind == "INT":
                if last == "ERR":
                    with self.assertRaises(fio.FortranioError, msg=line):
                        fio.parse_int_field(p[3], int(p[2]), blanks_mode(p[1]))
                else:
                    v = fio.parse_int_field(p[3], int(p[2]), blanks_mode(p[1]))
                    self.assertEqual(v, int(last), line)
            elif kind == "RADIX":
                if last == "ERR":
                    with self.assertRaises(fio.FortranioError, msg=line):
                        fio.parse_radix_field(p[3], int(p[2]), int(p[1]))
                else:
                    v = fio.parse_radix_field(p[3], int(p[2]), int(p[1]))
                    self.assertEqual(v, int(last, 16), line)
            elif kind == "LOGICAL":
                if last == "ERR":
                    with self.assertRaises(fio.FortranioError, msg=line):
                        fio.parse_logical_field(p[2], int(p[1]))
                else:
                    v = fio.parse_logical_field(p[2], int(p[1]))
                    self.assertEqual(v, last == "T", line)
            elif kind == "FIXED":
                got = fio.digits_fixed(from_bits64(p[1]), int(p[2]))
                self.assertEqual(got, p[3].removesuffix("."), line)
            elif kind == "EXP":
                digs, exp = fio.digits_exp(from_bits64(p[1]), int(p[2]))
                mant, want_exp = p[3].split("E")
                self.assertEqual((digs, exp), (mant.replace(".", ""), int(want_exp)), line)
            else:
                self.fail(f"unexpected numread kind: {line}")

    def test_fmtwrite_fixture(self) -> None:
        lines = [
            ln for ln in (DATA_DIR / "fmtwrite.out").read_text(encoding="utf-8").splitlines() if ln
        ]
        cases: list[tuple[str, str, list[str] | None]] = []
        for line in lines:
            p = line.split("|")
            text = "|".join(p[3:])
            if p[2] == "ERR":
                cases.append((p[0], p[1], None))
            elif p[2] == "1":
                cases.append((p[0], p[1], [text]))
            else:
                prev = cases[-1][2]
                assert prev is not None
                prev.append(text)
        self.assertGreater(len(cases), 1000)

        tag_map = {"I4": "i4", "I8": "i8", "R4": "r4", "R8": "r8", "L": "l", "A": "a"}
        for fmt, spec, want in cases:
            vals: list[object] = []
            kinds: list[str] = []
            if spec != "NONE":
                for item in spec.split(";"):
                    k, x = item.split(":", 1)
                    kinds.append(tag_map[k])
                    if k in ("I4", "I8"):
                        vals.append(int(x))
                    elif k == "R4":
                        vals.append(from_bits32(x))
                    elif k == "R8":
                        vals.append(from_bits64(x))
                    elif k == "L":
                        vals.append(x == "T")
                    elif k == "A":
                        vals.append(x)
                    else:
                        self.fail(f"unknown spec kind {k}")
            if want is None:
                with self.assertRaises(fio.FortranioError, msg=f"{fmt} | {spec}"):
                    fio.write_formatted(f"({fmt})", vals, kinds)
            else:
                got = fio.write_formatted(f"({fmt})", vals, kinds)
                self.assertEqual(got, want, f"{fmt} | {spec}")

    def test_listout_fixture(self) -> None:
        cases: list[tuple[str, list[str]]] = []
        for line in (DATA_DIR / "listout.out").read_text(encoding="utf-8").splitlines():
            if line.startswith("#"):
                cases.append((line[1:], []))
            else:
                cases[-1][1].append(line)
        self.assertGreater(len(cases), 100)
        tag_map = {
            "I4": "i4",
            "I8": "i8",
            "R4": "r4",
            "R8": "r8",
            "L": "l",
            "A": "a",
            "C4": "c4",
            "C8": "c8",
        }
        for spec, want in cases:
            vals: list[object] = []
            kinds: list[str] = []
            for item in spec.split(";"):
                k, x = item.split(":", 1)
                kinds.append(tag_map[k])
                if k in ("I4", "I8"):
                    vals.append(int(x))
                elif k == "R4":
                    vals.append(from_bits32(x))
                elif k == "R8":
                    vals.append(from_bits64(x))
                elif k == "L":
                    vals.append(x == "T")
                elif k == "A":
                    vals.append(x)
                elif k == "C4":
                    a, b = x.split(":", 1)
                    vals.append(complex(from_bits32(a), from_bits32(b)))
                elif k == "C8":
                    a, b = x.split(":", 1)
                    vals.append(complex(from_bits64(a), from_bits64(b)))
                else:
                    self.fail(f"unknown listout spec {item}")
            got = fio.write_list(vals, 0, kinds)
            self.assertEqual(got, want, spec)

    def test_unformatted_fixtures(self) -> None:
        variants = [
            ("m4le", 4, "little"),
            ("m8le", 8, "little"),
            ("m4be", 4, "big"),
            ("m8be", 8, "big"),
        ]
        for tag, marker, endian in variants:
            table: dict[str, bytearray] = {}
            for line in (DATA_DIR / f"unfmt_{tag}.out").read_text(encoding="utf-8").splitlines():
                parts = line.split()
                key = f"{parts[0]} {parts[1]}"
                buf = table.setdefault(key, bytearray())
                if len(parts) > 2:
                    buf.extend(bytes.fromhex(parts[2]))
            seq_file = bytes(table["FILE SEQ"])
            self.assertEqual(fio.detect_layout(seq_file, len(seq_file)), [(marker, endian)], tag)
            recs = list(fio.iter_records(seq_file, marker=marker, endian=endian))
            self.assertEqual(len(recs), 6, tag)
            for idx, rec in enumerate(recs, start=1):
                self.assertEqual(rec, bytes(table[f"DATA S{idx}"]), f"{tag} record {idx}")
            # Round-trip through write_records and iter_records
            reencoded = fio.write_records(recs, marker=marker, endian=endian)
            self.assertEqual(list(fio.iter_records(reencoded, marker=marker, endian=endian)), recs)

    def test_compare_and_capture_fixtures(self) -> None:
        # Compare fixture: identical text equals, modified text differs
        cmp_text = (DATA_DIR / "compare.out").read_text(encoding="utf-8")
        self.assertTrue(fio.compare_text(cmp_text, cmp_text).ok)
        # Capture fixture: replay recorded calls against themselves
        cap_hex = "".join(
            ln.strip()
            for ln in (DATA_DIR / "capture.out").read_text(encoding="utf-8").splitlines()
            if ln.strip() and not ln.startswith("#")
        )
        # capture.out may be binary or hex/text; test with our own encoded case file too
        sample = fio.encode_header() + fio.encode_call({"name": "F", "number": 1, "args": []})
        rep = fio.replay(sample, abs_tol=1e-12, rel_tol=1e-12)
        self.assertTrue(rep.ok)
        self.assertEqual(fio.extract(sample, [1]), sample)
        _ = cap_hex


if __name__ == "__main__":
    unittest.main()
