#!/usr/bin/env bash
# Builds the files of the npm package @ricemath/fortranio into wasm/js/: the
# wasm32-unknown-unknown module as fortranio.wasm, and the licence files.
# The .wasm copy is git-ignored. Usage: wasm/build-npm.sh [extra cargo arguments]
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/ricemath_fortranio_wasm.wasm" wasm/js/fortranio.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build-npm.sh: wrote wasm/js/fortranio.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
