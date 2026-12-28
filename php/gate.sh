#!/usr/bin/env bash
# The PHP package: the generated files are current, the library builds, the tests and the example run.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "ERROR: PHP is older than 8.2" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "ERROR: the PHP extension ffi is not loaded" >&2; exit 1; }

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-conv-capi
case "$(uname -s)" in
  Darwin) lib="$PWD/target/release/libricemath_conv_capi.dylib" ;;
  *) lib="$PWD/target/release/libricemath_conv_capi.so" ;;
esac
[ -f "$lib" ] || { echo "ERROR: the C library is missing: $lib" >&2; exit 1; }
mkdir -p target/php/example

# The replay data is the data of the Java step: files of the repository (tests/fixtures, tests/data).
for file in php/src/*.php php/tests/*.php; do php -l "$file" >/dev/null; done

for name in coverage errors loader replay page; do
  RICEMATH_CONV_LIB="$lib" php -d ffi.enable=1 -d error_reporting=E_ALL "php/tests/$name.php"
done
echo "PHP package tests passed"
