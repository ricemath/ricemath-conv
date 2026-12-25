#!/bin/sh
# Make the replay files of the COBOL tests from the repository fixtures.
# Usage: prepare.sh <fixture directory> <output directory>
set -eu
fix=$1
out=$2
mkdir -p "$out"
awk -F'\t' '
function pad(s,   z) { z = "00000000000000000000"; return substr(z, 1, 20 - length(s)) s }
function code(s) {
  if (s == "full" || s == "direct") return "0"
  if (s == "same" || s == "fft") return "1"
  if (s == "valid" || s == "overlap_add") return "2"
  return s
}
/^#/ || $1 == "function" { next }
{
  n = split($2, a, ",")
  line = sprintf("%-20s", $1)
  for (i = 1; i <= 4; i++) line = line pad(i <= n ? code(a[i]) : "0")
  e = ($3 == "-") ? "0" : ($3 ~ /^InvalidInput/ ? "1" : "2")
  v = $4
  if ($1 == "choose_method") v = code(v)
  if (v == "-") v = "0"
  print line e pad(v)
}' "$fix/exact.tsv" > "$out/exact.txt"
awk -F'\t' '
function count(s) { return (s == "empty" || s == "") ? 0 : split(s, t, ",") }
/^#/ || $1 == "function" { next }
$3 != "r" || $9 != "-" || $6 ~ /[a-df-z]/ || $7 ~ /[a-df-z]/ || $10 ~ /[a-df-z]/ { next }
{
  nx = count($6); nk = count($7); no = count($10)
  if (nx > 40 || nk > 40 || no > 130 || $8 > 130) next
  if (nx == 0 || nk == 0) next
  m = ($4 == "same") ? 1 : ($4 == "valid" ? 2 : 0)
  p = ($5 == "-") ? "0" : $5
  gsub(/,/, " ", $6); gsub(/,/, " ", $7); gsub(/,/, " ", $10)
  print $1, m, p, nx, nk, $8, no, $6, $7, $10
}' "$fix/values.tsv" > "$out/values.txt"
# Replay file of the resampling rows (tests/data/resample.tsv, read in place): upfirdn and
# resample_poly in double. Line: name up down nx nh nexp scale x... h... expected...
awk -F'\t' '
function count(s) { return (s == "-") ? 0 : split(s, t, ",") }
/^#/ { next }
$1 != "upfirdn" && $1 != "resample_poly" { next }
{
  nx = count($6); nh = count($7); ne = count($8)
  if (nx > 40 || nh > 40 || ne > 140 || nx == 0 || nh == 0) next
  gsub(/,/, " ", $6); gsub(/,/, " ", $7); gsub(/,/, " ", $8)
  print $1, $3, $4, nx, nh, ne, $9, $6, $7, $8
}' "$fix/../data/resample.tsv" > "$out/resample.txt"
# Replay file of the baseline, peak and noise rows (tests/data/baseline.tsv and
# tests/data/peaks.tsv, read in place), in double. Line: name a b c d nx ny ne x... y... expected...
# The Gaussian rows of find_peaks have closed-form references and stay in the Rust test.
awk -F'\t' '
function count(s) { return (s == "") ? 0 : split(s, t, ",") }
/^#/ { next }
$1 == "find_peaks" && $2 == "gauss" { next }
{
  nx = count($7); ny = count($8); ne = count($9)
  if (nx > 130 || ny > 130 || ne > 130) next
  gsub(/,/, " ", $7); gsub(/,/, " ", $8); gsub(/,/, " ", $9)
  print $1, $3, $4, $5, $6, nx, ny, ne, $7, $8, $9
}' "$fix/../data/baseline.tsv" "$fix/../data/peaks.tsv" > "$out/peaks.txt"
