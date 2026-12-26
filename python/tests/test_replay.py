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

    def test_listin_fixture(self) -> None:
        lines = [
            ln for ln in (DATA_DIR / "listin.out").read_text(encoding="utf-8").splitlines() if ln
        ]
        self.assertGreater(len(lines), 400)

        def parse_spec_values(spec: str) -> list[object]:
            out_vals: list[object] = []
            for item in spec.split(";"):
                k, x = item.split(":", 1)
                if k == "R8":
                    out_vals.append(from_bits64(x))
                elif k == "R4":
                    out_vals.append(from_bits32(x))
                elif k in ("I4", "I8"):
                    out_vals.append(int(x))
                elif k == "L":
                    out_vals.append(x == "T")
                elif k == "A":
                    out_vals.append(x)
                elif k == "C8":
                    a, b = x.split(":", 1)
                    out_vals.append(complex(from_bits64(a), from_bits64(b)))
                elif k == "C4":
                    a, b = x.split(":", 1)
                    out_vals.append(complex(from_bits32(a), from_bits32(b)))
                else:
                    self.fail(f"unknown listin spec {item}")
            return out_vals

        def same_val(a: object, b: object, is_f32: bool = False) -> bool:
            if isinstance(a, float) and isinstance(b, float):
                if math.isnan(a) and math.isnan(b):
                    return True
                return (bits32(a) == bits32(b)) if is_f32 else (bits64(a) == bits64(b))
            if isinstance(a, complex) and isinstance(b, complex):
                return same_val(a.real, b.real, is_f32) and same_val(a.imag, b.imag, is_f32)
            return a == b

        kind_specs = {
            "R8": ["r8", "r8", "r8"],
            "R8D": ["r8", "r8", "r8"],
            "R4": ["r4", "r4", "r4"],
            "I4": ["i4", "i4", "i4"],
            "L": ["l", "l", "l"],
            "A": ["a8", "a8", "a8"],
            "C8": ["c8", "c8"],
            "C4": ["c4", "c4"],
        }
        for line in lines:
            inp, kind, status, vals = line.split("|", 3)
            text = "\n".join(f"{r:<40}" for r in inp.split("~"))
            kinds = kind_specs[kind]
            if kind in ("R8", "R8D", "R4"):
                out_buf: list[object] = [-99.0, -99.0, -99.0]
            elif kind == "I4":
                out_buf = [-99, -99, -99]
            elif kind == "L":
                out_buf = [False, True, False]
            elif kind == "A":
                out_buf = ["########", "########", "########"]
            else:
                out_buf = [complex(-99.0, -99.0), complex(-99.0, -99.0)]

            if kind == "A":
                padded = f"{vals:<32}"
                want: list[object] = [padded[i * 11 + 2 : i * 11 + 10] for i in range(3)]
            else:
                want = parse_spec_values(vals.replace("#", ";"))

            ok_got = True
            try:
                fio.read_list_with(text, kinds, out=out_buf, decimal_comma=(kind == "R8D"))
            except fio.FortranioError:
                ok_got = False

            self.assertEqual(ok_got, status == "OK", f"{inp} {kind}")
            if ok_got:
                is_f32 = kind in ("R4", "C4")
                for g, w in zip(out_buf, want, strict=True):
                    self.assertTrue(same_val(g, w, is_f32), f"{inp} {kind}: want {want} got {out_buf}")

    def test_compare_and_capture_fixtures(self) -> None:
        # Compare fixture contains NaN: equal with nan_equal=True, unequal with nan_equal=False.
        cmp_text = (DATA_DIR / "compare.out").read_text(encoding="utf-8")
        self.assertTrue(fio.compare_text(cmp_text, cmp_text, nan_equal=True).ok)
        self.assertFalse(fio.compare_text(cmp_text, cmp_text, nan_equal=False).ok)

        # Capture fixture: decode FILE A and FILE B from hex and replay each.
        cap_files: dict[str, bytearray] = {}
        current: str | None = None
        for ln in (DATA_DIR / "capture.out").read_text(encoding="utf-8").splitlines():
            if ln.startswith("FILE "):
                current = ln.split()[1]
                cap_files[current] = bytearray()
            elif current is not None and ln.strip():
                cap_files[current].extend(bytes.fromhex(ln.strip()))
        self.assertIn("A", cap_files)
        self.assertIn("B", cap_files)
        for name, raw in cap_files.items():
            rep = fio.replay(bytes(raw), abs_tol=1e-12, rel_tol=1e-12)
            self.assertTrue(rep.ok, f"capture FILE {name}: {rep.text}")

        sample = fio.encode_header() + fio.encode_call({"name": "F", "number": 1, "args": []})
        self.assertTrue(fio.replay(sample, abs_tol=1e-12, rel_tol=1e-12).ok)
        self.assertEqual(fio.extract(sample, [1]), sample)


if __name__ == "__main__":
    unittest.main()
