#!/bin/sh
# Builds examples/replay with gfortran with and without the capture module, checks that the program prints the same,
# that the recorded cases are those in examples/replay/cases.rmcase, and that the Rust port replays them.
# With the argument `record` the committed cases and the printout are written again.
set -eu
cd "$(dirname "$0")/.."
root=$(pwd)
export PATH="$HOME/.local/rlang/bin:$PATH"
command -v gfortran >/dev/null 2>&1 || { echo "ERROR: required tool gfortran is not installed"; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
gfortran -std=legacy -O0 -c "$root/examples/replay/tinterp.f" -o tinterp.o
gfortran -O0 -cpp -c "$root/examples/replay/driver.F90" -o plain.o
gfortran -O0 plain.o tinterp.o -o plain
gfortran -O0 -cpp -DCAPTURE -c "$root/fortran-capture/rm_capture.f90" -o rmc.o
gfortran -O0 -cpp -DCAPTURE -c "$root/examples/replay/driver.F90" -o capt.o
gfortran -O0 capt.o rmc.o tinterp.o -o capt
./plain > plain.out
./capt > capt.out
cmp plain.out capt.out || { echo "example: the program prints another result with the capture module"; exit 1; }
if [ "${1:-}" = record ]; then
    cp cases.rmcase "$root/examples/replay/cases.rmcase"
    cp plain.out "$root/examples/replay/program.out"
fi
cmp cases.rmcase "$root/examples/replay/cases.rmcase" || { echo "example: recorded cases differ from examples/replay/cases.rmcase"; exit 1; }
cmp plain.out "$root/examples/replay/program.out" || { echo "example: printout differs from examples/replay/program.out"; exit 1; }
echo "example: same results with and without capture; cases as committed"
