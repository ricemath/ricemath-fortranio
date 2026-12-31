#!/usr/bin/env bash
# Gate of the Swift package: builds the C library, runs the XCTest tests (coverage, replay, errors, four
# threads), runs the example program, and runs the example of swift/README.md against the page.
set -euo pipefail
here=${BASH_SOURCE[0]}; case $here in */*) ;; *) here=./$here ;; esac
cd "${here%/*}/.."
echo "== Swift package (over the C library)"
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

nice -n 10 cargo build -j 2 --release --offline --locked -p ricemath-fortranio-capi
libdir="$PWD/target/release"
[ -f "$libdir/libricemath_fortranio_capi.so" ] || { echo "ERROR: $libdir/libricemath_fortranio_capi.so was not built"; exit 1; }

# The replay data is the committed data of tests/data, as for the Java step of tools/gate.sh.
# No command of that step writes it, so the tests read it from the repository.
[ -f tests/data/numread.out ] || { echo "ERROR: tests/data/numread.out is missing"; exit 1; }

out="$PWD/target/swift"
mkdir -p "$out"
link=(-Xlinker -L"$libdir" -Xlinker -rpath -Xlinker "$libdir")
# Avoid the shared manifest database: concurrent checkouts can lock it even
# when their build directories differ. Keep user directories local as well so
# checks work without writable user caches. Compiler and test warnings stay fatal.
package_options=(--manifest-cache none --cache-path "$out/cache"
    --config-path "$out/config" --security-path "$out/security")
warn=(-Xswiftc -warnings-as-errors)

swift test "${package_options[@]}" --package-path swift --scratch-path "$out" "${warn[@]}" "${link[@]}" >"$out/test.log" 2>&1 || {
    cat "$out/test.log"; echo "ERROR: swift test failed"; exit 1; }
cat "$out/test.log"
if grep -Eq "warning:|skipped" "$out/test.log"; then echo "ERROR: warning or skipped test in the output"; exit 1; fi
executed=$(grep -E "^[[:space:]]*Executed [0-9]+ tests?, with 0 failures" "$out/test.log" | tail -n 1 | sed -E 's/^[[:space:]]*Executed ([0-9]+) test.*/\1/')
[ -n "$executed" ] && [ "$executed" -gt 0 ] || { echo "ERROR: no XCTest test was executed"; exit 1; }
echo "Swift: $executed tests executed"

# The coverage test must fail and name a function that has no wrapper and no reason.
mkdir -p "$out/neg"
{ cat capi/include/ricemath_fortranio.h; echo "int32_t rm_fortranio_zz_bulk_probe(void);"; } > "$out/neg/probe.h"
if RICEMATH_FORTRANIO_HEADER="$out/neg/probe.h" swift test "${package_options[@]}" --package-path swift --scratch-path "$out" \
    --filter CoverageTests "${warn[@]}" "${link[@]}" >"$out/neg/log" 2>&1; then
    echo "ERROR: the coverage test did not fail for a function with no wrapper"; exit 1
fi
grep -q "rm_fortranio_zz_bulk_probe" "$out/neg/log" || { echo "ERROR: the coverage test did not name the function"; exit 1; }

# The example program, then the example of the page: build it, run it, compare its output with the page.
swift build "${package_options[@]}" --package-path swift --scratch-path "$out" --product RiceMathFortranIoExample "${warn[@]}" "${link[@]}"
"$out/debug/RiceMathFortranIoExample" > "$out/example.got"
python3 -I - "$out/page" <<'EOF2'
"""Extract the Swift example and its output from swift/README.md."""
import os
import re
import sys
text = open("swift/README.md").read()
code = re.search(r"```swift\n(.*?)```", text, re.S).group(1)
want = re.search(r"Output:\n\n```text\n(.*?)```", text, re.S).group(1)
root = sys.argv[1]
os.makedirs(root + "/Sources/PageExample", exist_ok=True)
open(root + "/Sources/PageExample/main.swift", "w").write(code)
open(root + "/example.want", "w").write(want)
manifest = f"""// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "PageExample",
    dependencies: [.package(path: "{os.getcwd()}/swift")],
    targets: [
        .executableTarget(
            name: "PageExample",
            dependencies: [.product(name: "RiceMathFortranIo", package: "swift")]
        ),
    ],
    swiftLanguageModes: [.v6]
)
"""
open(root + "/Package.swift", "w").write(manifest)
EOF2
cmp "$out/example.got" "$out/page/example.want" || { echo "swift/README.md: the output of the example program differs"; exit 1; }
swift build "${package_options[@]}" --package-path "$out/page" --scratch-path "$out/page-build" "${warn[@]}" "${link[@]}"
"$out/page-build/debug/PageExample" > "$out/page/example.got"
cmp "$out/page/example.got" "$out/page/example.want" || { echo "swift/README.md: example output differs"; exit 1; }
echo "Swift: tests and example passed"
