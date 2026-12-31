#!/bin/sh
# All checks are offline. Run from any directory.
set -eu
step() { printf '\n== %s\n' "$1"; }
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE sh -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
export RUSTUP_AUTO_INSTALL=0
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$HOME/.local/rlang/bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export PATH="$HOME/perl5/bin:$PATH"
command -v gfortran >/dev/null 2>&1 || { echo "ERROR: required tool gfortran is not installed"; exit 1; }
command -v octave >/dev/null 2>&1 || { echo "ERROR: required tool octave is not installed"; exit 1; }
command -v mkoctfile >/dev/null 2>&1 || { echo "ERROR: required tool mkoctfile is not installed"; exit 1; }
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "Made files: compiled files are not tracked"
sh tools/check_no_compiled.sh
step "crates.io package: file list and size"
python3 -I - <<'EOF'
"""crates.io package: only the crate files, the required files, and a small archive."""
import os
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff"}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000
try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True)
except OSError as error:
    sys.exit(f"crates.io package: cargo package --list failed: {error}")
if run.returncode != 0:
    sys.exit("crates.io package: cargo package --list failed:\n" + run.stderr)
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
bad = [p for p in paths if p not in ALLOWED and not p.startswith(("src/", "tests/", "examples/"))]
if bad:
    sys.exit("crates.io package: path not allowed in the package: " + ", ".join(bad))
missing = [p for p in REQUIRED if p not in paths]
if missing:
    sys.exit("crates.io package: required file not in the package: " + ", ".join(missing))
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for p in paths:
            source = "Cargo.toml" if p == "Cargo.toml.orig" else p
            if os.path.isfile(source):
                tar.add(source, arcname=p)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, {size} bytes")
EOF
step "crates.io package: tests run from the unpacked package, with no python3, node or git"
python3 -I - <<'EOF'
"""Pack the crate, unpack it outside the repository, and run `cargo test --offline` there."""
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = os.getcwd()
CRATE = "ricemath-fortranio"
# The offline index does not list the shared number crate at its version: the patch is given here.
PATCH = ["--config", f"patch.crates-io.ricemath-core.path='{repo}/vendor/generated/num-core'"]
run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *PATCH],
                     capture_output=True, text=True)
if run.returncode != 0:
    sys.exit("package test: cargo package failed:\n" + run.stdout + run.stderr)
crates = glob.glob(os.path.join(repo, "target", "package", CRATE + "-*.crate"))
if len(crates) != 1:
    sys.exit(f"package test: expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="fortranio-package-test-")
try:
    unpacked = os.path.join(work, "unpacked")
    bin_dir = os.path.join(work, "bin")
    os.mkdir(unpacked)
    os.mkdir(bin_dir)
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(unpacked, filter="data")
    roots = glob.glob(os.path.join(unpacked, CRATE + "-*"))
    if len(roots) != 1:
        sys.exit("package test: the .crate file has no single top folder")
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bin_dir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bin_dir, tool)
        with open(path, "w") as script:
            script.write(f"#!/bin/sh\necho '{tool}: not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bin_dir
    env["CARGO_TARGET_DIR"] = os.path.join(repo, "target", "package-test")
    test = subprocess.run(["cargo", "test", "--offline", *PATCH], cwd=roots[0], env=env,
                          capture_output=True, text=True)
    if test.returncode != 0:
        print(test.stdout)
        print(test.stderr)
        sys.exit("package test: cargo test failed in the unpacked package")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        sys.exit("package test: no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
EOF
step "bibliography register"
python3 -I tools/bibliography.py --check
python3 -I tools/gen_go_tables.py --check
step "release files"
python3 -I tools/check_release.py
step "third-party licence texts in NOTICE"
python3 -I tools/third_party_notices.py --check
step "oracle"
sh tools/check_oracle.sh
step "lint standard v1"
command -v ruff >/dev/null 2>&1 || { echo "ERROR: required tool ruff is not installed"; exit 1; }
python3 -I tools/lint/check_lints.py
ruff check --no-cache --config tools/lint/ruff-baseline.toml tools tests
nice -n 10 cargo fmt --all --check
for features in "" "std" "std,datcom"; do
step "cargo clippy and test: features ${features:-none}"
    nice -n 10 cargo clippy --offline --locked -j 2 --all-targets --features "$features" -- -D warnings
    nice -n 10 cargo test --offline --locked -j 2 --features "$features"
done
step "no_std build for a target without the standard library"
if ! rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
    echo "ERROR: required rust target thumbv7em-none-eabihf is not installed"; exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 --lib --no-default-features --target thumbv7em-none-eabihf
step "validation report"
python3 -I tools/validation_report.py --check
step "example: capture and replay"
sh tools/check_example.sh
step "cargo clippy and test: command line tool"
nice -n 10 cargo clippy --offline --locked -j 2 -p fortranio-compare --all-targets -- -D warnings
nice -n 10 cargo test --offline --locked -j 2 -p fortranio-compare
step "C library"
python3 -I tools/gen_capi.py --check
nice -n 10 cargo clippy --offline --locked -j 2 -p ricemath-fortranio-capi --all-targets -- -D warnings
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-fortranio-capi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-fortranio-capi
target_dir=$(cargo metadata --offline --locked --no-deps --format-version 1 | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
capi_work=$(mktemp -d)
trap 'rm -rf "$capi_work"' EXIT
cc -std=c99 -Wall -Wextra -Werror -Icapi/include capi/tests/smoke.c "$target_dir/debug/libricemath_fortranio_capi.a" \
    -lpthread -ldl -lm -o "$capi_work/smoke"
"$capi_work/smoke"
python3 -I - "$capi_work" <<'EOF2'
"""Extract the C example and its output from docs/c-api.md."""
import re
import sys
text = open("docs/c-api.md").read()
code = re.search(r"```c\n(.*?)```", text, re.S).group(1)
want = re.search(r"Output:\n\n```text\n(.*?)```", text, re.S).group(1)
open(sys.argv[1] + "/example.c", "w").write(code)
open(sys.argv[1] + "/example.want", "w").write(want)
EOF2
cc -std=c99 -Wall -Wextra -Werror -Icapi/include "$capi_work/example.c" "$target_dir/debug/libricemath_fortranio_capi.a" \
    -lpthread -ldl -lm -o "$capi_work/example"
"$capi_work/example" > "$capi_work/example.got"
cmp "$capi_work/example.got" "$capi_work/example.want" || { echo "docs/c-api.md: example output differs"; exit 1; }
step "MATLAB: Octave package"
python3 -I tools/gen_matlab.py --check
CFLAGS="-fno-lto" LDFLAGS="-fno-lto" mkoctfile --mex -Wall -Icapi/include matlab/src/ricemath_fortranio_mex.c "$target_dir/debug/libricemath_fortranio_capi.a" \
    -lpthread -ldl -lm -o "$capi_work/ricemath_fortranio_mex.mex"
octave --no-gui --norc --eval "addpath('matlab/tests'); run_tests('$capi_work', pwd)"
step "XLL: Excel add-in (Rust cdylib)"
nice -n 10 cargo fmt --all --check
nice -n 10 cargo clippy --offline --locked -j 2 -p ricemath-fortranio-xll --all-targets -- -D warnings
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-fortranio-xll
if ! rustup target list --installed 2>/dev/null | grep -qx x86_64-pc-windows-gnu; then
    echo "ERROR: required rust target x86_64-pc-windows-gnu is not installed"; exit 1
fi
command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1 || { echo "ERROR: required tool x86_64-w64-mingw32-gcc is not installed"; exit 1; }
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-fortranio-xll --target x86_64-pc-windows-gnu
step "WebAssembly: npm package"
nice -n 10 cargo clippy --offline --locked -j 2 -p ricemath-fortranio-wasm --all-targets -- -D warnings
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-fortranio-wasm
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-fortranio-wasm --target wasm32-unknown-unknown --release
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_fortranio_wasm.wasm" wasm/js/fortranio.wasm
command -v tsc >/dev/null 2>&1 || { echo "ERROR: required tool tsc is not installed"; exit 1; }
tsc -p wasm/js/tsconfig.json
for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do cmp "$licence" "wasm/js/$licence"; done
node wasm/js/test/replay.mjs
node wasm/js/test/readme.mjs
step "Excel: add-in (Office.js)"
(
excel_link_created=0
js_tools="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules"
if [ ! -e excel/node_modules ] && [ -d "$js_tools" ]; then
    if [ -L excel/node_modules ]; then unlink excel/node_modules; fi
    ln -s "$js_tools" excel/node_modules
    excel_link_created=1
fi
cleanup_excel_link() {
    if [ "$excel_link_created" -eq 1 ]; then unlink excel/node_modules; fi
}
trap cleanup_excel_link EXIT
node tools/gen_excel.mjs --check
tsc -p excel/tsconfig.json
eslint_bin=eslint
[ -x excel/node_modules/.bin/eslint ] && eslint_bin="$PWD/excel/node_modules/.bin/eslint"
command -v "$eslint_bin" >/dev/null 2>&1 || { echo "ERROR: required tool eslint is not installed"; exit 1; }
eslint_major=$("$eslint_bin" --version | sed 's/^v//; s/\..*//')
[ "${eslint_major:-0}" -ge 9 ] 2>/dev/null || { echo "ERROR: eslint 9 or newer (flat config) is required, found: $("$eslint_bin" --version)"; exit 1; }
(cd excel && node --input-type=module -e "await import('typescript-eslint')" 2>/dev/null) || { echo "ERROR: required node package typescript-eslint is not installed"; exit 1; }
ESLINT_USE_FLAT_CONFIG=true "$eslint_bin" -c excel/eslint.config.mjs excel/src excel/test
node excel/test/coverage.mjs
node excel/test/replay.mjs
node excel/test/readme.mjs
)
step "Python: package"
PYTHONPATH=python RICEMATH_FORTRANIO_LIB="$target_dir/debug/libricemath_fortranio_capi.so" \
    python3 -m unittest discover -s python/tests -v
if command -v ruff >/dev/null 2>&1; then
    ruff check python/
fi
if command -v mypy >/dev/null 2>&1; then
    mypy --config-file python/pyproject.toml python/pyrmathfortranio
fi
step "Python: wheel carries the licence files"
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
wheel_work=$(mktemp -d)
python3 -m pip wheel --no-deps --no-build-isolation -q -w "$wheel_work" python/
python3 -I - "$wheel_work" <<'EOF3'
"""Compare the three licence files in the built wheel with the root files."""
import glob
import sys
import zipfile
wheels = glob.glob(sys.argv[1] + "/*.whl")
if len(wheels) != 1:
    sys.exit(f"wheel: expected one wheel, found {len(wheels)}")
with zipfile.ZipFile(wheels[0]) as archive:
    names = archive.namelist()
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        inside = [n for n in names if n.endswith("/licenses/" + name)]
        if len(inside) != 1:
            sys.exit(f"wheel: {name} is not in the wheel once: {inside}")
        if archive.read(inside[0]) != open(name, "rb").read():
            sys.exit(f"wheel: {name} differs from the root file")
print("wheel: LICENSE-MIT, LICENSE-APACHE and NOTICE equal the root files")
EOF3
rm -rf "$wheel_work" python/build python/*.egg-info python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
step "Fortran: package (fpm over the C library)"
command -v fpm >/dev/null 2>&1 || { echo "ERROR: required tool fpm is not installed"; exit 1; }
(cd fortran && nice -n 10 fpm test --flag "-Wall -Wextra -std=f2008" \
    --link-flag "-Wl,--whole-archive $target_dir/debug/libricemath_fortranio_capi.a -Wl,--no-whole-archive -lpthread -ldl -lm")
step "Perl: package (FFI::Platypus over the C library)"
for tool in perl perlcritic podchecker prove; do
    command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed"; exit 1; }
done
perl -MFFI::Platypus -e1 2>/dev/null || { echo "ERROR: required Perl module FFI::Platypus is not installed"; exit 1; }
for file in perl/lib/Math/RiceMath/FortranIo.pm perl/lib/Math/RiceMath/FortranIo/Error.pm; do
    perl -Iperl/lib -c "$file"
    podchecker "$file"
done
perlcritic --profile perl/.perlcriticrc perl/lib
RICEMATH_FORTRANIO_LIB="$target_dir/debug/libricemath_fortranio_capi.so" prove -Iperl/lib perl/t
step "COBOL: package (GnuCOBOL over the C library)"
command -v cobc >/dev/null 2>&1 || { echo "ERROR: required tool cobc is not installed"; exit 1; }
sh cobol/tests/run.sh . "$target_dir/debug/libricemath_fortranio_capi.a"
step "Java: package (Foreign Function and Memory API over the C library)"
for tool in javac java javadoc; do
    command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed"; exit 1; }
done
java_work=$(mktemp -d)
trap 'rm -rf "$capi_work" "$java_work"' EXIT
java_lib="$target_dir/debug/libricemath_fortranio_capi.so"
mkdir "$java_work/main" "$java_work/test" "$java_work/doc" "$java_work/readme"
javac --release 22 -Xlint:all -Werror -d "$java_work/main" $(find java/src/main/java -name '*.java')
javac --release 22 -Xlint:all -Werror -cp "$java_work/main" -d "$java_work/test" $(find java/src/test/java -name '*.java')
for test_name in CoverageTest ReplayTest ErrorTest ThreadTest; do
    java --enable-native-access=ALL-UNNAMED -Dricemath.fortranio.lib="$java_lib" \
        -cp "$java_work/main:$java_work/test" "$test_name"
done
javadoc -Xdoclint:all -quiet -d "$java_work/doc" $(find java/src/main/java -name '*.java') >"$java_work/javadoc.log" 2>&1 || {
    cat "$java_work/javadoc.log"; exit 1; }
if grep -q "warning" "$java_work/javadoc.log"; then
    cat "$java_work/javadoc.log"; echo "javadoc: warnings found"; exit 1
fi
python3 -I - "$java_work/readme" <<'EOF3'
"""Extract the Java example and its output from java/README.md."""
import re
import sys
text = open("java/README.md").read()
code = re.search(r"```java\n(.*?)```", text, re.S).group(1)
want = re.search(r"Output:\n\n```text\n(.*?)```", text, re.S).group(1)
open(sys.argv[1] + "/Example.java", "w").write(code)
open(sys.argv[1] + "/example.want", "w").write(want)
EOF3
javac --release 22 -Xlint:all -Werror -cp "$java_work/main" -d "$java_work/readme" "$java_work/readme/Example.java"
java --enable-native-access=ALL-UNNAMED -Dricemath.fortranio.lib="$java_lib" \
    -cp "$java_work/main:$java_work/readme" Example > "$java_work/readme/example.got"
cmp "$java_work/readme/example.got" "$java_work/readme/example.want" || { echo "java/README.md: example output differs"; exit 1; }
step "C#: package (RiceMath.FortranIo over the C library)"
command -v dotnet >/dev/null 2>&1 || { echo "ERROR: required tool dotnet is not installed"; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_CLI_HOME="${TMPDIR:-/tmp}/dotnet-home-$$"
for project in csharp/src csharp/tests; do
    dotnet restore "$project" --source "$target_dir/csharp/no-package-source"
done
dotnet build csharp/tests --no-restore -warnaserror
for project in csharp/src csharp/tests; do
    dotnet format "$project" --verify-no-changes --no-restore
done
RICEMATH_FORTRANIO_LIB="$target_dir/debug/libricemath_fortranio_capi.so" \
    dotnet "$target_dir/csharp/bin/RiceMath.FortranIo.Tests/Debug/net10.0/RiceMath.FortranIo.Tests.dll"
step "R: package (.Call wrappers over the C library)"
for tool in Rscript R; do
    command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed"; exit 1; }
done
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' 2>/dev/null || { echo "ERROR: required R package testthat is not installed"; exit 1; }
r_work=$(mktemp -d)
trap 'rm -rf "$capi_work" "$java_work" "$r_work"' EXIT
cp -R r "$r_work/pkg"
mkdir "$r_work/lib"
RICEMATH_FORTRANIO_INCLUDE="$PWD/capi/include" RICEMATH_FORTRANIO_LIBDIR="$target_dir/debug" \
    R CMD INSTALL --no-test-load -l "$r_work/lib" "$r_work/pkg"
R_LIBS="$r_work/lib" RICEMATH_FORTRANIO_DATA="$PWD/tests/data" \
    Rscript -e 'library(testthat); test_dir("r/tests/testthat", package = "rmricefortranio", stop_on_failure = TRUE)'
Rscript -e 'tools::checkRd("r/man/fortranio.Rd")'
RUSTDOCFLAGS="-D warnings" nice -n 10 cargo doc --offline --locked -j 2 --no-deps --all-features
step "Ada: port"
command -v gprbuild >/dev/null 2>&1 || { echo "ERROR: required tool gprbuild is not installed"; exit 1; }
python3 -I tools/gen_ada_tables.py --check
(
    cd ada
    gprbuild -q -p -P tests/ricemath_fortranio_tests.gpr
    ./bin/replay_numbers_and_format ../tests/data
    ./bin/errors_numbers_and_format
    ./bin/replay_list_and_namelist ../tests/data
    ./bin/errors_io_modules
    ./bin/replay_unformatted_and_compare ../tests/data
    ./bin/coverage_and_readme ..
    if gprbuild -q -p -P tests/negative.gpr >/dev/null 2>&1; then
        echo "ada: a source with a warning must fail to build"
        exit 1
    fi
)
ada_work=$(mktemp -d)
trap 'rm -rf "$capi_work" "$java_work" "$r_work" "$ada_work"' EXIT
python3 -I - "$ada_work" <<'EOF4'
"""Extract the Ada example and its output from ada/README.md."""
import re
import sys
text = open("ada/README.md").read()
code = next(c for c in re.findall(r"```ada\n(.*?)```", text, re.S) if "procedure Example" in c)
want = re.search(r"Output:\n\n```text\n(.*?)```", text, re.S).group(1)
open(sys.argv[1] + "/example.adb", "w").write(code)
open(sys.argv[1] + "/example.want", "w").write(want)
EOF4
mkdir "$ada_work/obj"
gnatmake -q -gnatwa -gnatwe -gnat2022 -D "$ada_work/obj" -Iada/src "$ada_work/example.adb" -o "$ada_work/example"
"$ada_work/example" > "$ada_work/example.got"
cmp "$ada_work/example.got" "$ada_work/example.want" || { echo "ada/README.md: example output differs"; exit 1; }
step "Go: port"
sh tools/gate_go.sh
sh tools/test_gate_go.sh
step "Made files: user pages"
python3 -I tools/gen_pages.py --check
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "Kotlin: package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP: package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift: package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic: package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
