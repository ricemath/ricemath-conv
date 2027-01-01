# Check: the gate scripts of Kotlin, PHP, Swift and Visual Basic stop with "MISSING TOOL: <tool>"
# and status 1 when their tool is not installed, and none of them prints a skipped check.
# Run alone: bash -c 'set -euo pipefail; . ./tools/gate.d/64-language-gate-tools.sh'
bin="target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done
bin_abs="$PWD/$bin"
red=0
for entry in kotlin/gate.sh:kotlinc php/gate.sh:php swift/gate.sh:swift vb/gate.sh:dotnet; do
  script=${entry%%:*}
  tool=${entry#*:}
  status=0
  out=$(env PATH="$bin_abs" bash "$script" 2>&1) || status=$?
  if [ "$status" -ne 1 ]; then
    echo "language gate tools: $script ends with status $status without $tool, want 1" >&2
    red=1
  fi
  if ! grep -qxF "MISSING TOOL: $tool" <<< "$out"; then
    echo "language gate tools: $script does not print the line MISSING TOOL: $tool" >&2
    red=1
  fi
  if grep -q 'S[K]IPPED' "$script"; then
    echo "language gate tools: $script has the word of a skipped check" >&2
    red=1
  fi
done
if [ "$red" -ne 0 ]; then
  exit 1
fi
echo "language gate tools: the four gate scripts stop with MISSING TOOL when their tool is not installed"
