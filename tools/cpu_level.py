"""Exit 0 when this machine can run code built for the x86-64 level named in argv[1]."""

import ctypes
import platform
import sys
from pathlib import Path

NEED = {
    "x86-64-v3": {"avx2", "bmi1", "bmi2", "fma", "movbe", "f16c", "lzcnt"},
    "x86-64-v4": {"avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"},
}
# Windows feature numbers for IsProcessorFeaturePresent.
WINDOWS = {"x86-64-v3": (40,), "x86-64-v4": (40, 41)}


def linux_flags() -> set[str]:
    """Return the CPU flags that /proc/cpuinfo lists, with the implied ones added."""
    text = Path("/proc/cpuinfo").read_text(encoding="ascii", errors="replace")
    for line in text.splitlines():
        if line.startswith("flags"):
            flags = set(line.split(":", 1)[1].split())
            if "abm" in flags:
                flags.add("lzcnt")
            if "avx2" in flags:
                flags.add("bmi1")
            return flags
    return set()


def main() -> int:
    """Return 0 when the level can run, 1 when not, 2 for an unknown level."""
    level = sys.argv[1] if len(sys.argv) > 1 else "baseline"
    if level == "baseline":
        return 0
    if level not in NEED:
        return 2
    if platform.system() == "Windows":
        kernel = ctypes.windll.kernel32  # type: ignore[attr-defined]
        return 0 if all(kernel.IsProcessorFeaturePresent(n) for n in WINDOWS[level]) else 1
    return 0 if NEED[level] <= linux_flags() else 1


if __name__ == "__main__":
    sys.exit(main())
