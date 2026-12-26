#!/bin/sh
# Make the case files of the COBOL tests from the fixtures in tests/data/.
# Usage: gen_cases.sh <repo root> <output folder>
set -eu
root=$1
out=$2
# One case per 40 single-value I4 or R8 rows of fmtwrite.out.
# Columns: format (24), kind (2), read-back flag (1), value (20), expected text.
# An R8 value is its 8 bytes in little-endian hex.
awk -F'|' '
function le(h,   i, r) { r = ""; for (i = 15; i >= 1; i -= 2) r = r substr(h, i, 2); return r }
NF == 4 && $3 == "1" && $2 ~ /^(I4|R8):/ && $2 !~ /;/ && $4 !~ /\*/ && length($4) <= 60 {
    n++
    if (n % 40 != 0) next
    split($2, v, ":")
    val = (v[1] == "R8") ? le(v[2]) : v[2]
    flag = ($1 ~ /^[IF][0-9]/ && $1 !~ /\.0$/ && $1 !~ /^F0/) ? "Y" : "N"
    printf "%-24s%-2s%s%-20s%s\n", $1, substr(v[1], 1, 2), flag, val, $4
}' "$root/tests/data/fmtwrite.out" > "$out/format.cases"
# One F line per unformatted variant (marker, endian, file bytes in hex),
# then one D line per record (hex, empty for an empty record).
for f in "$root"/tests/data/unfmt_m*.out; do
    b=$(basename "$f" .out)
    m=${b#unfmt_m}; m=${m%??}
    case $b in *le) e=0 ;; *) e=1 ;; esac
    awk -v m="$m" -v e="$e" '
    $1 == "FILE" && $2 == "SEQ" { hex = hex $3 }
    $1 == "DATA" && $2 ~ /^S/ { d[++k] = $3 }
    END { printf "F%s%s%s\n", m, e, hex; for (i = 1; i <= k; i++) printf "D%s\n", d[i] }' "$f"
done > "$out/unformatted.cases"
