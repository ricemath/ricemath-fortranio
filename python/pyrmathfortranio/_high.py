"""High-level Python helpers: read_unformatted, Namelist, and compare_files."""

from __future__ import annotations

import os
import re
from collections.abc import Iterator, Mapping, MutableMapping
from pathlib import Path
from typing import Any

from ._core import (
    CompareReport,
    Records,
    compare_text,
    detect_layout,
    parse_real_free,
)
from ._lib import FortranioError


def read_unformatted(
    path: str | os.PathLike[str],
    dtype: Any = None,
    *,
    marker: int | None = None,
    endian: str | None = None,
) -> Iterator[bytes | Any]:
    """Iterate over records in a sequential Fortran unformatted file.

    Automatically detects 4-byte or 8-byte markers and little- or big-endian byte order when
    ``marker`` or ``endian`` is omitted, and transparently joins gfortran subrecords.

    When ``dtype`` is ``None``, each record is yielded as ``bytes``. When ``dtype`` is given and
    NumPy is installed, each record is yielded as a 1-D ``numpy.ndarray`` of that dtype (applying
    the file's byte order if ``dtype`` has no explicit byte-order prefix).

    Units: ``marker`` in bytes (4 or 8).

    Example:
        >>> # for rec in read_unformatted("output.bin", dtype="f8"): ...
    """
    raw = Path(path).read_bytes()
    if marker is None or endian is None:
        found = detect_layout(raw, len(raw))
        if marker is not None:
            found = [(m, e) for (m, e) in found if m == marker]
        if endian is not None:
            found = [(m, e) for (m, e) in found if e == endian]
        if len(found) == 0:
            raise FortranioError(
                "invalid_input",
                "path",
                "could not detect sequential unformatted layout",
            )
        if len(found) > 1:
            raise FortranioError(
                "invalid_input",
                "path",
                f"ambiguous unformatted layout ({found}); specify marker and endian",
            )
        marker, endian = found[0]

    np_mod: Any = None
    np_dtype: Any = None
    if dtype is not None:
        try:
            import numpy as np
        except ImportError as exc:
            raise ImportError(
                "NumPy is required when dtype is given to read_unformatted()"
            ) from exc
        np_mod = np
        np_dtype = np.dtype(dtype)
        if np_dtype.byteorder in ("=", "|") and np_dtype.itemsize > 1:
            prefix = "<" if endian == "little" else ">"
            np_dtype = np_dtype.newbyteorder(prefix)

    with Records(raw, marker=marker, endian=endian) as reader:
        while True:
            rec = reader.next_record()
            if rec is None:
                break
            if np_mod is not None:
                yield np_mod.frombuffer(rec, dtype=np_dtype).copy()
            else:
                yield rec


# ---- Namelist ----

_TOKEN_RE = re.compile(
    r"""
    (?P<string>'(?:''|[^'])*'|"(?:""|[^"])*")
    |(?P<complex>\(\s*[^,)]+\s*,\s*[^)]+\s*\))
    |(?P<eq>=)
    |(?P<sep>[,\s]+)
    |(?P<word>[^,\s=]+)
    """,
    re.VERBOSE,
)


def _strip_namelist_comments(text: str) -> str:
    out_lines: list[str] = []
    for line in text.splitlines():
        in_quote: str | None = None
        cut = len(line)
        i = 0
        while i < len(line):
            ch = line[i]
            if in_quote is not None:
                if ch == in_quote:
                    if i + 1 < len(line) and line[i + 1] == in_quote:
                        i += 2
                        continue
                    in_quote = None
            elif ch in ("'", '"'):
                in_quote = ch
            elif ch == "!":
                cut = i
                break
            i += 1
        out_lines.append(line[:cut])
    return "\n".join(out_lines)


def _parse_namelist_scalar(token: str) -> Any:
    if (token.startswith("'") and token.endswith("'")) or (
        token.startswith('"') and token.endswith('"')
    ):
        q = token[0]
        return token[1:-1].replace(q + q, q)
    if token.startswith("(") and token.endswith(")"):
        inner = token[1:-1]
        re_s, im_s = inner.split(",", 1)
        return complex(parse_real_free(re_s.strip()), parse_real_free(im_s.strip()))
    up = token.upper()
    if up in (".TRUE.", ".T.", "T", "TRUE"):
        return True
    if up in (".FALSE.", ".F.", "F", "FALSE"):
        return False
    if re.fullmatch(r"[+-]?\d+", token):
        return int(token)
    return parse_real_free(token)


def _format_namelist_scalar(val: Any) -> str:
    if isinstance(val, bool):
        return ".TRUE." if val else ".FALSE."
    if isinstance(val, int):
        return str(val)
    if isinstance(val, float):
        return repr(val)
    if isinstance(val, complex):
        return f"({val.real!r}, {val.imag!r})"
    if isinstance(val, str):
        escaped = val.replace("'", "''")
        return f"'{escaped}'"
    raise FortranioError(
        "invalid_input",
        "value",
        f"unsupported namelist value type {type(val).__name__}",
    )


class Namelist(MutableMapping[str, Any]):
    """Dict-like representation of a Fortran NAMELIST group.

    Keys are matched case-insensitively (stored in lowercase), matching Fortran rules.

    Example:
        >>> nml = Namelist.parse("&PARAMS n = 3, alpha = 1.5D-2, flag = .TRUE. /")
        >>> nml.name
        'params'
        >>> nml["alpha"]
        0.015
    """

    def __init__(self, name: str, data: Mapping[str, Any] | None = None) -> None:
        if not isinstance(name, str) or not name.strip():
            raise FortranioError("invalid_input", "name", "namelist group name must be non-empty")
        self.name: str = name.strip().lower()
        self._data: dict[str, Any] = {}
        if data is not None:
            for k, v in data.items():
                self[k] = v

    def __getitem__(self, key: str) -> Any:
        return self._data[key.lower()]

    def __setitem__(self, key: str, value: Any) -> None:
        if not isinstance(key, str) or not key.strip():
            raise FortranioError("invalid_input", "key", "namelist key must be a non-empty str")
        self._data[key.strip().lower()] = value

    def __delitem__(self, key: str) -> None:
        del self._data[key.lower()]

    def __iter__(self) -> Iterator[str]:
        return iter(self._data)

    def __len__(self) -> int:
        return len(self._data)

    def __repr__(self) -> str:
        return f"Namelist({self.name!r}, {self._data!r})"

    def to_fortran(self) -> str:
        """Render this group in Fortran NAMELIST syntax."""
        lines = [f"&{self.name.upper()}"]
        for k, v in self._data.items():
            if isinstance(v, (list, tuple)):
                formatted = ", ".join(_format_namelist_scalar(item) for item in v)
            else:
                formatted = _format_namelist_scalar(v)
            lines.append(f"  {k} = {formatted},")
        lines.append("/")
        return "\n".join(lines)

    def __str__(self) -> str:
        return self.to_fortran()

    @classmethod
    def parse_all(cls, text: str) -> dict[str, Namelist]:
        """Parse all Fortran NAMELIST groups from ``text`` into a dict keyed by group name."""
        if not isinstance(text, str):
            raise FortranioError("invalid_input", "text", "text must be a str")
        cleaned = _strip_namelist_comments(text)
        groups: dict[str, Namelist] = {}
        pos = 0
        n = len(cleaned)
        while pos < n:
            m = re.search(r"[&$]([A-Za-z_][A-Za-z0-9_]*)", cleaned[pos:])
            if not m:
                break
            gname = m.group(1)
            body_start = pos + m.end()
            # Find closing / or $END outside quotes
            in_q: str | None = None
            i = body_start
            body_end = -1
            while i < n:
                ch = cleaned[i]
                if in_q is not None:
                    if ch == in_q:
                        if i + 1 < n and cleaned[i + 1] == in_q:
                            i += 2
                            continue
                        in_q = None
                elif ch in ("'", '"'):
                    in_q = ch
                elif ch == "/":
                    body_end = i
                    pos = i + 1
                    break
                elif ch in ("$", "&") and cleaned[i + 1 : i + 4].upper() == "END":
                    body_end = i
                    pos = i + 4
                    break
                i += 1
            if body_end < 0:
                raise FortranioError(
                    "invalid_input", "text", f"unterminated namelist group &{gname}", body_start
                )
            body = cleaned[body_start:body_end]
            nml = cls(gname)
            tokens = [
                mt.group(0)
                for mt in _TOKEN_RE.finditer(body)
                if mt.lastgroup != "sep"
            ]
            t_idx = 0
            while t_idx < len(tokens):
                key = tokens[t_idx]
                if t_idx + 1 >= len(tokens) or tokens[t_idx + 1] != "=":
                    raise FortranioError(
                        "invalid_input", "text", f"expected '=' after {key!r} in &{gname}"
                    )
                t_idx += 2
                vals: list[Any] = []
                while t_idx < len(tokens):
                    if t_idx + 1 < len(tokens) and tokens[t_idx + 1] == "=":
                        break
                    tok = tokens[t_idx]
                    t_idx += 1
                    if (
                        "*" in tok
                        and not tok.startswith(("'", '"', "("))
                        and tok.split("*", 1)[0].isdigit()
                    ):
                        rep_s, val_s = tok.split("*", 1)
                        rep = int(rep_s)
                        if rep <= 0:
                            raise FortranioError(
                                "invalid_input", "text", "namelist repeat count must be positive"
                            )
                        val = _parse_namelist_scalar(val_s)
                        vals.extend([val] * rep)
                    else:
                        vals.append(_parse_namelist_scalar(tok))
                nml[key] = vals[0] if len(vals) == 1 else vals
            groups[nml.name] = nml
        return groups

    @classmethod
    def parse(cls, text: str) -> Namelist:
        """Parse the first Fortran NAMELIST group in ``text``."""
        groups = cls.parse_all(text)
        if not groups:
            raise FortranioError("invalid_input", "text", "no namelist group found")
        return next(iter(groups.values()))


# ---- compare_files ----


def compare_files(
    a: str | os.PathLike[str],
    b: str | os.PathLike[str],
    *,
    rel: float = 0.0,
    abs: float = 0.0,  # noqa: A002
    printed_digits: bool = False,
    nan_equal: bool = False,
    exact_blanks: bool = False,
) -> CompareReport:
    """Compare two text files by their numbers within relative and absolute tolerances.

    Returns a :class:`CompareReport` whose ``.ok`` attribute is ``True`` when the files agree and
    whose string representation prints the full report, so ``assert compare_files(...).ok`` works
    directly in tests.

    Units: ``abs`` in the units of the compared numbers; ``rel`` dimensionless ratio.

    Example:
        >>> # assert compare_files("old.out", "new.out", rel=1e-6, abs=1e-9).ok
    """
    text_a = Path(a).read_text(encoding="utf-8")
    text_b = Path(b).read_text(encoding="utf-8")
    return compare_text(
        text_a,
        text_b,
        abs_tol=abs,
        rel_tol=rel,
        printed_digits=printed_digits,
        nan_equal=nan_equal,
        exact_blanks=exact_blanks,
    )
