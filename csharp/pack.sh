#!/usr/bin/env bash
# Pack native libraries, check the package, then replay from a local package source.
# Usage: csharp/pack.sh [native-dir], containing <rid>/native/<library file>.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/target/csharp"
command -v dotnet >/dev/null 2>&1 || { echo "csharp/pack.sh: required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
unset RICEMATH_FORTRANIO_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$version" ] || { echo "csharp/pack.sh: no version in Cargo.toml" >&2; exit 1; }
proj_version=$(sed -n 's|.*<Version>\(.*\)</Version>.*|\1|p' csharp/src/RiceMath.FortranIo.csproj)
[ "$proj_version" = "$version" ] || { echo "csharp/pack.sh: csproj version $proj_version differs from Cargo.toml $version" >&2; exit 1; }

native="${1:-}"
if [ -z "$native" ]; then
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) rid=linux-x64; file=libricemath_fortranio_capi.so ;;
    Linux-aarch64|Linux-arm64) rid=linux-arm64; file=libricemath_fortranio_capi.so ;;
    Darwin-x86_64) rid=osx-x64; file=libricemath_fortranio_capi.dylib ;;
    Darwin-arm64) rid=osx-arm64; file=libricemath_fortranio_capi.dylib ;;
    MINGW*-x86_64|MSYS*-x86_64) rid=win-x64; file=ricemath_fortranio_capi.dll ;;
    *) echo "csharp/pack.sh: unknown platform $(uname -s)-$(uname -m)" >&2; exit 1 ;;
  esac
  [ -f "target/release/$file" ] || { echo "csharp/pack.sh: build the C library first (target/release/$file)" >&2; exit 1; }
  native="$out/native"
  python3 -I - "$native" <<'PY'
import shutil
import sys
shutil.rmtree(sys.argv[1], ignore_errors=True)
PY
  mkdir -p "$native/$rid/native"
  cp "target/release/$file" "$native/$rid/native/"
fi
native="$(cd "$native" && pwd)"

python3 -I - "$out" <<'PY'
import pathlib
import shutil
import sys
out = pathlib.Path(sys.argv[1])
for name in ("pkg", "pkgtest", "pkgcache"):
    shutil.rmtree(out / name, ignore_errors=True)
(out / "pkg").mkdir(parents=True)
(out / "pkgtest").mkdir()
PY
dotnet pack csharp/src/RiceMath.FortranIo.csproj -c Release --source "$out/pkg" -p:NativeDir="$native/" -p:PackageOutputPath="$out/pkg" -warnaserror
nupkg="$out/pkg/RiceMath.FortranIo.$version.nupkg"
[ -f "$nupkg" ] || { echo "csharp/pack.sh: $nupkg was not made" >&2; exit 1; }

# Check actual metadata and compare the native bytes, not just their names.
python3 -I - "$nupkg" "$version" "$native" <<'PY'
import pathlib
import sys
import xml.etree.ElementTree as ET
import zipfile

package, version, native = sys.argv[1:]
def need(condition, message):
    if not condition:
        sys.exit("csharp/pack.sh: package check failed: " + message)

with zipfile.ZipFile(package) as archive:
    names = archive.namelist()
    spec = ET.fromstring(archive.read(next(n for n in names if n.endswith(".nuspec"))))
    ns = {"n": spec.tag.partition("}")[0].removeprefix("{")}
    metadata = spec.find("n:metadata", ns)
    for key, value in {
        "id": "RiceMath.FortranIo", "version": version, "authors": "Kevin J. Rice",
        "license": "MIT OR Apache-2.0",
        "readme": "README.md",
    }.items():
        need(metadata.findtext("n:" + key, namespaces=ns) == value, key)
    need(metadata.findtext("n:projectUrl", namespaces=ns).rstrip("/") == "https://ricemath.com", "project url")
    need(metadata.find("n:license", ns).get("type") == "expression", "licence expression")
    need(metadata.find("n:repository", ns).get("url") == "https://github.com/ricemath/ricemath-fortranio", "repository url")
    need(bool(metadata.findtext("n:description", namespaces=ns)), "description")
    need(bool(metadata.findtext("n:tags", namespaces=ns)), "tags")
    need(not spec.findall(".//n:dependency", ns), "no package dependency")
    need(archive.read("README.md") == pathlib.Path("csharp/README.md").read_bytes(), "readme")
    need("lib/net10.0/RiceMath.FortranIo.xml" in names, "XML documentation")
    expected = set()
    libraries = {
        "linux-x64": "libricemath_fortranio_capi.so",
        "linux-arm64": "libricemath_fortranio_capi.so",
        "osx-x64": "libricemath_fortranio_capi.dylib",
        "osx-arm64": "libricemath_fortranio_capi.dylib",
        "win-x64": "ricemath_fortranio_capi.dll",
    }
    for directory in pathlib.Path(native).iterdir():
        need(directory.name in libraries and directory.is_dir(), "supported RID: " + directory.name)
        files = list((directory / "native").iterdir())
        need(len(files) == 1 and files[0].name == libraries[directory.name], "one native library: " + directory.name)
        source = files[0]
        name = "runtimes/" + source.relative_to(native).as_posix()
        expected.add(name)
        need(name in names and archive.read(name) == source.read_bytes(), name)
    need(bool(expected), "at least one native library")
    need({n for n in names if n.startswith("runtimes/")} == expected, "exact native file set")
print("NuGet package: metadata, readme, native files and version " + version + " agree")
PY

# Reuse this repository's replay of tests/data, header coverage and README example.
cp csharp/tests/*.cs "$out/pkgtest/"
cat > "$out/pkgtest/PackageReplay.csproj" <<XML
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <AssemblyName>RiceMath.FortranIo.PackageTests</AssemblyName>
    <RootNamespace>RiceMath.FortranIo.Tests</RootNamespace>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>disable</ImplicitUsings>
    <LangVersion>latest</LangVersion>
    <AllowUnsafeBlocks>true</AllowUnsafeBlocks>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <RestorePackagesPath>$out/pkgcache</RestorePackagesPath>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="RiceMath.FortranIo" Version="$version" />
  </ItemGroup>
</Project>
XML
dotnet restore "$out/pkgtest" --source "$out/pkg"
dotnet build "$out/pkgtest" --no-restore -o "$out/pkgtest/out"
dotnet "$out/pkgtest/out/RiceMath.FortranIo.PackageTests.dll"
