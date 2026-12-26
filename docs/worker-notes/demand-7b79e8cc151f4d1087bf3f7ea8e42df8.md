# Worker Notes: FORTRANIO-PYTHON-PACKAGE post-check fixes

Plan:
1. Read `python/tests/test_replay.py`, `python/pyrmathfortranio/_core.py`, `README.md`, and `PLAN.md`.
2. Fix the two author post-check findings in `python/tests/test_replay.py`:
   - Reduce cognitive complexity of `test_numread_fixture` (currently > 50, cut well below budget by extracting clean helper functions).
   - Replace `list(init_buf)` with `init_buf.copy()` (FURB123).
   - Check for any duplicate of `parse_real_free_f32` and ensure reuse.
3. Run `tools/gate.sh` (and ruff/mypy/complexipy/refurb if installed locally) and verify `GATE GREEN`.
4. Commit all changes cleanly.

- Refactored `test_numread_fixture` in `python/tests/test_replay.py` into small per-kind handler methods dispatched via a dict, and replaced `list(init_buf)` with `init_buf.copy()`.
- Running `refurb`, `ruff`, and Python unit tests next.
- `refurb python/`, `ruff check python/`, and all 14 Python unit tests passed in 1.737s.
- Running `./tools/gate.sh` now.
- `./tools/gate.sh` exited 0 with `GATE GREEN`.
- Final commit prepared with `python/tests/test_replay.py` and worker notes.
