"""Core Python wrappers for ricemath-fortranio functions and handles."""

from __future__ import annotations

import contextlib
import ctypes
import struct
from collections.abc import Iterator, Sequence
from dataclasses import dataclass
from typing import Any, TypeVar

from ._lib import (
    RM_FORTRANIO_KIND_COMPLEX4,
    RM_FORTRANIO_KIND_COMPLEX8,
    RM_FORTRANIO_KIND_INT4,
    RM_FORTRANIO_KIND_INT8,
    RM_FORTRANIO_KIND_LOGICAL,
    RM_FORTRANIO_KIND_REAL4,
    RM_FORTRANIO_KIND_REAL8,
    RM_FORTRANIO_KIND_TEXT,
    RM_FORTRANIO_LENGTH,
    CCompareOptions,
    CDetail,
    CValue,
    FortranioError,
    FortranioOverflowError,
    call_bytes_buffer,
    call_text_buffer,
    get_lib,
    raise_for_status,
)

FortranValue = int | float | complex | bool | str
_HandleT = TypeVar("_HandleT")

_MAX_LAYOUT_ITEMS = 1024
_MAX_REPEAT = 1_000_000
_RMCASE_TAG = b"CALL"
_MAX_NAME = 256


@dataclass(frozen=True)
class CompareReport:
    """Result of a numeric comparison or replay.

    Attributes:
        ok: ``True`` when the compared inputs agree within the given tolerances.
        text: Human-readable report describing any differences and their locations.
    """

    ok: bool
    text: str

    @property
    def equal(self) -> bool:
        """Alias for ``ok`` matching the Rust ``Report::equal`` field."""
        return self.ok

    def __bool__(self) -> bool:
        return self.ok

    def __str__(self) -> str:
        return self.text


def _encode_text(text: str | bytes, name: str) -> bytes:
    if isinstance(text, bytes):
        return text
    if isinstance(text, str):
        return text.encode("utf-8")
    raise FortranioError("invalid_input", name, f"expected str or bytes, got {type(text).__name__}")


def _check_nonneg_int(val: int, name: str) -> int:
    if isinstance(val, bool) or not isinstance(val, int) or val < 0:
        raise FortranioError("invalid_input", name, f"{name} must be a non-negative integer")
    return val


def _blanks_flag(blanks: str) -> int:
    if blanks in ("null", "BN", "bn"):
        return 0
    if blanks in ("zero", "BZ", "bz"):
        return 1
    raise FortranioError("invalid_input", "blanks", "blanks must be 'null' or 'zero'")


def _endian_flag(endian: str) -> int:
    if endian in ("little", "<"):
        return 0
    if endian in ("big", ">"):
        return 1
    raise FortranioError("invalid_input", "endian", "endian must be 'little' or 'big'")


def _parse_kind(spec: str, index: int) -> tuple[int, int]:
    """Parse a kind specifier such as ``'i4'``, ``'r8'``, ``'c8'``, ``'l'``, ``'a'``, ``'a8'``."""
    if not isinstance(spec, str) or not spec:
        raise FortranioError("invalid_input", "kinds", f"invalid kind at index {index}")
    low = spec.lower()
    mapping = {
        "i4": RM_FORTRANIO_KIND_INT4,
        "i8": RM_FORTRANIO_KIND_INT8,
        "r4": RM_FORTRANIO_KIND_REAL4,
        "r8": RM_FORTRANIO_KIND_REAL8,
        "c4": RM_FORTRANIO_KIND_COMPLEX4,
        "c8": RM_FORTRANIO_KIND_COMPLEX8,
        "l": RM_FORTRANIO_KIND_LOGICAL,
    }
    if low in mapping:
        return mapping[low], 0
    if low == "a":
        return RM_FORTRANIO_KIND_TEXT, 0
    if low.startswith("a") and low[1:].isdigit():
        return RM_FORTRANIO_KIND_TEXT, int(low[1:])
    raise FortranioError("invalid_input", "kinds", f"unknown kind {spec!r} at index {index}")


def _infer_kind(val: Any, index: int) -> str:
    if isinstance(val, bool):
        return "l"
    if isinstance(val, int):
        if -2147483648 <= val <= 2147483647:
            return "i4"
        return "i8"
    if isinstance(val, float):
        return "r8"
    if isinstance(val, complex):
        return "c8"
    if isinstance(val, str):
        return "a"
    raise FortranioError(
        "invalid_input",
        "values",
        f"unsupported value type {type(val).__name__} at index {index}",
    )


def _pack_values(
    values: Sequence[Any],
    kinds: Sequence[str] | None,
) -> tuple[ctypes.Array[CValue], list[Any]]:
    n = len(values)
    if kinds is not None and len(kinds) != n:
        raise FortranioError("length", "kinds", "kinds and values must have the same length")
    arr = (CValue * n)()
    keepalive: list[Any] = []
    for idx, val in enumerate(values):
        kspec = kinds[idx] if kinds is not None else _infer_kind(val, idx)
        code, _ = _parse_kind(kspec, idx)
        cv = arr[idx]
        cv.kind = code
        if code in (RM_FORTRANIO_KIND_INT4, RM_FORTRANIO_KIND_INT8):
            if isinstance(val, bool) or not isinstance(val, int):
                raise FortranioError("invalid_input", "values", f"expected int at index {idx}")
            if code == RM_FORTRANIO_KIND_INT4 and not (-2147483648 <= val <= 2147483647):
                raise FortranioOverflowError("overflow", "values", f"int4 out of range at {idx}")
            if not (-9223372036854775808 <= val <= 9223372036854775807):
                raise FortranioOverflowError("overflow", "values", f"int8 out of range at {idx}")
            cv.i = val
        elif code in (RM_FORTRANIO_KIND_REAL4, RM_FORTRANIO_KIND_REAL8):
            if isinstance(val, bool) or not isinstance(val, (int, float)):
                raise FortranioError("invalid_input", "values", f"expected float at index {idx}")
            cv.re = float(val)
        elif code in (RM_FORTRANIO_KIND_COMPLEX4, RM_FORTRANIO_KIND_COMPLEX8):
            if isinstance(val, complex):
                cv.re = val.real
                cv.im = val.imag
            elif isinstance(val, (tuple, list)) and len(val) == 2:
                cv.re = float(val[0])
                cv.im = float(val[1])
            else:
                raise FortranioError("invalid_input", "values", f"expected complex at index {idx}")
        elif code == RM_FORTRANIO_KIND_LOGICAL:
            if not isinstance(val, bool):
                raise FortranioError("invalid_input", "values", f"expected bool at index {idx}")
            cv.i = 1 if val else 0
        else:
            if not isinstance(val, str):
                raise FortranioError("invalid_input", "values", f"expected str at index {idx}")
            raw = val.encode("utf-8")
            if raw:
                buf = ctypes.create_string_buffer(raw, len(raw))
                keepalive.append(buf)
                cv.text = ctypes.addressof(buf)
                cv.text_len = len(raw)
            else:
                cv.text = None
                cv.text_len = 0
    return arr, keepalive


def _prepare_read_values(
    kinds: Sequence[str],
) -> tuple[ctypes.Array[CValue], list[tuple[int, ctypes.Array[ctypes.c_char] | None]]]:
    n = len(kinds)
    arr = (CValue * n)()
    meta: list[tuple[int, ctypes.Array[ctypes.c_char] | None]] = []
    for idx, kspec in enumerate(kinds):
        code, width = _parse_kind(kspec, idx)
        arr[idx].kind = code
        if code == RM_FORTRANIO_KIND_TEXT:
            if width > 0:
                buf = ctypes.create_string_buffer(width)
                arr[idx].text = ctypes.addressof(buf)
                arr[idx].text_len = width
                meta.append((code, buf))
            else:
                arr[idx].text = None
                arr[idx].text_len = 0
                meta.append((code, None))
        else:
            meta.append((code, None))
    return arr, meta


def _unpack_read_values(
    arr: ctypes.Array[CValue],
    meta: list[tuple[int, ctypes.Array[ctypes.c_char] | None]],
) -> list[FortranValue]:
    out: list[FortranValue] = []
    for idx, (code, buf) in enumerate(meta):
        cv = arr[idx]
        if code in (RM_FORTRANIO_KIND_INT4, RM_FORTRANIO_KIND_INT8):
            out.append(int(cv.i))
        elif code in (RM_FORTRANIO_KIND_REAL4, RM_FORTRANIO_KIND_REAL8):
            out.append(float(cv.re))
        elif code in (RM_FORTRANIO_KIND_COMPLEX4, RM_FORTRANIO_KIND_COMPLEX8):
            out.append(complex(cv.re, cv.im))
        elif code == RM_FORTRANIO_KIND_LOGICAL:
            out.append(bool(cv.i))
        else:
            if buf is None:
                out.append("")
            else:
                out.append(buf.raw[: cv.text_len].decode("utf-8"))
    return out


# ---- text helpers ----


def trim(text: str) -> str:
    """Return ``text`` without trailing ASCII spaces, as Fortran ``TRIM`` does.

    Units: characters (dimensionless text).

    Example:
        >>> trim("AB  ")
        'AB'
    """
    raw = _encode_text(text, "text")
    lib = get_lib()
    return call_text_buffer(
        lambda out, cap, needed, detail: lib.rm_fortranio_trim(
            raw, len(raw), out, cap, ctypes.byref(needed), ctypes.byref(detail)
        ),
        initial_cap=max(64, len(raw) + 1),
        default_name="text",
    )


def expand_tabs(line: str) -> str:
    """Replace each tab in ``line`` with spaces to the next 8-column tab stop.

    Units: columns (8 characters per tab stop).

    Example:
        >>> expand_tabs("a\\tb")
        'a       b'
    """
    raw = _encode_text(line, "line")
    lib = get_lib()
    return call_text_buffer(
        lambda out, cap, needed, detail: lib.rm_fortranio_expand_tabs(
            raw, len(raw), out, cap, ctypes.byref(needed), ctypes.byref(detail)
        ),
        initial_cap=max(64, len(raw) * 2 + 1),
        default_name="line",
    )


def fixed_columns(line: str, widths: Sequence[int], tabs: bool = False) -> list[str]:
    """Split a card image ``line`` into fixed-width character fields.

    Units: characters (columns).

    Example:
        >>> fixed_columns("  12  3.5abc", [4, 2, 3], tabs=False)
        ['  12', '  ', '3.5']
    """
    if not isinstance(line, str):
        raise FortranioError("invalid_input", "line", "line must be a str")
    text = expand_tabs(line) if tabs else line
    out: list[str] = []
    pos = 0
    for idx, w in enumerate(widths):
        width = _check_nonneg_int(w, f"widths[{idx}]")
        out.append(text[pos : pos + width])
        pos += width
    return out


# ---- number readers and digit formatters ----


def parse_real_free(text: str) -> float:
    """Read a real number in Fortran list-directed form (IEEE 754 binary64).

    Units: dimensionless real number.

    Example:
        >>> parse_real_free("1.5D-3")
        0.0015
    """
    raw = _encode_text(text, "text")
    lib = get_lib()
    out = ctypes.c_double(0.0)
    detail = CDetail()
    status = lib.rm_fortranio_parse_real_free(
        raw, len(raw), ctypes.byref(out), ctypes.byref(detail)
    )
    raise_for_status(status, detail, "text")
    return float(out.value)


def parse_real_free_f32(text: str) -> float:
    """Read a real number in Fortran list-directed form, rounded once to IEEE 754 binary32.

    Units: dimensionless real number (single precision).

    Example:
        >>> parse_real_free_f32("1.5e2")
        150.0
    """
    raw = _encode_text(text, "text")
    lib = get_lib()
    out = ctypes.c_float(0.0)
    detail = CDetail()
    status = lib.rm_fortranio_parse_real_free_f32(
        raw, len(raw), ctypes.byref(out), ctypes.byref(detail)
    )
    raise_for_status(status, detail, "text")
    return float(out.value)


def parse_real_field(
    text: str,
    w: int,
    d: int,
    scale: int = 0,
    blanks: str = "null",
) -> float:
    """Read a Fortran ``Fw.d`` fixed-width real field as IEEE 754 binary64.

    Units: ``w`` and ``d`` in characters (columns); ``scale`` is the ``kP`` power-of-ten factor;
    result is a dimensionless real number.

    Example:
        >>> parse_real_field("1234", 4, 2)
        12.34
    """
    raw = _encode_text(text, "text")
    w_i = _check_nonneg_int(w, "w")
    d_i = _check_nonneg_int(d, "d")
    b_flag = _blanks_flag(blanks)
    lib = get_lib()
    out = ctypes.c_double(0.0)
    detail = CDetail()
    status = lib.rm_fortranio_parse_real_field(
        raw, len(raw), w_i, d_i, int(scale), b_flag, ctypes.byref(out), ctypes.byref(detail)
    )
    raise_for_status(status, detail, "text")
    return float(out.value)


def parse_real_field_f32(
    text: str,
    w: int,
    d: int,
    scale: int = 0,
    blanks: str = "null",
) -> float:
    """Read a Fortran ``Fw.d`` fixed-width real field, rounded once to IEEE 754 binary32.

    Units: ``w`` and ``d`` in characters (columns); ``scale`` is the ``kP`` factor;
    result is a dimensionless single-precision real number.

    Example:
        >>> parse_real_field_f32("12.5", 4, 0)
        12.5
    """
    raw = _encode_text(text, "text")
    w_i = _check_nonneg_int(w, "w")
    d_i = _check_nonneg_int(d, "d")
    b_flag = _blanks_flag(blanks)
    lib = get_lib()
    out = ctypes.c_float(0.0)
    detail = CDetail()
    status = lib.rm_fortranio_parse_real_field_f32(
        raw, len(raw), w_i, d_i, int(scale), b_flag, ctypes.byref(out), ctypes.byref(detail)
    )
    raise_for_status(status, detail, "text")
    return float(out.value)


def parse_int_field(text: str, w: int, blanks: str = "null") -> int:
    """Read a Fortran ``Iw`` fixed-width signed 64-bit integer field.

    Units: ``w`` in characters; result is a dimensionless integer.

    Example:
        >>> parse_int_field("  42", 4)
        42
    """
    raw = _encode_text(text, "text")
    w_i = _check_nonneg_int(w, "w")
    b_flag = _blanks_flag(blanks)
    lib = get_lib()
    out = ctypes.c_int64(0)
    detail = CDetail()
    status = lib.rm_fortranio_parse_int_field(
        raw, len(raw), w_i, b_flag, ctypes.byref(out), ctypes.byref(detail)
    )
    raise_for_status(status, detail, "text")
    return int(out.value)


def parse_radix_field(text: str, w: int, radix: int, blanks: str = "null") -> int:
    """Read a Fortran ``Bw``, ``Ow``, or ``Zw`` unsigned 64-bit integer field.

    Units: ``w`` in characters; ``radix`` is 2, 8, or 16; result is a dimensionless integer.

    Example:
        >>> parse_radix_field("FF", 2, 16)
        255
    """
    raw = _encode_text(text, "text")
    w_i = _check_nonneg_int(w, "w")
    r_i = _check_nonneg_int(radix, "radix")
    b_flag = _blanks_flag(blanks)
    lib = get_lib()
    out = ctypes.c_uint64(0)
    detail = CDetail()
    status = lib.rm_fortranio_parse_radix_field(
        raw, len(raw), w_i, r_i, b_flag, ctypes.byref(out), ctypes.byref(detail)
    )
    raise_for_status(status, detail, "text")
    return int(out.value)


def parse_logical_field(text: str, w: int) -> bool:
    """Read a Fortran ``Lw`` fixed-width logical field.

    Units: ``w`` in characters; result is a boolean.

    Example:
        >>> parse_logical_field(".TRUE.", 6)
        True
    """
    raw = _encode_text(text, "text")
    w_i = _check_nonneg_int(w, "w")
    lib = get_lib()
    out = ctypes.c_int32(0)
    detail = CDetail()
    status = lib.rm_fortranio_parse_logical_field(
        raw, len(raw), w_i, ctypes.byref(out), ctypes.byref(detail)
    )
    raise_for_status(status, detail, "text")
    return bool(out.value)


def digits_fixed(x: float, d: int) -> str:
    """Return exact decimal digits of ``x`` rounded to ``d`` places after the decimal point.

    Units: ``x`` dimensionless real; ``d`` decimal places (digits).

    Example:
        >>> digits_fixed(0.25, 1)
        '0.2'
    """
    d_i = _check_nonneg_int(d, "d")
    lib = get_lib()
    return call_text_buffer(
        lambda out, cap, needed, detail: lib.rm_fortranio_digits_fixed(
            float(x), d_i, out, cap, ctypes.byref(needed), ctypes.byref(detail)
        ),
        initial_cap=max(64, d_i + 40),
        default_name="x",
    )


def digits_exp(x: float, n: int) -> tuple[str, int]:
    """Return ``(digits, exponent)`` with ``n`` significant decimal digits of ``x``.

    Units: ``x`` dimensionless real; ``n`` significant digits; ``exponent`` base-10 exponent.

    Example:
        >>> digits_exp(125.0, 3)
        ('125', 2)
    """
    n_i = _check_nonneg_int(n, "n")
    lib = get_lib()
    exp = ctypes.c_int32(0)
    digits = call_text_buffer(
        lambda out, cap, needed, detail: lib.rm_fortranio_digits_exp(
            float(x), n_i, out, cap, ctypes.byref(needed), ctypes.byref(exp), ctypes.byref(detail)
        ),
        initial_cap=max(64, n_i + 16),
        default_name="x",
    )
    return digits, int(exp.value)


# ---- FORMAT ----


class Format:
    """Compiled Fortran FORMAT handle backed by ``rm_fortranio_format``.

    Can be used as a context manager to release the C handle deterministically.
    """

    def __init__(self, text: str) -> None:
        raw = _encode_text(text, "text")
        lib = get_lib()
        handle = ctypes.c_void_p(0)
        detail = CDetail()
        status = lib.rm_fortranio_format_parse(
            raw, len(raw), ctypes.byref(handle), ctypes.byref(detail)
        )
        raise_for_status(status, detail, "format")
        self._handle: ctypes.c_void_p | None = handle
        self._text = text

    def close(self) -> None:
        """Free the underlying C handle."""
        if self._handle is not None:
            get_lib().rm_fortranio_format_free(self._handle)
            self._handle = None

    def __enter__(self: _HandleT) -> _HandleT:  # noqa: PYI019
        return self

    def __exit__(self, *_exc: object) -> None:
        self.close()

    def __del__(self) -> None:
        if getattr(self, "_handle", None) is not None:
            with contextlib.suppress(Exception):
                self.close()

    def _ptr(self) -> ctypes.c_void_p:
        if self._handle is None:
            raise FortranioError("invalid_input", "format", "Format handle is closed")
        return self._handle

    def read(self, records: Sequence[str], kinds: Sequence[str]) -> list[FortranValue]:
        """Read typed values from ``records`` using this FORMAT."""
        joined = ("\n".join(records) + "\n") if records else ""
        raw = joined.encode("utf-8")
        arr, meta = _prepare_read_values(kinds)
        detail = CDetail()
        status = get_lib().rm_fortranio_format_read(
            self._ptr(), raw, len(raw), arr, len(kinds), ctypes.byref(detail)
        )
        raise_for_status(status, detail, "records")
        return _unpack_read_values(arr, meta)

    def write(
        self,
        values: Sequence[Any],
        kinds: Sequence[str] | None = None,
    ) -> list[str]:
        """Format ``values`` into output record strings using this FORMAT."""
        arr, _keep = _pack_values(values, kinds)
        lib = get_lib()
        text = call_text_buffer(
            lambda out, cap, needed, detail: lib.rm_fortranio_format_write(
                self._ptr(), arr, len(values), out, cap, ctypes.byref(needed), ctypes.byref(detail)
            ),
            initial_cap=256,
            default_name="values",
        )
        if not text:
            return []
        return text[:-1].split("\n")


def _as_format(format: str | Format) -> tuple[Format, bool]:
    if isinstance(format, Format):
        return format, False
    return Format(format), True


def read_formatted(
    format: str | Format,
    records: Sequence[str],
    kinds: Sequence[str],
) -> list[FortranValue]:
    """Read values from text ``records`` according to a Fortran ``format``.

    Units: field widths in characters; values dimensionless.

    Example:
        >>> read_formatted("(F6.2/F5.0)", ["1234", "12+3"], ["r8", "r8"])
        [12.34, 12000.0]
    """
    fmt, owned = _as_format(format)
    try:
        return fmt.read(records, kinds)
    finally:
        if owned:
            fmt.close()


def read_formatted_with(
    format: str | Format,
    records: Sequence[str],
    kinds: Sequence[str],
    options: dict[str, bool] | None = None,
) -> list[FortranValue]:
    """Read values from ``records`` with a Fortran ``format`` and read ``options``.

    Units: field widths in characters; values dimensionless.

    Example:
        >>> read_formatted_with("(I4)", ["  42"], ["i4"], options={"pad": True})
        [42]
    """
    if options is not None and options.get("pad") is False:
        raise FortranioError(
            "invalid_input",
            "options",
            "PAD='NO' (pad=False) is not exported by the C interface yet",
        )
    return read_formatted(format, records, kinds)


def write_formatted(
    format: str | Format,
    values: Sequence[Any],
    kinds: Sequence[str] | None = None,
) -> list[str]:
    """Format ``values`` into Fortran text records using ``format``.

    Units: field widths in characters.

    Example:
        >>> write_formatted("(I5,F8.3)", [42, 3.14159], ["i4", "r8"])
        ['   42   3.142']
    """
    fmt, owned = _as_format(format)
    try:
        return fmt.write(values, kinds)
    finally:
        if owned:
            fmt.close()


def write_formatted_to(
    format: str | Format,
    values: Sequence[Any],
    out: Any,
    kinds: Sequence[str] | None = None,
) -> int:
    """Write formatted records to a writable text stream or list ``out``.

    Units: returns the number of records written.

    Example:
        >>> buf: list[str] = []
        >>> write_formatted_to("(I4)", [7], buf, ["i4"])
        1
        >>> buf
        ['   7']
    """
    recs = write_formatted(format, values, kinds)
    if isinstance(out, list):
        out.extend(recs)
    elif hasattr(out, "write"):
        for r in recs:
            out.write(r + "\n")
    else:
        raise FortranioError("invalid_input", "out", "out must be a list or have a write() method")
    return len(recs)


# ---- list-directed I/O ----


def read_list_with(
    text: str,
    kinds: Sequence[str],
    out: list[Any] | None = None,
    options: dict[str, bool] | None = None,
    *,
    decimal_comma: bool = False,
) -> list[Any]:
    """Read values from Fortran list-directed ``text`` with optional ``decimal_comma``.

    If ``out`` is provided as a list of initial values of length ``len(kinds)``, it is updated in
    place (leaving null/defaulted items unchanged) and a ``list[bool]`` indicating which items were
    set is returned. Otherwise the parsed ``list`` of values is returned.

    Units: dimensionless text/values.

    Example:
        >>> read_list_with("1,5 2,25", ["r8", "r8"], decimal_comma=True)
        [1.5, 2.25]
    """
    raw = _encode_text(text, "text")
    use_comma = decimal_comma or bool(options and options.get("decimal_comma", False))
    n = len(kinds)
    if out is not None and len(out) != n:
        raise FortranioError("length", "out", "out must have the same length as kinds")
    arr, meta = _prepare_read_values(kinds)
    defaulted = (ctypes.c_uint8 * n)() if n > 0 else None
    detail = CDetail()
    status = get_lib().rm_fortranio_list_read(
        raw,
        len(raw),
        1 if use_comma else 0,
        arr,
        n,
        defaulted,
        ctypes.byref(detail),
    )
    raise_for_status(status, detail, "text")
    parsed = _unpack_read_values(arr, meta)
    if out is not None:
        was_set: list[bool] = []
        for idx in range(n):
            is_defaulted = bool(defaulted[idx]) if defaulted is not None else False
            if not is_defaulted:
                out[idx] = parsed[idx]
            was_set.append(not is_defaulted)
        return was_set
    return parsed


def read_list(
    text: str,
    kinds: Sequence[str],
    out: list[Any] | None = None,
) -> list[Any]:
    """Read values from Fortran list-directed ``text``.

    Units: dimensionless text/values.

    Example:
        >>> read_list("10 2.5 .TRUE.", ["i4", "r8", "l"])
        [10, 2.5, True]
    """
    return read_list_with(text, kinds, out=out, decimal_comma=False)


def write_list(
    values: Sequence[Any],
    line_length: int = 0,
    kinds: Sequence[str] | None = None,
) -> list[str]:
    """Write ``values`` in gfortran list-directed form.

    Units: ``line_length`` in characters (0 uses gfortran's default).

    Example:
        >>> write_list([42], kinds=["i4"])
        ['          42']
    """
    ll = _check_nonneg_int(line_length, "line_length")
    arr, _keep = _pack_values(values, kinds)
    lib = get_lib()
    text = call_text_buffer(
        lambda out, cap, needed, detail: lib.rm_fortranio_list_write(
            arr, len(values), ll, out, cap, ctypes.byref(needed), ctypes.byref(detail)
        ),
        initial_cap=256,
        default_name="values",
    )
    if not text:
        return []
    return text[:-1].split("\n")


# ---- unformatted records ----


class Records:
    """Sequential Fortran unformatted record reader backed by ``rm_fortranio_records``.

    Handles 4-byte and 8-byte record markers, little- and big-endian byte orders, and gfortran
    subrecords transparently.
    """

    def __init__(self, data: bytes, marker: int = 4, endian: str = "little") -> None:
        if not isinstance(data, (bytes, bytearray, memoryview)):
            raise FortranioError("invalid_input", "data", "data must be bytes-like")
        raw = bytes(data)
        e_flag = _endian_flag(endian)
        buf = (ctypes.c_uint8 * len(raw)).from_buffer_copy(raw) if raw else None
        handle = ctypes.c_void_p(0)
        detail = CDetail()
        status = get_lib().rm_fortranio_records_new(
            buf, len(raw), int(marker), e_flag, ctypes.byref(handle), ctypes.byref(detail)
        )
        raise_for_status(status, detail, "data")
        self._handle: ctypes.c_void_p | None = handle

    def close(self) -> None:
        """Free the underlying C reader handle."""
        if self._handle is not None:
            get_lib().rm_fortranio_records_free(self._handle)
            self._handle = None

    def __enter__(self: _HandleT) -> _HandleT:  # noqa: PYI019
        return self

    def __exit__(self, *_exc: object) -> None:
        self.close()

    def __del__(self) -> None:
        if getattr(self, "_handle", None) is not None:
            with contextlib.suppress(Exception):
                self.close()

    def next_record(self) -> bytes | None:
        """Read and return the next record as ``bytes``, or ``None`` at end of data."""
        if self._handle is None:
            raise FortranioError("invalid_input", "handle", "Records reader is closed")
        lib = get_lib()
        cap = 256
        buf = (ctypes.c_uint8 * cap)()
        needed = ctypes.c_size_t(0)
        has_rec = ctypes.c_int32(0)
        detail = CDetail()
        status = lib.rm_fortranio_records_next(
            self._handle,
            buf,
            cap,
            ctypes.byref(needed),
            ctypes.byref(has_rec),
            ctypes.byref(detail),
        )
        if status == RM_FORTRANIO_LENGTH and needed.value > cap:
            cap = needed.value
            buf = (ctypes.c_uint8 * cap)()
            detail = CDetail()
            status = lib.rm_fortranio_records_next(
                self._handle,
                buf,
                cap,
                ctypes.byref(needed),
                ctypes.byref(has_rec),
                ctypes.byref(detail),
            )
        raise_for_status(status, detail, "data")
        if has_rec.value == 0:
            return None
        return bytes(buf[: needed.value])

    def __iter__(self) -> Iterator[bytes]:
        return self

    def __next__(self) -> bytes:
        rec = self.next_record()
        if rec is None:
            raise StopIteration
        return rec


def iter_records(data: bytes, marker: int = 4, endian: str = "little") -> Iterator[bytes]:
    """Iterate over sequential Fortran unformatted records in ``data``.

    Units: ``marker`` in bytes (4 or 8); yields each logical record as ``bytes`` (joining
    gfortran subrecords automatically).

    Example:
        >>> raw = write_records([b"hi", b"1234"], marker=4, endian="little")
        >>> list(iter_records(raw, marker=4, endian="little"))
        [b'hi', b'1234']
    """
    with Records(data, marker=marker, endian=endian) as reader:
        while True:
            rec = reader.next_record()
            if rec is None:
                break
            yield rec


class RecordWriter:
    """Sequential Fortran unformatted record writer backed by ``rm_fortranio_writer``."""

    def __init__(self, marker: int = 4, endian: str = "little") -> None:
        e_flag = _endian_flag(endian)
        handle = ctypes.c_void_p(0)
        detail = CDetail()
        status = get_lib().rm_fortranio_writer_new(
            int(marker), e_flag, ctypes.byref(handle), ctypes.byref(detail)
        )
        raise_for_status(status, detail, "marker")
        self._handle: ctypes.c_void_p | None = handle

    def close(self) -> None:
        """Free the underlying C writer handle."""
        if self._handle is not None:
            get_lib().rm_fortranio_writer_free(self._handle)
            self._handle = None

    def __enter__(self: _HandleT) -> _HandleT:  # noqa: PYI019
        return self

    def __exit__(self, *_exc: object) -> None:
        self.close()

    def __del__(self) -> None:
        if getattr(self, "_handle", None) is not None:
            with contextlib.suppress(Exception):
                self.close()

    def write_record(self, data: bytes) -> None:
        """Append one logical record of ``bytes``."""
        if self._handle is None:
            raise FortranioError("invalid_input", "handle", "RecordWriter is closed")
        raw = bytes(data)
        buf = (ctypes.c_uint8 * len(raw)).from_buffer_copy(raw) if raw else None
        detail = CDetail()
        status = get_lib().rm_fortranio_writer_write(
            self._handle, buf, len(raw), ctypes.byref(detail)
        )
        raise_for_status(status, detail, "data")

    def to_bytes(self) -> bytes:
        """Return all sequential unformatted file bytes written so far."""
        if self._handle is None:
            raise FortranioError("invalid_input", "handle", "RecordWriter is closed")
        lib = get_lib()
        return call_bytes_buffer(
            lambda out, cap, needed, detail: lib.rm_fortranio_writer_bytes(
                self._handle, out, cap, ctypes.byref(needed), ctypes.byref(detail)
            ),
            initial_cap=256,
            default_name="handle",
        )


def write_records(
    records: Sequence[bytes],
    marker: int = 4,
    endian: str = "little",
) -> bytes:
    """Encode ``records`` into a sequential Fortran unformatted byte stream.

    Units: ``marker`` in bytes (4 or 8).

    Example:
        >>> len(write_records([b"ab"], marker=4, endian="little"))
        10
    """
    with RecordWriter(marker=marker, endian=endian) as writer:
        for rec in records:
            writer.write_record(rec)
        return writer.to_bytes()


def _fits_layout(first: bytes, file_len: int, marker: int, endian: str) -> bool:
    fmt = ("<" if endian == "little" else ">") + ("i" if marker == 4 else "q")
    pos = 0
    in_record = False
    checked = 0
    n = len(first)
    while True:
        if pos == n:
            if pos >= file_len and in_record:
                return False
            break
        if n - pos < marker:
            if n >= file_len:
                return False
            break
        (m1,) = struct.unpack_from(fmt, first, pos)
        length = abs(m1)
        if pos + 2 * marker + length > file_len:
            return False
        checked += 1
        end = pos + 2 * marker + length
        if end > n:
            break
        after = pos + marker + length
        (m2,) = struct.unpack_from(fmt, first, after)
        want = -length if in_record else length
        if m2 != want:
            return False
        in_record = m1 < 0
        pos = after + marker
    return checked > 0


def detect_layout(first: bytes, file_len: int | None = None) -> list[tuple[int, str]]:
    """Detect candidate ``(marker_bytes, endian)`` layouts for a sequential unformatted file.

    Returns a list of matching ``(marker, endian)`` pairs: empty if none match, length 1 for a
    unique match, or multiple entries when ambiguous (for example all-zero empty records).

    Units: ``first`` in bytes; ``file_len`` in bytes (defaults to ``len(first)``).

    Example:
        >>> detect_layout(bytes([2, 0, 0, 0, 7, 8, 2, 0, 0, 0]))
        [(4, 'little')]
    """
    if not isinstance(first, (bytes, bytearray, memoryview)):
        raise FortranioError("invalid_input", "first", "first must be bytes-like")
    raw = bytes(first)
    total = len(raw) if file_len is None else _check_nonneg_int(file_len, "file_len")
    candidates = ((4, "little"), (8, "little"), (4, "big"), (8, "big"))
    return [
        (m, e) for (m, e) in candidates if _fits_layout(raw, total, m, e)
    ]


def parse_layout(text: str) -> list[tuple[int, str, int]]:
    """Parse a record field layout string such as ``"i4, 3*r8, a10"``.

    Returns a list of ``(repeat, kind_letter, size_bytes)`` tuples where ``kind_letter`` is one of
    ``'i'``, ``'r'``, ``'c'``, ``'l'``, ``'a'``.

    Units: field sizes in bytes (or characters for ``'a'``).

    Example:
        >>> parse_layout("i4, 3*r8, a10")
        [(1, 'i', 4), (3, 'r', 8), (1, 'a', 10)]
    """
    if not isinstance(text, str):
        raise FortranioError("invalid_input", "text", "text must be a str")
    out: list[tuple[int, str, int]] = []
    offset = 0
    for piece in text.split(","):
        at = offset + (len(piece) - len(piece.lstrip()))
        offset += len(piece) + 1
        item = piece.strip()
        if len(out) >= _MAX_LAYOUT_ITEMS:
            raise FortranioError("length", "text", "too many items in the layout", at)
        if "*" in item:
            r_str, k_str = item.split("*", 1)
            r_str = r_str.strip()
            k_str = k_str.strip()
            if not r_str.isdigit():
                raise FortranioError("invalid_input", "text", "the repeat count is not a number", at)
            rep = int(r_str)
            if rep == 0:
                raise FortranioError("invalid_input", "text", "the repeat count is 0", at)
            if rep > _MAX_REPEAT:
                raise FortranioError("length", "text", "the repeat count is too large", at)
        else:
            rep = 1
            k_str = item
        if len(k_str) < 2 or not k_str[1:].isdigit():
            raise FortranioError(
                "invalid_input",
                "text",
                "the item needs a letter and a size, for example i4",
                at,
            )
        letter = k_str[0].lower()
        size = int(k_str[1:])
        valid = (
            (letter in ("i", "l") and size in (1, 2, 4, 8))
            or (letter in ("r", "c") and size in (4, 8))
            or (letter == "a" and size > 0)
        )
        if not valid:
            raise FortranioError("invalid_input", "text", "unknown item or size", at)
        out.append((rep, letter, size))
    return out


# ---- compare ----


def _make_compare_options(
    opts: dict[str, Any] | None,
    abs_tol: float,
    rel_tol: float,
    printed_digits: bool,
    nan_equal: bool,
    exact_blanks: bool,
) -> CCompareOptions:
    a_tol = abs_tol
    r_tol = rel_tol
    p_dig = printed_digits
    n_eq = nan_equal
    e_blk = exact_blanks
    if opts is not None:
        a_tol = float(opts.get("abs_tol", a_tol))
        r_tol = float(opts.get("rel_tol", r_tol))
        p_dig = bool(opts.get("printed_digits", p_dig))
        n_eq = bool(opts.get("nan_equal", n_eq))
        e_blk = bool(opts.get("exact_blanks", e_blk))
    return CCompareOptions(
        abs_tol=float(a_tol),
        rel_tol=float(r_tol),
        printed_digits=1 if p_dig else 0,
        nan_equal=1 if n_eq else 0,
        exact_blanks=1 if e_blk else 0,
    )


def compare_text(
    a: str,
    b: str,
    opts: dict[str, Any] | None = None,
    *,
    abs_tol: float = 0.0,
    rel_tol: float = 0.0,
    printed_digits: bool = False,
    nan_equal: bool = False,
    exact_blanks: bool = False,
) -> CompareReport:
    """Compare two Fortran output texts by their numbers within tolerances.

    Units: ``abs_tol`` in the units of the compared numbers; ``rel_tol`` dimensionless ratio.

    Example:
        >>> compare_text("x = 1.0001\\n", "x = 1.0002\\n", abs_tol=1e-3).ok
        True
    """
    ra = _encode_text(a, "a")
    rb = _encode_text(b, "b")
    c_opts = _make_compare_options(opts, abs_tol, rel_tol, printed_digits, nan_equal, exact_blanks)
    equal = ctypes.c_int32(0)
    lib = get_lib()
    text = call_text_buffer(
        lambda out, cap, needed, detail: lib.rm_fortranio_compare_text(
            ra,
            len(ra),
            rb,
            len(rb),
            ctypes.byref(c_opts),
            out,
            cap,
            ctypes.byref(needed),
            ctypes.byref(equal),
            ctypes.byref(detail),
        ),
        initial_cap=256,
        default_name="a",
    )
    return CompareReport(ok=bool(equal.value), text=text)


def compare_arrays(
    a: Sequence[float],
    b: Sequence[float],
    shape: Sequence[int],
    opts: dict[str, Any] | None = None,
    *,
    abs_tol: float = 0.0,
    rel_tol: float = 0.0,
    printed_digits: bool = False,
    nan_equal: bool = False,
) -> CompareReport:
    """Compare two column-major ``float`` (binary64) arrays of the given ``shape``.

    Units: ``abs_tol`` in the units of the array elements; ``rel_tol`` dimensionless ratio.

    Example:
        >>> compare_arrays([1.0, 2.0], [1.0, 2.0001], [2], abs_tol=1e-3).ok
        True
    """
    if len(a) != len(b):
        raise FortranioError("length", "b", "arrays a and b must have the same length")
    n = len(a)
    ndim = len(shape)
    ca = (ctypes.c_double * n)(*(float(x) for x in a)) if n > 0 else None
    cb = (ctypes.c_double * n)(*(float(x) for x in b)) if n > 0 else None
    cshape = (ctypes.c_size_t * ndim)(*(_check_nonneg_int(s, "shape") for s in shape)) if ndim > 0 else None
    c_opts = _make_compare_options(opts, abs_tol, rel_tol, printed_digits, nan_equal, False)
    equal = ctypes.c_int32(0)
    lib = get_lib()
    text = call_text_buffer(
        lambda out, cap, needed, detail: lib.rm_fortranio_compare_arrays(
            ca,
            cb,
            n,
            cshape,
            ndim,
            ctypes.byref(c_opts),
            out,
            cap,
            ctypes.byref(needed),
            ctypes.byref(equal),
            ctypes.byref(detail),
        ),
        initial_cap=256,
        default_name="shape",
    )
    return CompareReport(ok=bool(equal.value), text=text)


def compare_arrays_f32(
    a: Sequence[float],
    b: Sequence[float],
    shape: Sequence[int],
    opts: dict[str, Any] | None = None,
    *,
    abs_tol: float = 0.0,
    rel_tol: float = 0.0,
    printed_digits: bool = False,
    nan_equal: bool = False,
) -> CompareReport:
    """Compare two column-major single-precision (binary32) arrays of the given ``shape``.

    Units: ``abs_tol`` in the units of the array elements; ``rel_tol`` dimensionless ratio.

    Example:
        >>> compare_arrays_f32([1.0, 2.0], [1.0, 2.0], [2]).ok
        True
    """
    if len(a) != len(b):
        raise FortranioError("length", "b", "arrays a and b must have the same length")
    n = len(a)
    ndim = len(shape)
    ca = (ctypes.c_float * n)(*(float(x) for x in a)) if n > 0 else None
    cb = (ctypes.c_float * n)(*(float(x) for x in b)) if n > 0 else None
    cshape = (ctypes.c_size_t * ndim)(*(_check_nonneg_int(s, "shape") for s in shape)) if ndim > 0 else None
    c_opts = _make_compare_options(opts, abs_tol, rel_tol, printed_digits, nan_equal, False)
    equal = ctypes.c_int32(0)
    lib = get_lib()
    text = call_text_buffer(
        lambda out, cap, needed, detail: lib.rm_fortranio_compare_arrays_f32(
            ca,
            cb,
            n,
            cshape,
            ndim,
            ctypes.byref(c_opts),
            out,
            cap,
            ctypes.byref(needed),
            ctypes.byref(equal),
            ctypes.byref(detail),
        ),
        initial_cap=256,
        default_name="shape",
    )
    return CompareReport(ok=bool(equal.value), text=text)


# ---- capture and replay ----


def replay(cases: bytes, abs_tol: float = 0.0, rel_tol: float = 0.0) -> CompareReport:
    """Replay recorded ``rmcase 1`` calls against their recorded outputs and return a report.

    Units: ``abs_tol`` in the units of the recorded values; ``rel_tol`` dimensionless ratio.

    Example:
        >>> replay(encode_header()).ok
        True
    """
    if not isinstance(cases, (bytes, bytearray, memoryview)):
        raise FortranioError("invalid_input", "cases", "cases must be bytes-like")
    raw = bytes(cases)
    buf = (ctypes.c_uint8 * len(raw)).from_buffer_copy(raw) if raw else None
    equal = ctypes.c_int32(0)
    lib = get_lib()
    text = call_text_buffer(
        lambda out, cap, needed, detail: lib.rm_fortranio_replay_report(
            buf,
            len(raw),
            float(abs_tol),
            float(rel_tol),
            out,
            cap,
            ctypes.byref(needed),
            ctypes.byref(equal),
            ctypes.byref(detail),
        ),
        initial_cap=256,
        default_name="cases",
    )
    return CompareReport(ok=bool(equal.value), text=text)


def encode_header() -> bytes:
    """Return the binary ``rmcase 1`` file header bytes.

    Units: bytes.

    Example:
        >>> encode_header().startswith(b"rmcase 1\\n")
        True
    """
    return b"rmcase 1\nbyte-order little\nwriter ricemath-fortranio\ndata\n"


def encode_call(c: dict[str, Any]) -> bytes:
    """Encode a single recorded call dictionary in ``rmcase 1`` binary format.

    Units: bytes.

    Example:
        >>> len(encode_call({"name": "F", "number": 1, "args": []})) > 0
        True
    """
    if not isinstance(c, dict):
        raise FortranioError("invalid_input", "c", "c must be a dict")
    out = bytearray(_RMCASE_TAG)

    def put_name(s: str) -> None:
        b = s.encode("utf-8")[:_MAX_NAME]
        out.extend(struct.pack("<I", len(b)))
        out.extend(b)

    put_name(str(c.get("name", "")))
    number = _check_nonneg_int(int(c.get("number", 0)), "number")
    args = c.get("args", [])
    out.extend(struct.pack("<II", number, len(args)))
    dir_map = {"in": 1, "out": 2, "inout": 3}
    for a in args:
        put_name(str(a["name"]))
        kind_code = _check_nonneg_int(int(a["kind"]), "kind")
        d_val = a["dir"]
        d_code = dir_map[d_val.lower()] if isinstance(d_val, str) else int(d_val)
        elem_len = _check_nonneg_int(int(a.get("elem_len", 0)), "elem_len")
        shape = list(a.get("shape", []))
        lower = list(a.get("lower", [1] * len(shape)))
        out.extend(struct.pack("<IIII", kind_code, d_code, elem_len, len(shape)))
        for lo, sh in zip(lower, shape, strict=True):
            out.extend(struct.pack("<iI", int(lo), int(sh)))
        for key in ("before", "after"):
            part = bytes(a.get(key, b""))
            out.extend(struct.pack("<I", len(part)))
            out.extend(part)
    return bytes(out)


def reduce(report: dict[str, Any], n: int) -> list[int]:
    """Select up to ``n`` worst-difference calls plus range extremes from a replay summary.

    Units: ``n`` is a call count; returns sorted 1-based call numbers.

    Example:
        >>> reduce({"summaries": [{"number": 1, "max_abs": 0.1, "ranges": []}]}, 1)
        [1]
    """
    n_i = _check_nonneg_int(n, "n")
    summaries = list(report.get("summaries", []))
    ordered = sorted(summaries, key=lambda s: (-float(s.get("max_abs", 0.0)), int(s["number"])))
    keep: set[int] = {int(s["number"]) for s in ordered[:n_i]}
    names: list[str] = []
    for s in summaries:
        for nm, _, _ in s.get("ranges", []):
            if nm not in names:
                names.append(nm)
    for nm in names:
        lo: tuple[float, int] | None = None
        hi: tuple[float, int] | None = None
        for s in summaries:
            num = int(s["number"])
            for n2, a, b in s.get("ranges", []):
                if n2 != nm:
                    continue
                if lo is None or a < lo[0]:
                    lo = (float(a), num)
                if hi is None or b > hi[0]:
                    hi = (float(b), num)
        if lo is not None:
            keep.add(lo[1])
        if hi is not None:
            keep.add(hi[1])
    return sorted(keep)


def extract(cases: bytes, keep: Sequence[int]) -> bytes:
    """Extract calls whose 1-based numbers are in ``keep`` into a new ``rmcase 1`` byte stream.

    Units: ``keep`` is a sequence of 1-based call numbers; returns ``bytes``.

    Example:
        >>> data = encode_header() + encode_call({"name": "F", "number": 3, "args": []})
        >>> extract(data, [3]) == data
        True
    """
    if not isinstance(cases, (bytes, bytearray, memoryview)):
        raise FortranioError("invalid_input", "cases", "cases must be bytes-like")
    raw = bytes(cases)
    marker = b"\ndata\n"
    idx = raw.find(marker)
    if idx < 0:
        raise FortranioError("invalid_input", "cases", "missing rmcase header terminator")
    pos = idx + len(marker)
    keep_set = {int(k) for k in keep}
    out = bytearray(encode_header())
    n = len(raw)
    while pos < n:
        start = pos
        if raw[pos : pos + 4] != _RMCASE_TAG:
            raise FortranioError("invalid_input", "cases", "expected CALL tag", pos)
        pos += 4
        if pos + 4 > n:
            raise FortranioError("invalid_input", "cases", "truncated call name length", pos)
        (name_len,) = struct.unpack_from("<I", raw, pos)
        pos += 4 + name_len
        if pos + 8 > n:
            raise FortranioError("invalid_input", "cases", "truncated call header", pos)
        number, arg_count = struct.unpack_from("<II", raw, pos)
        pos += 8
        for _ in range(arg_count):
            if pos + 4 > n:
                raise FortranioError("invalid_input", "cases", "truncated arg name", pos)
            (aname_len,) = struct.unpack_from("<I", raw, pos)
            pos += 4 + aname_len
            if pos + 16 > n:
                raise FortranioError("invalid_input", "cases", "truncated arg metadata", pos)
            _, _, _, rank = struct.unpack_from("<IIII", raw, pos)
            pos += 16 + rank * 8
            for _ in range(2):
                if pos + 4 > n:
                    raise FortranioError("invalid_input", "cases", "truncated arg payload", pos)
                (plen,) = struct.unpack_from("<I", raw, pos)
                pos += 4 + plen
        if pos > n:
            raise FortranioError("invalid_input", "cases", "truncated call record", start)
        if number in keep_set:
            out.extend(raw[start:pos])
    return bytes(out)
