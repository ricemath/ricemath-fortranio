#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders (matlab, perl).
# The linters are small fake programs on a PATH of their own, so the test needs no real tool.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fakebin=$work/bin
repo=$work/repo
mkdir -p "$fakebin" "$repo/tools" "$repo/matlab" "$repo/perl/lib"
# The fake mh_lint fails when matlab/bad.m exists; the other fake linters pass.
printf '#!/bin/sh\n[ ! -e matlab/bad.m ]\n' >"$fakebin/mh_lint"
printf '#!/bin/sh\nexit 0\n' >"$fakebin/perlcritic"
cp "$fakebin/perlcritic" "$fakebin/podchecker"
chmod +x "$fakebin"/*
# Runner-provided tool wrappers can need Python even when the fake linters do not.
for tool in python3 git sh dirname mktemp rm cat cut sort grep touch printf tee test; do
    path=$(command -v "$tool") || { echo "ERROR: required tool $tool is not installed"; exit 1; }
    # Forward to the original path: wrappers may find helper files beside themselves.
    case $path in
        /*) printf '#!/bin/sh\nexec "%s" "$@"\n' "$path" >"$fakebin/$tool"
            chmod +x "$fakebin/$tool" ;;
    esac
done
cp "$here/tools/lint.sh" "$repo/tools/lint.sh"
touch "$repo/matlab/a.m" "$repo/perl/lib/A.pm"
cd "$repo"
git init -q .
git add -A
git -c user.name=t -c user.email=t@example.invalid commit -q -m base
git update-ref refs/remotes/origin/main HEAD
run() { HOME="$work/home" PATH="$fakebin" sh tools/lint.sh "$@" 2>&1; }

# A clean branch names no language.
out=$(run) || { echo "FAIL: clean branch exits non-zero"; exit 1; }
case $out in *"lint: "*) echo "FAIL: clean branch names a language: $out"; exit 1 ;; esac

# A new file that is not in git: only its language is linted.
touch perl/lib/B.pm
out=$(run) || { echo "FAIL: perl change exits non-zero"; exit 1; }
case $out in *"lint: perl is done"*) ;; *) echo "FAIL: perl not linted: $out"; exit 1 ;; esac
case $out in *matlab*) echo "FAIL: matlab linted for a perl change: $out"; exit 1 ;; esac
rm -f perl/lib/B.pm

# A finding: exit 1 and the language is named.
touch matlab/bad.m
git add matlab/bad.m
status=0
out=$(run) || status=$?
[ "$status" -eq 1 ] || { echo "FAIL: finding exits $status, not 1"; exit 1; }
case $out in *"lint: matlab has findings"*) ;; *) echo "FAIL: matlab not named: $out"; exit 1 ;; esac

# A tool that is not installed: the language fails.
rm "$fakebin/mh_lint"
status=0
out=$(run matlab) || status=$?
[ "$status" -eq 1 ] || { echo "FAIL: missing tool exits $status, not 1"; exit 1; }
case $out in *"required tool mh_lint is not installed"*) ;; *) echo "FAIL: missing tool not reported: $out"; exit 1 ;; esac
echo "test_lint: ok"
