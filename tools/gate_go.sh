#!/bin/sh
# Go steps of the gate: gofmt, go vet, golangci-lint, go test -race (this run
# includes the coverage test and the fixture replay). Offline. A missing tool
# stops the run; no step is skipped. Set GATE_GO_DIR to check another copy of go/.
set -eu
for tool in go gofmt golangci-lint dirname; do
    command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed"; exit 1; }
done
cd "$(dirname "$0")/.."
export GOTOOLCHAIN=local GOFLAGS=-mod=readonly GOPROXY=off
go_dir=${GATE_GO_DIR:-go}
cd "$go_dir"
echo "== Go port: gofmt"
unformatted=$(gofmt -l .)
if [ -n "$unformatted" ]; then
    echo "gofmt: these files are not formatted:"
    echo "$unformatted"
    exit 1
fi
echo "== Go port: go vet"
nice -n 10 go vet ./...
echo "== Go port: golangci-lint"
nice -n 10 golangci-lint run -c .golangci.yml ./...
echo "== Go port: go test -race"
nice -n 10 go test -race -count=1 ./...
