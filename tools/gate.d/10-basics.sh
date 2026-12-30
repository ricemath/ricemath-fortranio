step "Basics: files, versions, workflows, links, SBOM, pkg-config"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
basics_work=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-fortranio-capi "$basics_work/capi.cdx.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$basics_work/capi.cdx.json"
basics_pkg="$basics_work/pkg"
mkdir -p "$basics_pkg/include" "$basics_pkg/lib"
cp capi/include/ricemath_fortranio.h "$basics_pkg/include/"
cp "$target_dir/debug/libricemath_fortranio_capi.so" "$basics_pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_pkg" ricemath_fortranio_capi
basics_flags=$(PKG_CONFIG_PATH="$basics_pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_fortranio_capi)
# shellcheck disable=SC2086
cc -std=c99 -Wall -Wextra -Werror capi/tests/smoke.c $basics_flags -lm -o "$basics_work/smoke"
LD_LIBRARY_PATH="$basics_pkg/lib" "$basics_work/smoke"
rm -rf "$basics_work"
