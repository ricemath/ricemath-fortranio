echo "== Language gate scripts stop when their tool is missing"
# Each script of the four languages must end with status 1 and name its tool when that tool is not on the PATH.
lang_bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$lang_bin"
for lang_prog in bash dirname readlink; do
    ln -sf "$(command -v "$lang_prog")" "$lang_bin/$lang_prog"
done
lang_fail=0
for lang_case in kotlin:kotlinc php:php swift:swift vb:dotnet; do
    lang_dir=${lang_case%%:*}
    lang_tool=${lang_case#*:}
    lang_status=0
    lang_out=$(PATH="$lang_bin" bash "$PWD/$lang_dir/gate.sh" 2>&1) || lang_status=$?
    if [ "$lang_status" -ne 1 ]; then
        echo "FAIL: $lang_dir/gate.sh ends with status $lang_status, expected 1 when $lang_tool is missing" >&2
        lang_fail=1
    fi
    if ! printf '%s\n' "$lang_out" | grep -Fxq "MISSING TOOL: $lang_tool"; then
        echo "FAIL: $lang_dir/gate.sh does not print the line MISSING TOOL: $lang_tool" >&2
        lang_fail=1
    fi
done
for lang_script in kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; do
    if grep -n 'S[K]IPPED' "$lang_script"; then
        echo "FAIL: $lang_script has a skipped-check line" >&2
        lang_fail=1
    fi
done
[ "$lang_fail" -eq 0 ] || exit 1
echo "language gate scripts stop on a missing tool: all four correct"
