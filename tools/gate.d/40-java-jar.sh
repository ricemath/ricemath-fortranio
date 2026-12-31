step "Java: one jar with the native library, replay from the jar, pom version"
command -v jar >/dev/null 2>&1 || { echo "ERROR: required tool jar is not installed"; exit 1; }
jar_work=$(mktemp -d)
cargo_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
pom_version=$(python3 -I -c 'import sys, xml.etree.ElementTree as ET; print(ET.parse(sys.argv[1]).getroot().findtext("{*}version"))' java/pom.xml)
[ "$pom_version" = "$cargo_version" ] || { echo "java/pom.xml version $pom_version differs from Cargo.toml $cargo_version"; exit 1; }
jar_platform=$(python3 -I -c 'import platform; m = platform.machine().lower(); print("linux-" + ("aarch64" if m in ("aarch64", "arm64") else "x86_64"))')
mkdir -p "$jar_work/classes" "$jar_work/tests" "$jar_work/stage/native/$jar_platform"
javac --release 22 -Xlint:all -Werror -d "$jar_work/classes" $(find java/src/main/java -name '*.java')
cp "$target_dir/debug/libricemath_fortranio_capi.so" "$jar_work/stage/native/$jar_platform/"
jar --create --file "$jar_work/ricemath-fortranio-$cargo_version.jar" -C "$jar_work/classes" . -C "$jar_work/stage" native
javac --release 22 -Xlint:all -Werror -cp "$jar_work/ricemath-fortranio-$cargo_version.jar" -d "$jar_work/tests" java/src/test/java/Check.java java/src/test/java/ReplayTest.java
env -u RICEMATH_FORTRANIO_LIB -u LD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
    java --enable-native-access=ALL-UNNAMED -cp "$jar_work/ricemath-fortranio-$cargo_version.jar:$jar_work/tests" ReplayTest
rm -rf "$jar_work"
