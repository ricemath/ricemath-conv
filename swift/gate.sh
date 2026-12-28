#!/usr/bin/env bash
# The Swift gate: wrapper files, tests and the example of the page.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() { echo "Swift gate: $*" >&2; exit 1; }

echo "Swift: generated files and page table are current"
python3 -I tools/gen_swift.py --check
if grep -q "package: in preparation" swift/README.md; then fail "swift/README.md is marked in preparation"; fi

echo "Swift: C library"
cargo build --release --offline --locked -p ricemath-conv-capi
release="$PWD/target/release"
[ -f "$release/libricemath_conv_capi.so" ] || fail "$release/libricemath_conv_capi.so was not built"

# The replay data is in tests/data and tests/fixtures, as for the Java step; no command writes it.
mkdir -p target/swift
flags=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L"$release" -Xlinker -rpath -Xlinker "$release")

echo "Swift: test"
swift test "${flags[@]}" 2>&1 | tee target/swift/test.log
count="$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\?, with.*/\1/p' target/swift/test.log | tail -n 1)"
[ -n "$count" ] && [ "$count" -gt 0 ] || fail "no XCTest test was executed"
grep -q "with 0 failures" target/swift/test.log || fail "a test failed"
if grep -q "skipped" target/swift/test.log; then fail "a test was skipped"; fi

echo "Swift: example of the page"
awk '/^```swift$/{n++; if(n==2){f=1;next}} /^```$/{if(f){exit}} f' swift/README.md > target/swift/page-example.swift
awk '/^Output:$/{o=1} o&&/^```text$/{f=1;next} f&&/^```$/{exit} f' swift/README.md > target/swift/expected.txt
[ -s target/swift/page-example.swift ] || fail "the page has no Swift example"
[ -s target/swift/expected.txt ] || fail "the page has no output of the example"
diff -u target/swift/page-example.swift swift/Sources/RiceMathConvExample/main.swift \
  || fail "the example of the page differs from the example program"
swift build "${flags[@]}" --product RiceMathConvExample
"$PWD/target/swift/debug/RiceMathConvExample" > target/swift/actual.txt
diff -u target/swift/expected.txt target/swift/actual.txt || fail "the output of the example differs from the page"
echo "Swift: all checks passed"
