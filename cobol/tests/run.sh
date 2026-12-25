#!/usr/bin/env bash
set -euo pipefail
mkdir -p target/cobol
for source in functions replay-exact replay-values replay-resample replay-peaks uncertainty; do
  nice -n 10 cobc -x -free -I cobol/copy "cobol/tests/$source.cob" \
    cobol/src/float_args.c -I capi/include target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o "target/cobol/$source"
done
bash cobol/tests/prepare.sh tests/fixtures target/cobol
(cd target/cobol && ./functions && ./replay-exact exact.txt && ./replay-values values.txt && ./replay-resample resample.txt && ./replay-peaks peaks.txt && ./uncertainty)
