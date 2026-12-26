#!/bin/sh
# Fails when git tracks a compiled file: such files differ by computer and make merges conflict.
set -eu
cd "$(dirname "$0")/.."
tracked=$(git ls-files | grep -E '\.(so|dylib|dll|o|a|mex|mexa64|mexw64|pyd)$' || true)
if [ -n "$tracked" ]; then
    echo "ERROR: git tracks compiled files (remove them from git; the build makes them):"
    echo "$tracked"
    exit 1
fi
echo "no compiled file is tracked by git"
