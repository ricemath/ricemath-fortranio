"""Concurrency test: call pyrmathfortranio from 4 threads simultaneously."""

from __future__ import annotations

import threading
import unittest

import pyrmathfortranio as fio


class TestThreads(unittest.TestCase):
    def test_four_threads_concurrent_calls(self) -> None:
        errors: list[BaseException] = []
        barrier = threading.Barrier(4)

        def worker(tid: int) -> None:
            try:
                barrier.wait()
                for i in range(100):
                    val = fio.parse_real_free(f"{tid + 1}.{i}D-2")
                    self.assertAlmostEqual(val, float(f"{tid + 1}.{i}e-2"), places=12)

                    recs = fio.write_formatted("(I4,F8.2)", [tid * 100 + i, val], ["i4", "r8"])
                    got = fio.read_formatted("(I4,F8.2)", recs, ["i4", "r8"])
                    self.assertEqual(got[0], tid * 100 + i)

                    lw = fio.write_list([tid, i, True], 0, ["i4", "i4", "l"])
                    lr = fio.read_list("\n".join(lw), ["i4", "i4", "l"])
                    self.assertEqual(lr, [tid, i, True])

                    blob = fio.write_records([f"t{tid}-{i}".encode()], marker=4, endian="little")
                    self.assertEqual(
                        list(fio.iter_records(blob, marker=4, endian="little")),
                        [f"t{tid}-{i}".encode()],
                    )

                    rep = fio.compare_text(f"v = {val:.6f}\n", f"v = {val:.6f}\n", abs_tol=1e-9)
                    self.assertTrue(rep.ok)

                    if i % 10 == 0:
                        with self.assertRaises(fio.FortranioError) as ctx:
                            fio.parse_real_free("bad")
                        self.assertEqual(ctx.exception.name, "text")
            except BaseException as exc:  # pragma: no cover
                errors.append(exc)

        threads = [threading.Thread(target=worker, args=(t,)) for t in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()

        self.assertEqual(errors, [])


if __name__ == "__main__":
    unittest.main()
