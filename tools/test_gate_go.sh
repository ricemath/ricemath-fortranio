#!/bin/sh
# Tests of the Go steps of the gate. Run by tools/gate.sh. Cases: gofmt,
# missing-tool, lint, cargo. Each case prints "ok <case>" or stops the run.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() { echo "FAIL $1: $2"; exit 1; }

# gofmt: an unformatted file must fail the gate and must not print GATE GREEN.
mkdir "$work/gofmt"
cp -R "$root/go/." "$work/gofmt/"
printf 'package fortranio\n\nfunc   badlyFormatted( ) {  }\n' > "$work/gofmt/zz_unformatted.go"
if GATE_GO_DIR="$work/gofmt" sh "$root/tools/gate_go.sh" > "$work/gofmt.out" 2>&1; then
    fail gofmt "gate passed with an unformatted file"
fi
grep -q "zz_unformatted.go" "$work/gofmt.out" || fail gofmt "the file is not named"
if tail -n 1 "$work/gofmt.out" | grep -q "GATE GREEN"; then fail gofmt "last line is GATE GREEN"; fi
echo "ok gofmt"

# missing-tool: the message names the tool and the gate stops.
mkdir "$work/bin"
for tool in go gofmt dirname; do
    ln -s "$(command -v "$tool")" "$work/bin/$tool"
done
if PATH="$work/bin" /bin/sh "$root/tools/gate_go.sh" > "$work/missing.out" 2>&1; then
    fail missing-tool "gate passed without golangci-lint"
fi
grep -q "required tool golangci-lint is not installed" "$work/missing.out" || fail missing-tool "message does not name the tool"
echo "ok missing-tool"

# lint: golangci-lint with go/.golangci.yml exits 0.
(cd "$root/go" && golangci-lint run -c .golangci.yml ./...) || fail lint "golangci-lint failed"
echo "ok lint"

# cargo: the workspace metadata is read offline.
cargo metadata --offline --locked --no-deps --format-version 1 --manifest-path "$root/Cargo.toml" > /dev/null || fail cargo "cargo metadata failed"
echo "ok cargo"
