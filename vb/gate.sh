#!/usr/bin/env bash
# The Visual Basic gate: tests and the example of the page, over the C# assembly.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() { echo "Visual Basic gate: $*" >&2; exit 1; }

if grep -q "package: in preparation" vb/README.md; then fail "vb/README.md is marked in preparation"; fi

echo "Visual Basic: C library"
cargo build --release --offline --locked -p ricemath-conv-capi
lib="$PWD/target/release/libricemath_conv_capi.so"
[ -f "$lib" ] || fail "$lib was not built"

# The replay data is in tests/data and tests/fixtures, as for the C# step; no command writes it.
mkdir -p target/vb
rm -rf target/vb/nosrc
mkdir -p target/vb/nosrc
src="$PWD/target/vb/nosrc"

echo "Visual Basic: example of the page"
awk '/^```vb$/{f=1;next} /^```$/{if(f){exit}} f' vb/README.md > target/vb/page-example.vb
awk '/^Output:$/{o=1} o&&/^```text$/{f=1;next} f&&/^```$/{exit} f' vb/README.md > target/vb/expected.txt
[ -s target/vb/page-example.vb ] || fail "the page has no Visual Basic example"
[ -s target/vb/expected.txt ] || fail "the page has no output of the example"
diff -u target/vb/page-example.vb vb/example/Program.vb || fail "vb/example/Program.vb differs from the example of the page"

echo "Visual Basic: restore without a package source, build with warnings as errors"
for project in vb/example/Example.vbproj vb/tests/RiceMath.Conv.Vb.Tests.vbproj; do
  dotnet restore "$project" -nologo "-p:RestoreSources=$src"
  dotnet build "$project" -c Release --no-restore -warnaserror -nologo
done

echo "Visual Basic: tests"
RICEMATH_CONV_LIB="$lib" dotnet run --no-build -c Release --project vb/tests/RiceMath.Conv.Vb.Tests.vbproj

echo "Visual Basic: run the example"
RICEMATH_CONV_LIB="$lib" dotnet run --no-build -c Release --project vb/example/Example.vbproj > target/vb/actual.txt
diff -u target/vb/expected.txt target/vb/actual.txt || fail "the output of the example differs from the page"
echo "Visual Basic: all checks passed"
