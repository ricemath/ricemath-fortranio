"""Tests for error hierarchy and structured fields (kind, name, reason, position)."""

from __future__ import annotations

import unittest

import pyrmathfortranio as fio


class TestErrors(unittest.TestCase):
    def test_invalid_inputs_have_kind_name_and_reason(self) -> None:
        cases = [
            (lambda: fio.parse_real_free("abc"), "invalid_input", "text"),
            (lambda: fio.parse_real_field("1.0", -1, 0), "invalid_input", "w"),
            (lambda: fio.parse_real_field("1.0", 3, 0, blanks="bad"), "invalid_input", "blanks"),
            (lambda: fio.parse_logical_field("xyz", 3), "invalid_input", "text"),
            (lambda: fio.parse_radix_field("ZZ", 2, 16), "invalid_input", "text"),
            (lambda: fio.read_formatted("(I5", ["1"], ["i4"]), "invalid_input", "text"),
            (lambda: fio.read_formatted("(I5)", ["1"], ["x9"]), "invalid_input", "kinds"),
            (lambda: fio.write_formatted("(I5)", ["not-int"], ["i4"]), "invalid_input", "values"),
            (lambda: fio.Records(b"", marker=3, endian="little"), "invalid_input", "marker"),
            (lambda: fio.Records(b"", marker=4, endian="middle"), "invalid_input", "endian"),
            (lambda: fio.compare_arrays([1.0, 2.0], [1.0, 2.0], [3]), "invalid_input", "shape"),
            (lambda: fio.replay(b"not-a-case-file"), "invalid_input", "cases"),
            (lambda: fio.parse_layout("i3"), "invalid_input", "text"),
        ]
        for call, want_kind, want_name in cases:
            with self.subTest(kind=want_kind, name=want_name):
                with self.assertRaises(fio.FortranioError) as ctx:
                    call()
                err = ctx.exception
                self.assertIsInstance(err, ValueError)
                self.assertEqual(err.kind, want_kind)
                self.assertEqual(err.name, want_name)
                self.assertTrue(isinstance(err.reason, str) and len(err.reason) > 0)
                self.assertIsInstance(err.position, int)

    def test_overflow_is_both_value_error_and_overflow_error(self) -> None:
        with self.assertRaises(fio.FortranioOverflowError) as ctx:
            fio.parse_int_field("99999999999999999999999", 23)
        err = ctx.exception
        self.assertIsInstance(err, ValueError)
        self.assertIsInstance(err, OverflowError)
        self.assertEqual(err.kind, "overflow")
        self.assertEqual(err.name, "text")
        self.assertTrue(len(err.reason) > 0)

        with self.assertRaises(OverflowError):
            fio.write_formatted("(I12)", [2**40], ["i4"])


if __name__ == "__main__":
    unittest.main()
