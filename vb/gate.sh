#!/usr/bin/env bash
# Gate of the Visual Basic package: builds the C library, builds the example and the tests over the
# C# assembly, replays the data of tests/data, and runs the example of vb/README.md.
set -euo pipefail
here=${BASH_SOURCE[0]}; case $here in */*) ;; *) here=./$here ;; esac
cd "${here%/*}/.."
echo "== Visual Basic package (over the C# assembly)"
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_CLI_HOME="${TMPDIR:-/tmp}/dotnet-home-vb-$$"

nice -n 10 cargo build --release --offline --locked -p ricemath-fortranio-capi
lib="$PWD/target/release/libricemath_fortranio_capi.so"
[ -f "$lib" ] || { echo "ERROR: $lib was not built"; exit 1; }

# The replay data is the committed folder tests/data, as for the C# step of tools/gate.sh.
[ -f tests/data/VERSION ] || { echo "ERROR: tests/data is missing"; exit 1; }

out=target/vb
rm -rf "$out/nosrc" "$out/page"
mkdir -p "$out/nosrc" "$out/page"
nosrc="$PWD/$out/nosrc"
for project in vb/example/Example.vbproj vb/tests/RiceMath.FortranIo.Vb.Tests.vbproj; do
    dotnet restore "$project" -p:RestoreSources="$nosrc"
    dotnet build "$project" -c Release --no-restore -warnaserror
done

export RICEMATH_FORTRANIO_LIB="$lib"
dotnet "$out/bin/RiceMath.FortranIo.Vb.Tests/Release/net10.0/RiceMath.FortranIo.Vb.Tests.dll"

# The example of the page: it is the file vb/example/Program.vb, and its output is the output of the page.
python3 -I - "$out/page" <<'EOF2'
"""Extract the Visual Basic example and its output from vb/README.md."""
import re
import sys
text = open("vb/README.md").read()
code = re.search(r"```vb\n(.*?)```", text, re.S).group(1)
want = re.search(r"Output:\n\n```text\n(.*?)```", text, re.S).group(1)
open(sys.argv[1] + "/Program.vb", "w").write(code)
open(sys.argv[1] + "/example.want", "w").write(want)
EOF2
cmp "$out/page/Program.vb" vb/example/Program.vb || { echo "vb/README.md: example differs from vb/example/Program.vb"; exit 1; }
dotnet "$out/bin/Example/Release/net10.0/Example.dll" > "$out/page/example.got"
cmp "$out/page/example.got" "$out/page/example.want" || { echo "vb/README.md: example output differs"; exit 1; }
echo "Visual Basic: tests and example passed"
