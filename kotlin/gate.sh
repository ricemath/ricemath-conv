#!/usr/bin/env bash
# The Kotlin gate: wrapper files, tests and the example of the page.
set -euo pipefail
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() { echo "Kotlin gate: $*" >&2; exit 1; }

command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlin_home="$(dirname "$(readlink -f "$(command -v kotlinc)")")/.."
stdlib="$kotlin_home/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_home/lib"

echo "Kotlin: generated files and page table are current"
python3 -I tools/gen_kotlin.py --check
if grep -q "package: in preparation" kotlin/README.md; then fail "kotlin/README.md is marked in preparation"; fi

echo "Kotlin: C library"
cargo build --release --offline --locked -p ricemath-conv-capi
lib="$PWD/target/release/libricemath_conv_capi.so"
[ -f "$lib" ] || fail "$lib was not built"

echo "Kotlin: compile"
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/example
javac --release 22 -parameters -d target/kotlin/java $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -java-parameters -cp target/kotlin/java -d target/kotlin/classes \
  $(find kotlin/src/main kotlin/src/test -name '*.kt' | sort)

# The replay data is in tests/data and tests/fixtures, as for the Java step; no command writes it.
cp_run="target/kotlin/java:target/kotlin/classes:$stdlib"
for name in coverage replay errors page; do
  echo "Kotlin: test $name"
  java --enable-native-access=ALL-UNNAMED -Dricemath.conv.lib="$lib" \
    -cp "$cp_run" com.ricemath.conv.kotlin.TestMainKt "$name"
done

echo "Kotlin: example of the page"
awk '/^```kotlin$/{f=1;next} /^```$/{if(f){exit}} f' kotlin/README.md > target/kotlin/Example.kt
awk '/^Output:$/{o=1} o&&/^```text$/{f=1;next} f&&/^```$/{exit} f' kotlin/README.md > target/kotlin/expected.txt
[ -s target/kotlin/Example.kt ] || fail "the page has no Kotlin example"
[ -s target/kotlin/expected.txt ] || fail "the page has no output of the example"
kotlinc -Werror -jvm-target 22 -cp "$cp_run" -d target/kotlin/example target/kotlin/Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.conv.lib="$lib" \
  -cp "$cp_run:target/kotlin/example" ExampleKt > target/kotlin/actual.txt
diff -u target/kotlin/expected.txt target/kotlin/actual.txt || fail "the output of the example differs from the page"
echo "Kotlin: all checks passed"
