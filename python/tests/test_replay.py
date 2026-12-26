"""Replay the gfortran fixtures in tests/data/ through pyrmathfortranio."""

from __future__ import annotations

import math
import struct
import unittest
from collections.abc import Callable
from pathlib import Path

import pyrmathfortranio as fio

DATA_DIR = Path(__file__).resolve().parents[2] / "tests" / "data"

_TAG_MAP: dict[str, str] = {
    "I4": "i4",
    "I8": "i8",
    "R4": "r4",
    "R8": "r8",
    "L": "l",
    "A": "a",
    "C4": "c4",
    "C8": "c8",
}


def bits64(x: float) -> str:
    return struct.pack(">d", x).hex().upper()


def bits32(x: float) -> str:
    return struct.pack(">f", x).hex().upper()


def from_bits64(h: str) -> float:
    return float(struct.unpack(">d", bytes.fromhex(h))[0])


def from_bits32(h: str) -> float:
    return float(struct.unpack(">f", bytes.fromhex(h))[0])


_SPEC_DECODERS: dict[str, Callable[[str], object]] = {
    "I4": int,
    "I8": int,
    "R4": from_bits32,
    "R8": from_bits64,
    "L": lambda x: x == "T",
    "A": lambda x: x,
    "C4": lambda x: complex(*map(from_bits32, x.split(":", 1))),
    "C8": lambda x: complex(*map(from_bits64, x.split(":", 1))),
}


def _decode_spec(spec: str) -> tuple[list[object], list[str]]:
    vals: list[object] = []
    kinds: list[str] = []
    for item in spec.split(";"):
        k, x = item.split(":", 1)
        kinds.append(_TAG_MAP[k])
        vals.append(_SPEC_DECODERS[k](x))
    return vals, kinds


def _same_val(a: object, b: object, is_f32: bool = False) -> bool:
    if isinstance(a, float) and isinstance(b, float):
        if math.isnan(a) and math.isnan(b):
            return True
        return (bits32(a) == bits32(b)) if is_f32 else (bits64(a) == bits64(b))
    if isinstance(a, complex) and isinstance(b, complex):
        return _same_val(a.real, b.real, is_f32) and _same_val(a.imag, b.imag, is_f32)
    return a == b


def blanks_mode(m: str) -> str:
    return "zero" if m == "Z" else "null"


class TestFixtureReplay(unittest.TestCase):
    def _assert_real_line(
        self, fn: Callable[..., float], args: tuple[object, ...], last: str, big: bool, line: str
    ) -> None:
        if last == "ERR":
            with self.assertRaises(fio.FortranioError, msg=line):
                fn(*args)
            return
        v = fn(*args)
        if last == "NAN":
            self.assertTrue(math.isnan(v), line)
        else:
            self.assertEqual(bits64(v) if big else bits32(v), last, line)

    def _assert_scalar_line(
        self,
        fn: Callable[..., object],
        args: tuple[object, ...],
        want: object,
        last: str,
        line: str,
    ) -> None:
        if last == "ERR":
            with self.assertRaises(fio.FortranioError, msg=line):
                fn(*args)
        else:
            self.assertEqual(fn(*args), want, line)

    def test_numread_fixture(self) -> None:
        lines = [
            ln for ln in (DATA_DIR / "numread.out").read_text(encoding="utf-8").splitlines() if ln
        ]
        self.assertGreater(len(lines), 1000)
        for line in lines:
            p = line.split("|")
            kind, last = p[0], p[-1]
            if kind in ("FREE", "FREE4"):
                big = kind == "FREE"
                fn = fio.parse_real_free if big else fio.parse_real_free_f32
                self._assert_real_line(fn, (p[1],), last, big, line)
            elif kind == "FIELD":
                self._assert_real_line(
                    fio.parse_real_field,
                    (p[5], int(p[3]), int(p[4]), int(p[2]), blanks_mode(p[1])),
                    last,
                    True,
                    line,
                )
            elif kind == "INT":
                self._assert_scalar_line(
                    fio.parse_int_field,
                    (p[3], int(p[2]), blanks_mode(p[1])),
                    None if last == "ERR" else int(last),
                    last,
                    line,
                )
            elif kind == "RADIX":
                self._assert_scalar_line(
                    fio.parse_radix_field,
                    (p[3], int(p[2]), int(p[1])),
                    None if last == "ERR" else int(last, 16),
                    last,
                    line,
                )
            elif kind == "LOGICAL":
                self._assert_scalar_line(
                    fio.parse_logical_field,
                    (p[2], int(p[1])),
                    last == "T",
                    last,
                    line,
                )
            elif kind == "FIXED":
                self.assertEqual(
                    fio.digits_fixed(from_bits64(p[1]), int(p[2])), p[3].removesuffix("."), line
                )
            elif kind == "EXP":
                mant, want_exp = p[3].split("E")
                self.assertEqual(
                    fio.digits_exp(from_bits64(p[1]), int(p[2])),
                    (mant.replace(".", ""), int(want_exp)),
                    line,
                )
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

        for fmt, spec, want in cases:
            vals, kinds = ([], []) if spec == "NONE" else _decode_spec(spec)
            if want is None:
                with self.assertRaises(fio.FortranioError, msg=f"{fmt} | {spec}"):
                    fio.write_formatted(f"({fmt})", vals, kinds)
            else:
                self.assertEqual(fio.write_formatted(f"({fmt})", vals, kinds), want, f"{fmt} | {spec}")

    def test_listout_fixture(self) -> None:
        cases: list[tuple[str, list[str]]] = []
        for line in (DATA_DIR / "listout.out").read_text(encoding="utf-8").splitlines():
            if line.startswith("#"):
                cases.append((line[1:], []))
            else:
                cases[-1][1].append(line)
        self.assertGreater(len(cases), 100)
        for spec, want in cases:
            vals, kinds = _decode_spec(spec)
            self.assertEqual(fio.write_list(vals, 0, kinds), want, spec)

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

        kind_specs: dict[str, tuple[list[str], list[object]]] = {
            "R8": (["r8", "r8", "r8"], [-99.0, -99.0, -99.0]),
            "R8D": (["r8", "r8", "r8"], [-99.0, -99.0, -99.0]),
            "R4": (["r4", "r4", "r4"], [-99.0, -99.0, -99.0]),
            "I4": (["i4", "i4", "i4"], [-99, -99, -99]),
            "L": (["l", "l", "l"], [False, True, False]),
            "A": (["a8", "a8", "a8"], ["########", "########", "########"]),
            "C8": (["c8", "c8"], [complex(-99.0, -99.0), complex(-99.0, -99.0)]),
            "C4": (["c4", "c4"], [complex(-99.0, -99.0), complex(-99.0, -99.0)]),
        }
        for line in lines:
            inp, kind, status, vals = line.split("|", 3)
            text = "\n".join(f"{r:<40}" for r in inp.split("~"))
            kinds, init_buf = kind_specs[kind]
            out_buf = list(init_buf)
            if kind == "A":
                padded = f"{vals:<32}"
                want: list[object] = [padded[i * 11 + 2 : i * 11 + 10] for i in range(3)]
            else:
                want, _ = _decode_spec(vals.replace("#", ";"))

            ok_got = True
            try:
                fio.read_list_with(text, kinds, out=out_buf, decimal_comma=(kind == "R8D"))
            except fio.FortranioError:
                ok_got = False

            self.assertEqual(ok_got, status == "OK", f"{inp} {kind}")
            if ok_got:
                is_f32 = kind in ("R4", "C4")
                for g, w in zip(out_buf, want, strict=True):
                    self.assertTrue(_same_val(g, w, is_f32), f"{inp} {kind}: want {want} got {out_buf}")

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
