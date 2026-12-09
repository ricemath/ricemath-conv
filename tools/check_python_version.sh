#!/usr/bin/env bash
# check_python_version.sh [CARGO_TOML [PYPROJECT]]: fail when `version` in python/pyproject.toml
# differs from `version` in the root Cargo.toml.
set -euo pipefail
cargo_toml=${1:-Cargo.toml}
pyproject=${2:-python/pyproject.toml}
# first `version = "x"` line of a file (the package or project table comes first)
first_version() { sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$1" | head -n 1; }
crate=$(first_version "$cargo_toml")
py=$(first_version "$pyproject")
[ -n "$crate" ] || { echo "check_python_version: no version in $cargo_toml" >&2; exit 1; }
[ -n "$py" ] || { echo "check_python_version: no version in $pyproject" >&2; exit 1; }
if [ "$crate" != "$py" ]; then
  echo "check_python_version: $pyproject has $py but $cargo_toml has $crate" >&2
  exit 1
fi
echo "check_python_version: python version $py equals crate version"
