#!/bin/sh
# Compile each Fortran program of tests/oracle/ again and compare its output with tests/data/<name>.out.
# When the main version of gfortran differs from the one in tests/data/VERSION, a difference is printed
# and does not fail the check.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.local/rlang/bin:$PATH"
command -v gfortran >/dev/null 2>&1 || { echo "ERROR: required tool gfortran is not installed"; exit 1; }
have=$(gfortran -dumpversion | cut -d. -f1)
want=$(cut -d. -f1 tests/data/VERSION)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
status=0
for src in tests/oracle/*.f90; do
    name=$(basename "$src" .f90)
    gfortran -std=gnu -O0 "$src" -o "$work/$name"
    "$work/$name" > "$work/$name.out"
    if cmp -s "$work/$name.out" "tests/data/$name.out"; then
        echo "oracle $name: same output"
    elif [ "$have" = "$want" ]; then
        echo "oracle $name: OUTPUT DIFFERS"
        diff "tests/data/$name.out" "$work/$name.out" | head -20 || true
        status=1
    else
        echo "oracle $name: output differs (gfortran $have, data from $want); not an error"
        diff "tests/data/$name.out" "$work/$name.out" | head -20 || true
    fi
done
exit $status
