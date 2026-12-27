#!/usr/bin/env bash
# Gate of the PHP package: generated declarations, syntax, tests, and the example of the page.
set -euo pipefail
here=.
if [[ "${BASH_SOURCE[0]}" == */* ]]; then here="${BASH_SOURCE[0]%/*}"; fi
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "ERROR: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "ERROR: the PHP extension ffi is not loaded"; exit 1; }

echo "== PHP package (FFI over the C library)"
python3 -I tools/gen_php.py --check
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-fortranio-capi
target_dir="${CARGO_TARGET_DIR:-target}"
lib="$PWD/$target_dir/release/libricemath_fortranio_capi.so"
[ -f "$lib" ] || { echo "ERROR: $lib was not built"; exit 1; }

# The replay data is the committed folder tests/data, the same data as the Java step reads.
[ -f tests/data/VERSION ] || { echo "ERROR: tests/data is missing"; exit 1; }

work="$PWD/$target_dir/php/page"
mkdir -p "$work"

while IFS= read -r file; do
    php -l "$file" >/dev/null
done < <(find php/src php/tests -name '*.php' | sort)

export RICEMATH_FORTRANIO_LIB="$lib"
for test_name in coverage replay errors loader; do
    php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr "php/tests/$test_name.php"
done
php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr php/tests/page.php "$work"
echo "PHP gate: ok"
