#!/bin/sh
# Build and run the COBOL tests.
# Usage: run.sh <repo root> <path of libricemath_fortranio_capi.a>
set -eu
root=$1
lib=$2
command -v cobc >/dev/null 2>&1 || { echo "ERROR: required tool cobc is not installed"; exit 1; }
version=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\..*/\1/p')
[ "${version:-0}" -ge 3 ] || { echo "ERROR: cobc must be GnuCOBOL 3 or later"; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
sh "$root/cobol/tests/gen_cases.sh" "$root" "$work"
cobc -x -free -Wall -Wno-others -fstatic-call -I "$root/cobol/copybooks" \
    -o "$work/replay" "$root/cobol/tests/replay.cob" "$lib" -lpthread -ldl -lm
RMFIO_FORMAT_CASES="$work/format.cases" \
RMFIO_UNFORMATTED_CASES="$work/unformatted.cases" \
RMFIO_TABLE_A="$root/tests/data/compare/table_a.txt" \
RMFIO_TABLE_B="$root/tests/data/compare/table_b.txt" \
    "$work/replay"
# The example of the user page must give its printed output.
awk '/^```cobol$/{f=1;next} /^```$/{f=0} f' "$root/cobol/README.md" > "$work/demo.cob"
awk '/^Output:$/{o=1} o&&/^```text$/{f=1;next} f&&/^```$/{exit} f' "$root/cobol/README.md" > "$work/demo.want"
cobc -x -free -fstatic-call -I "$root/cobol/copybooks" \
    -o "$work/demo" "$work/demo.cob" "$lib" -lpthread -ldl -lm
"$work/demo" > "$work/demo.got"
cmp "$work/demo.got" "$work/demo.want" || { echo "cobol/README.md: example output differs"; exit 1; }
