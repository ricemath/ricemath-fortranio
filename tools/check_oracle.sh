#!/bin/sh
# Compile each Fortran program of tests/oracle/ again and compare its output with tests/data/<name>.out.
# A program with a file tests/oracle/<name>.variants is compiled once for each line "<suffix> <flags>" of that
# file; its output goes to tests/data/<name>_<suffix>.out.
# When the main version of gfortran differs from the one in tests/data/VERSION, a difference is printed
# and does not fail the check.
set -eu
cd "$(dirname "$0")/.."
root=$(pwd)
export PATH="$HOME/.local/rlang/bin:$PATH"
command -v gfortran >/dev/null 2>&1 || { echo "ERROR: required tool gfortran is not installed"; exit 1; }
have=$(gfortran -dumpversion | cut -d. -f1)
want=$(cut -d. -f1 tests/data/VERSION)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
status=0

# check <name> <label> <expected file> <flags>
check() {
    name=$1; label=$2; expected=$3; flags=$4
    # shellcheck disable=SC2086
    gfortran -std=gnu -O0 $flags "$root/tests/oracle/$name.f90" -o "$work/$name"
    (cd "$work" && "./$name" > "$work/$label.out")
    if cmp -s "$work/$label.out" "$expected"; then
        echo "oracle $label: same output"
    elif [ "$have" = "$want" ]; then
        echo "oracle $label: OUTPUT DIFFERS"
        diff "$expected" "$work/$label.out" | head -20 || true
        status=1
    else
        echo "oracle $label: output differs (gfortran $have, data from $want); not an error"
        diff "$expected" "$work/$label.out" | head -20 || true
    fi
}

for src in tests/oracle/*.f90; do
    name=$(basename "$src" .f90)
    if [ -f "tests/oracle/$name.variants" ]; then
        while read -r suffix flags; do
            [ -n "$suffix" ] || continue
            check "$name" "${name}_$suffix" "$root/tests/data/${name}_$suffix.out" "$flags"
        done < "tests/oracle/$name.variants"
    else
        check "$name" "$name" "$root/tests/data/$name.out" ""
    fi
done
exit $status
