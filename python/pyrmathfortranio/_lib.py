"""Low-level ctypes binding to libricemath_fortranio_capi."""

from __future__ import annotations

import ctypes
import ctypes.util
import os
import sys
import threading
from collections.abc import Callable
from pathlib import Path

# Status codes from capi/include/ricemath_fortranio.h
RM_FORTRANIO_OK = 0
RM_FORTRANIO_INVALID_INPUT = 1
RM_FORTRANIO_LENGTH = 2
RM_FORTRANIO_OVERFLOW = 3
RM_FORTRANIO_NULL_POINTER = 4
RM_FORTRANIO_INTERNAL = 5

# Value kind codes from capi/include/ricemath_fortranio.h
RM_FORTRANIO_KIND_INT4 = 0
RM_FORTRANIO_KIND_INT8 = 1
RM_FORTRANIO_KIND_REAL4 = 2
RM_FORTRANIO_KIND_REAL8 = 3
RM_FORTRANIO_KIND_COMPLEX4 = 4
RM_FORTRANIO_KIND_COMPLEX8 = 5
RM_FORTRANIO_KIND_LOGICAL = 6
RM_FORTRANIO_KIND_TEXT = 7

_STATUS_KINDS: dict[int, str] = {
    RM_FORTRANIO_INVALID_INPUT: "invalid_input",
    RM_FORTRANIO_LENGTH: "length",
    RM_FORTRANIO_OVERFLOW: "overflow",
    RM_FORTRANIO_NULL_POINTER: "null_pointer",
    RM_FORTRANIO_INTERNAL: "internal",
}


class FortranioError(ValueError):
    """Error raised when ricemath-fortranio rejects an input or argument.

    Attributes:
        kind: Short machine-readable error kind (e.g. ``"invalid_input"``, ``"overflow"``).
        name: Name of the offending argument (e.g. ``"text"``, ``"w"``, ``"records"``).
        reason: Human-readable explanation of why the call failed.
        position: Byte offset in the input where the error occurred (0 if not applicable).
    """

    kind: str
    name: str
    reason: str
    position: int

    def __init__(self, kind: str, name: str, reason: str, position: int = 0) -> None:
        self.kind = kind
        self.name = name
        self.reason = reason
        self.position = position
        msg = f"{kind} ({name}): {reason}" if name else f"{kind}: {reason}"
        super().__init__(msg)


class FortranioOverflowError(FortranioError, OverflowError):
    """Error raised when a value does not fit in its target numeric type."""


class CDetail(ctypes.Structure):
    """Mirror of ``rm_fortranio_detail``."""

    _fields_ = [
        ("kind", ctypes.c_int32),
        ("position", ctypes.c_uint64),
        ("arg", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    ]


class CValue(ctypes.Structure):
    """Mirror of ``rm_fortranio_value``."""

    _fields_ = [
        ("kind", ctypes.c_int32),
        ("i", ctypes.c_int64),
        ("re", ctypes.c_double),
        ("im", ctypes.c_double),
        ("text", ctypes.c_char_p),
        ("text_len", ctypes.c_size_t),
    ]


class CCompareOptions(ctypes.Structure):
    """Mirror of ``rm_fortranio_compare_options``."""

    _fields_ = [
        ("abs_tol", ctypes.c_double),
        ("rel_tol", ctypes.c_double),
        ("printed_digits", ctypes.c_int32),
        ("nan_equal", ctypes.c_int32),
        ("exact_blanks", ctypes.c_int32),
    ]


def _lib_filenames() -> list[str]:
    if sys.platform == "darwin":
        return ["libricemath_fortranio_capi.dylib"]
    if sys.platform == "win32":
        return ["ricemath_fortranio_capi.dll", "libricemath_fortranio_capi.dll"]
    return ["libricemath_fortranio_capi.so"]


def _find_library_path() -> str:
    env_path = os.environ.get("RICEMATH_FORTRANIO_LIB")
    if env_path:
        return env_path

    names = _lib_filenames()
    pkg_dir = Path(__file__).resolve().parent
    candidates: list[Path] = []

    # 1. Packaged inside the wheel next to this module
    for name in names:
        candidates.append(pkg_dir / name)

    # 2. CARGO_TARGET_DIR if set
    cargo_target = os.environ.get("CARGO_TARGET_DIR")
    if cargo_target:
        tdir = Path(cargo_target)
        for profile in ("release", "debug"):
            for name in names:
                candidates.append(tdir / profile / name)

    # 3. Repository target/ directory (python/pyrmathfortranio/_lib.py -> repo root)
    repo_root = pkg_dir.parent.parent
    for profile in ("release", "debug"):
        for name in names:
            candidates.append(repo_root / "target" / profile / name)

    for path in candidates:
        if path.is_file():
            return str(path)

    found = ctypes.util.find_library("ricemath_fortranio_capi")
    if found:
        return found

    raise OSError(
        "Could not locate libricemath_fortranio_capi shared library. "
        "Build it with `cargo build -p ricemath-fortranio-capi` or set RICEMATH_FORTRANIO_LIB."
    )


def _configure_lib(lib: ctypes.CDLL) -> ctypes.CDLL:
    c_i32 = ctypes.c_int32
    c_u32 = ctypes.c_uint32
    c_i64 = ctypes.c_int64
    c_u64 = ctypes.c_uint64
    c_f32 = ctypes.c_float
    c_f64 = ctypes.c_double
    c_sz = ctypes.c_size_t
    c_vp = ctypes.c_void_p
    c_cp = ctypes.c_char_p
    c_u8p = ctypes.POINTER(ctypes.c_uint8)
    c_szp = ctypes.POINTER(c_sz)
    c_i32p = ctypes.POINTER(c_i32)
    c_i64p = ctypes.POINTER(c_i64)
    c_u64p = ctypes.POINTER(c_u64)
    c_f32p = ctypes.POINTER(c_f32)
    c_f64p = ctypes.POINTER(c_f64)
    c_detp = ctypes.POINTER(CDetail)
    c_valp = ctypes.POINTER(CValue)
    c_optp = ctypes.POINTER(CCompareOptions)

    sigs: dict[str, tuple[list[object], object]] = {
        "rm_fortranio_parse_real_free": ([c_cp, c_sz, c_f64p, c_detp], c_i32),
        "rm_fortranio_parse_real_free_f32": ([c_cp, c_sz, c_f32p, c_detp], c_i32),
        "rm_fortranio_parse_real_field": (
            [c_cp, c_sz, c_sz, c_sz, c_i32, c_i32, c_f64p, c_detp],
            c_i32,
        ),
        "rm_fortranio_parse_real_field_f32": (
            [c_cp, c_sz, c_sz, c_sz, c_i32, c_i32, c_f32p, c_detp],
            c_i32,
        ),
        "rm_fortranio_parse_int_field": ([c_cp, c_sz, c_sz, c_i32, c_i64p, c_detp], c_i32),
        "rm_fortranio_parse_radix_field": (
            [c_cp, c_sz, c_sz, c_u32, c_i32, c_u64p, c_detp],
            c_i32,
        ),
        "rm_fortranio_parse_logical_field": ([c_cp, c_sz, c_sz, c_i32p, c_detp], c_i32),
        "rm_fortranio_digits_fixed": ([c_f64, c_sz, c_vp, c_sz, c_szp, c_detp], c_i32),
        "rm_fortranio_digits_exp": ([c_f64, c_sz, c_vp, c_sz, c_szp, c_i32p, c_detp], c_i32),
        "rm_fortranio_expand_tabs": ([c_cp, c_sz, c_vp, c_sz, c_szp, c_detp], c_i32),
        "rm_fortranio_trim": ([c_cp, c_sz, c_vp, c_sz, c_szp, c_detp], c_i32),
        "rm_fortranio_format_parse": ([c_cp, c_sz, ctypes.POINTER(c_vp), c_detp], c_i32),
        "rm_fortranio_format_free": ([c_vp], None),
        "rm_fortranio_format_read": ([c_vp, c_cp, c_sz, c_valp, c_sz, c_detp], c_i32),
        "rm_fortranio_format_write": ([c_vp, c_valp, c_sz, c_vp, c_sz, c_szp, c_detp], c_i32),
        "rm_fortranio_list_read": ([c_cp, c_sz, c_i32, c_valp, c_sz, c_u8p, c_detp], c_i32),
        "rm_fortranio_list_write": ([c_valp, c_sz, c_sz, c_vp, c_sz, c_szp, c_detp], c_i32),
        "rm_fortranio_records_new": (
            [c_u8p, c_sz, c_i32, c_i32, ctypes.POINTER(c_vp), c_detp],
            c_i32,
        ),
        "rm_fortranio_records_free": ([c_vp], None),
        "rm_fortranio_records_next": ([c_vp, c_u8p, c_sz, c_szp, c_i32p, c_detp], c_i32),
        "rm_fortranio_writer_new": ([c_i32, c_i32, ctypes.POINTER(c_vp), c_detp], c_i32),
        "rm_fortranio_writer_free": ([c_vp], None),
        "rm_fortranio_writer_write": ([c_vp, c_u8p, c_sz, c_detp], c_i32),
        "rm_fortranio_writer_bytes": ([c_vp, c_u8p, c_sz, c_szp, c_detp], c_i32),
        "rm_fortranio_compare_text": (
            [c_cp, c_sz, c_cp, c_sz, c_optp, c_vp, c_sz, c_szp, c_i32p, c_detp],
            c_i32,
        ),
        "rm_fortranio_compare_arrays": (
            [c_f64p, c_f64p, c_sz, c_szp, c_sz, c_optp, c_vp, c_sz, c_szp, c_i32p, c_detp],
            c_i32,
        ),
        "rm_fortranio_compare_arrays_f32": (
            [c_f32p, c_f32p, c_sz, c_szp, c_sz, c_optp, c_vp, c_sz, c_szp, c_i32p, c_detp],
            c_i32,
        ),
        "rm_fortranio_replay_report": (
            [c_u8p, c_sz, c_f64, c_f64, c_vp, c_sz, c_szp, c_i32p, c_detp],
            c_i32,
        ),
    }

    for fn_name, (argtypes, restype) in sigs.items():
        fn = getattr(lib, fn_name)
        fn.argtypes = argtypes
        fn.restype = restype
    return lib


_LIB_LOCK = threading.Lock()
_LIB: ctypes.CDLL | None = None


def get_lib() -> ctypes.CDLL:
    """Load and cache the C shared library in a thread-safe way."""
    global _LIB
    if _LIB is None:
        with _LIB_LOCK:
            if _LIB is None:
                _LIB = _configure_lib(ctypes.CDLL(_find_library_path()))
    return _LIB


def raise_for_status(status: int, detail: CDetail, default_name: str = "") -> None:
    """Raise ``FortranioError`` (or ``FortranioOverflowError``) if status != OK."""
    if status == RM_FORTRANIO_OK:
        return
    kind = _STATUS_KINDS.get(status, "internal")
    arg = detail.arg.decode("utf-8", errors="replace") or default_name
    reason = detail.reason.decode("utf-8", errors="replace") or f"error status {status}"
    pos = int(detail.position)
    if status == RM_FORTRANIO_OVERFLOW:
        raise FortranioOverflowError(kind=kind, name=arg, reason=reason, position=pos)
    raise FortranioError(kind=kind, name=arg, reason=reason, position=pos)


def call_text_buffer(
    fn: Callable[[ctypes.c_void_p, int, ctypes.c_size_t, CDetail], int],
    initial_cap: int = 256,
    default_name: str = "",
) -> str:
    """Call a C function writing a NUL-terminated UTF-8 string into a buffer."""
    cap = initial_cap
    buf = ctypes.create_string_buffer(cap)
    needed = ctypes.c_size_t(0)
    detail = CDetail()
    status = fn(ctypes.cast(buf, ctypes.c_void_p), cap, needed, detail)
    if status == RM_FORTRANIO_LENGTH and needed.value > cap:
        cap = needed.value
        buf = ctypes.create_string_buffer(cap)
        detail = CDetail()
        status = fn(ctypes.cast(buf, ctypes.c_void_p), cap, needed, detail)
    raise_for_status(status, detail, default_name)
    n = needed.value - 1 if needed.value > 0 else 0
    return buf.raw[:n].decode("utf-8")


def call_bytes_buffer(
    fn: Callable[[ctypes.POINTER(ctypes.c_uint8), int, ctypes.c_size_t, CDetail], int],
    initial_cap: int = 256,
    default_name: str = "",
) -> bytes:
    """Call a C function writing raw bytes (no NUL terminator) into a buffer."""
    cap = initial_cap
    buf = (ctypes.c_uint8 * cap)()
    needed = ctypes.c_size_t(0)
    detail = CDetail()
    status = fn(buf, cap, needed, detail)
    if status == RM_FORTRANIO_LENGTH and needed.value > cap:
        cap = needed.value
        buf = (ctypes.c_uint8 * cap)()
        detail = CDetail()
        status = fn(buf, cap, needed, detail)
    raise_for_status(status, detail, default_name)
    return bytes(buf[: needed.value])
