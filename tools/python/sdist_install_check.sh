#!/usr/bin/env bash
# Install the pyrmathconv source package in a new virtual environment with no built C library,
# then run the replay test on it. Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
repo=$(cd "$(dirname "$0")/../.." && pwd)
folder=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
set -- "$folder"/pyrmathconv-*.tar.gz
[ "$#" -eq 1 ] && [ -f "$1" ] || { echo "expected one pyrmathconv-*.tar.gz in $folder" >&2; exit 1; }
archive=$1
[ -f "$results" ] || { echo "no results file: $results" >&2; exit 1; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
unset RICEMATH_CONV_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"

if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  # maturin is only a program here: build the wheel from the unpacked archive.
  mkdir "$work/src"
  tar -xzf "$archive" -C "$work/src"
  set -- "$work"/src/*/
  (cd "$1" && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/pyrmathconv-*.whl
fi

# Run from an empty folder, so that the source tree of the repository is not on the path.
mkdir "$work/run"
cd "$work/run"
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$site/pyrmathconv/_lib" ]; then
  echo "the install holds pyrmathconv/_lib/: the source package must not hold a built C library" >&2
  exit 1
fi
"$py" -I -c '
import importlib.util, pathlib, pyrmathconv, pyrmathconv._native as n
module = pathlib.Path(importlib.util.find_spec("pyrmathconv._native_pyo3").origin).resolve()
path = n.library_path().resolve()
print(path)
assert path == module, f"the ctypes layer loaded {path}, not {module}"
n.load()
'
RICEMATH_CONV_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
  "$repo/python/tests/test_replay.py" "$repo/python/tests/test_threads_four.py"
echo "SDIST INSTALL OK"
