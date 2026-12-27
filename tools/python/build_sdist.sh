#!/usr/bin/env bash
# Build the source package without maturin seeing duplicate root licence files.
set -euo pipefail

[ "$#" -eq 1 ] || { echo "usage: $0 OUT_FOLDER" >&2; exit 2; }
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=$1
case "$out" in
  /*) ;;
  *) out="$repo/$out" ;;
esac
mkdir -p "$out"
cd "$repo/python"
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
moved=()
stage=$(mktemp -d)
restore() {
  local name
  for name in "${moved[@]}"; do
    if [ -f "$stage/$name" ]; then
      mv "$stage/$name" "$repo/python/$name"
    fi
  done
  rmdir "$stage"
}
trap restore EXIT
for name in "${licences[@]}"; do
  if [ -f "$repo/python/$name" ]; then
    mv "$repo/python/$name" "$stage/$name"
    moved+=("$name")
  fi
done
"${MATURIN:-maturin}" sdist --out "$out"
