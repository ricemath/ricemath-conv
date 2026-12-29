#!/usr/bin/env bash
# Build and test the Fortran package against the C library built from capi/.
# Run from the repository root. Needs gfortran and fpm on PATH.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
export PATH="$PATH:$HOME/.local/rlang/bin"
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-conv-capi
export FPM_LDFLAGS="-Wl,--whole-archive $root/target/release/libricemath_conv_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm"
export RICEMATH_CONV_FIXTURES="$root/tests/fixtures"
cd "$root/fortran"
nice -n 10 fpm test
# The documented example prints the text in examples/resample.out.
nice -n 10 fpm run --example resample | grep -v -E '^\[ *[0-9]+%\]' | diff - examples/resample.out
