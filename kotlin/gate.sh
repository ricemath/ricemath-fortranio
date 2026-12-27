#!/usr/bin/env bash
# Gate of the Kotlin package: builds the C library and the Java classes, compiles the Kotlin
# package and its tests, replays the data of tests/data, and runs the example of kotlin/README.md.
set -euo pipefail
here=${BASH_SOURCE[0]}; case $here in */*) ;; *) here=./$here ;; esac
cd "${here%/*}/.."
echo "== Kotlin package (over the Java package)"
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java; do
    command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed"; exit 1; }
done
kotlinc_dir=$(dirname "$(readlink -f "$(command -v kotlinc)")")
stdlib="$kotlinc_dir/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "ERROR: kotlin-stdlib.jar is not in $kotlinc_dir/../lib"; exit 1; }
stdlib=$(readlink -f "$stdlib")

nice -n 10 cargo build --release --offline --locked -p ricemath-fortranio-capi
lib="$PWD/target/release/libricemath_fortranio_capi.so"
[ -f "$lib" ] || { echo "ERROR: $lib was not built"; exit 1; }

# The replay data is the committed data of tests/data, as for the Java step of tools/gate.sh.
out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/main" "$out/test" "$out/page" "$out/neg"
javac --release 22 -d "$out/java" $(find java/src/main/java -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/main" $(find kotlin/src/main/kotlin -name '*.kt')
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/test" $(find kotlin/src/test/kotlin -name '*.kt')

run() {
    java --enable-native-access=ALL-UNNAMED -Dricemath.fortranio.lib="$lib" "$@"
}
cp_all="$out/test:$out/main:$out/java:$stdlib"
for name in coverage replay errors page; do
    run -cp "$cp_all" TestMainKt "$name"
done

# The coverage test must fail and name a function that has no wrapper and no reason.
{ cat capi/include/ricemath_fortranio.h; echo "int32_t rm_fortranio_zz_bulk_probe(void);"; } > "$out/neg/probe.h"
if run -cp "$cp_all" TestMainKt coverage "$out/neg/probe.h" >"$out/neg/log" 2>&1; then
    echo "ERROR: the coverage test did not fail for a function with no wrapper"; exit 1
fi
grep -q "rm_fortranio_zz_bulk_probe" "$out/neg/log" || { echo "ERROR: the coverage test did not name the function"; exit 1; }

# The example of the page: compile it, run it, compare its output with the page.
python3 -I - "$out/page" <<'EOF2'
"""Extract the Kotlin example and its output from kotlin/README.md."""
import re
import sys
text = open("kotlin/README.md").read()
code = re.search(r"```kotlin\n(.*?)```", text, re.S).group(1)
want = re.search(r"Output:\n\n```text\n(.*?)```", text, re.S).group(1)
open(sys.argv[1] + "/Example.kt", "w").write(code)
open(sys.argv[1] + "/example.want", "w").write(want)
EOF2
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/page" "$out/page/Example.kt"
run -cp "$out/page:$out/main:$out/java:$stdlib" ExampleKt > "$out/page/example.got"
cmp "$out/page/example.got" "$out/page/example.want" || { echo "kotlin/README.md: example output differs"; exit 1; }
echo "Kotlin: tests and example passed"
