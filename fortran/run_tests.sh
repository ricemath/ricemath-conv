#!/usr/bin/env bash
# Build and test the Fortran package against the C library built from capi/.
# Run from the repository root. Needs gfortran and fpm on PATH.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
export PATH="$PATH:$HOME/.local/rlang/bin"
cargo build --offline --locked --release -p ricemath-conv-capi
export FPM_LDFLAGS="$root/target/release/libricemath_conv_capi.a -ldl -lpthread -lm"
export RICEMATH_CONV_FIXTURES="$root/tests/fixtures"
cd "$root/fortran"
fpm test
