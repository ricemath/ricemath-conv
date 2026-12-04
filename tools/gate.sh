#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${BASH_SOURCE[0]%/*}/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [ "$target" = "$1" ]; then return; fi
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy podchecker \
  prove ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required JavaScript package @types/node is not installed"
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required JavaScript package typescript-eslint is not installed"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
shopt -s nullglob
for workflow in .github/workflows/*.yml; do
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses: ]]; then
      if [[ ! "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[[:alnum:]_.-]+/[[:alnum:]_.-]+(/[[:alnum:]_./-]+)?@[[:xdigit:]]{40}[[:space:]]+#[[:space:]]+[^[:space:]].*$ ]]; then
        fail "workflow action must use a full commit hash and tag comment: $workflow: $line"
      fi
    fi
  done < "$workflow"
done
shopt -u nullglob

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }
}

step "Go: build, vet, standard library only (go/)"
if have_go "build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || exit 1
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "formatters"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "linters"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-conv-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
if have nm; then
  grep -E '^[^ /#].*[ *]rm_conv_[a-z0-9_]+\(' capi/include/ricemath_conv.h | grep -oE 'rm_conv_[a-z0-9_]+\(' | tr -d '(' | sort > target/capi/declared.txt
  nm -D --defined-only target/release/libricemath_conv_capi.so | awk '$3 ~ /^rm_conv_/ { print $3 }' | sort > target/capi/exported.txt
  diff -u target/capi/declared.txt target/capi/exported.txt
fi

step "C library: header is valid C99 and C++11"
if have cc; then
  echo '#include "ricemath_conv.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
fi
if have c++; then
  echo '#include "ricemath_conv.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -
fi

step "C library: C99 smoke test"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if have cc; then
  awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o target/capi/example-static
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_conv_capi -lm -o target/capi/example-shared
  target/capi/example-static > target/capi/example.static.out
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example.shared.out
  diff -u target/capi/example.expected target/capi/example.static.out
  diff -u target/capi/example.expected target/capi/example.shared.out
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if have node && rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  mkdir -p target/wasm-example
  cargo build --offline --locked $J --release -p ricemath-conv-wasm --target wasm32-unknown-unknown
  awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' docs/wasm.md > target/wasm-example/expected.txt
  test -s target/wasm-example/expected.txt
  node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm > target/wasm-example/actual.txt
  diff -u target/wasm-example/expected.txt target/wasm-example/actual.txt
else
  echo "SKIPPED: node or the rust target wasm32-unknown-unknown is not installed"
fi

PATH="$PATH:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
mapfile -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
perl_test_syntax_ready=true
if ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Test2::V0 is not installed; Perl test syntax checks"
  perl_test_syntax_ready=false
fi
for f in "${PERL_FILES[@]}"; do
  if [[ "$f" == *.t ]] && ! "$perl_test_syntax_ready"; then continue; fi
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
      if printf '%s\n' "$pod_output" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
    else
      printf '%s\n' "$pod_output"
      exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/\#\#\s*no\s+critic\b/x &&
      !/\#\#\s+no\s+critic\s+\([A-Za-z]\w*(?:::\w+)+\)\s+--\s+\S/x) {
    die "$ARGV:$.: lint exception requires a named policy and a reason\n";
  }
  close ARGV if eof;
' "${PERL_FILES[@]}"
if have perlcritic; then perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"; fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in "${PERL_FILES[@]}"; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
fi

step "Perl: tests under prove"
perl_tests_ready=true
for module in FFI::Platypus=2.00 Test2::V0; do
  if ! perl -M"$module" -e1 >/dev/null 2>&1; then
    echo "SKIPPED: $module is not installed; Perl tests"
    perl_tests_ready=false
  fi
done
if "$perl_tests_ready"; then
  cargo build --offline --locked $J --release -p ricemath-conv-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-conv-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_CONV_LIB="$PWD/target/release/libricemath_conv_capi.so" RICEMATH_CONV_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
perl -ne '
  if (/mh:ignore_style/ && !/mh:ignore_style\s+--\s+\S/ ||
      /pragma\s+Justify/ && !/Justify\([^,]+,\s*"[^"]+",\s*"[^"\s][^"]*"\)/) {
    die "$ARGV:$.: lint exception requires a reason\n";
  }
  close ARGV if eof;
' matlab/src/*.m matlab/tests/*.m matlab/generated/+ricemath/+conv/*.m
if have mh_style; then mh_style matlab/; fi
if have mh_lint; then mh_lint matlab/; fi
if have mh_metric; then mh_metric --ci matlab/; fi

step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
  MATLAB_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer)
  if have gcc; then gcc -std=c99 "${MATLAB_WARN[@]}" "${MATLAB_INC[@]}" -fsyntax-only matlab/src/mex_core.c; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" -i "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-conv-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_conv_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-conv-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_CONV_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
excel_started=$SECONDS

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if have node; then node excel/tools/addin.mjs functions-json --check; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
  else
    echo "SKIPPED: @types/node is not installed; Excel test types"
  fi
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
mapfile -t EXCEL_FILES < <(find excel -type f \( -name '*.ts' -o -name '*.mjs' \) | sort)
perl -ne '
  if (/eslint-disable/ &&
      !m{^\s*// eslint-disable-next-line [\@a-zA-Z0-9_/-]+(?:,\s*[\@a-zA-Z0-9_/-]+)* -- \S.*$}) {
    die "$ARGV:$.: lint exception requires a named rule and a reason\n";
  }
  close ARGV if eof;
' "${EXCEL_FILES[@]}"
if have eslint; then
  if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
  else
    echo "SKIPPED: typescript-eslint is not installed"
  fi
fi
if have prettier; then prettier --config excel/package.json --check excel; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if have node; then node excel/tools/addin.mjs check-manifest; fi
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi

step "Excel: custom functions under Node over the wasm module"
if have node && rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm target/wasm/ricemath_conv_wasm.wasm
  cargo run --offline --locked $J --quiet -p ricemath-conv-wasm --example fixture_results > target/wasm/fixture_results.tsv
  RICEMATH_CONV_WASM="$PWD/target/wasm/ricemath_conv_wasm.wasm" RICEMATH_CONV_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
else
  echo "SKIPPED: node or the rust target wasm32-unknown-unknown is not installed"
fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_started))"

xll_started=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! have "$XLL_CC"; then return 1; fi
  if ! rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET"; then
    echo "SKIPPED: Rust target $XLL_TARGET is not installed"
    return 1
  fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-conv-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-conv-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_conv_capi.a"
  "$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_conv.xll
  "$XLL_CC" $XLL_FLAGS -Wl,--export-all-symbols excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_SYSTEM=$(dirname "$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")")/include
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYSTEM"
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
step "XLL: UDF harness under wine"
if xll_ready && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-conv-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_conv.xll target/xll/fixture_results.tsv tests/fixtures
fi
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_started))"

printf '\nGATE GREEN\n'
