#!/bin/sh
# Build and run the COBOL tests.
# Usage: run.sh <repo root> <path of libricemath_fortranio_capi.a>
set -eu
root=$1
lib=$2
command -v cobc >/dev/null 2>&1 || { echo "ERROR: required tool cobc is not installed"; exit 1; }
version=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\..*/\1/p')
[ "${version:-0}" -ge 3 ] || { echo "ERROR: cobc must be GnuCOBOL 3 or later"; exit 1; }
# cobc output includes <gmp.h>. When the C compiler does not find it, look in
# the usual places (the multiarch folder is not always on the search path).
gmp_flags=""
if ! printf '#include <gmp.h>\n' | ${CC:-cc} -E -x c - >/dev/null 2>&1; then
    for d in /usr/include/*-linux-gnu /usr/local/include /opt/homebrew/include; do
        if [ -f "$d/gmp.h" ]; then gmp_flags="-I $d"; break; fi
    done
    [ -n "$gmp_flags" ] || { echo "ERROR: required header gmp.h (libgmp-dev) is not installed"; exit 1; }
fi
# The same for libcob.h, when the install of cobc does not put it on the path.
if ! printf '#include <libcob.h>\n' | ${CC:-cc} -E -x c - $gmp_flags >/dev/null 2>&1; then
    cobc_dir=$(dirname "$(command -v cobc)")
    for d in "$cobc_dir/../include" /usr/local/include /usr/include /opt/homebrew/include /opt/skybuild-tools/gnucobol-3.2/include; do
        if [ -f "$d/libcob.h" ]; then gmp_flags="$gmp_flags -I $d"; break; fi
    done
fi
# A foreign linker early on PATH (for example a conda ld) cannot resolve the
# libraries that libcob needs. Prefer the system linker when there is one.
ld_flags=""
if [ -x /usr/bin/ld ]; then ld_flags="-Q -B/usr/bin -Q -Wl,-rpath-link,/usr/lib/x86_64-linux-gnu"; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
sh "$root/cobol/tests/gen_cases.sh" "$root" "$work"
cobc -x -free $gmp_flags -Wall -Wno-others -fstatic-call $ld_flags -I "$root/cobol/copybooks" \
    -o "$work/replay" "$root/cobol/tests/replay.cob" "$lib" -lpthread -ldl -lm
RMFIO_FORMAT_CASES="$work/format.cases" \
RMFIO_UNFORMATTED_CASES="$work/unformatted.cases" \
RMFIO_TABLE_A="$root/tests/data/compare/table_a.txt" \
RMFIO_TABLE_B="$root/tests/data/compare/table_b.txt" \
    "$work/replay"
# The example of the user page must give its printed output.
awk '/^```cobol$/{f=1;next} /^```$/{f=0} f' "$root/cobol/README.md" > "$work/demo.cob"
awk '/^Output:$/{o=1} o&&/^```text$/{f=1;next} f&&/^```$/{exit} f' "$root/cobol/README.md" > "$work/demo.want"
cobc -x -free $gmp_flags -fstatic-call $ld_flags -I "$root/cobol/copybooks" \
    -o "$work/demo" "$work/demo.cob" "$lib" -lpthread -ldl -lm
"$work/demo" > "$work/demo.got"
cmp "$work/demo.got" "$work/demo.want" || { echo "cobol/README.md: example output differs"; exit 1; }
