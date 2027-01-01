#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${BASH_SOURCE[0]%/*}/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; fi
# Include the system AUnit project without replacing caller project paths.
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
# A missing program is an error in every test that needs it (tests/tool_present).
export RICEMATH_REPO_TESTS=1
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

for tool in c++ cargo cc clang-tidy cppcheck dotnet g++ gcc gnat gnatcheck gnatformat gnatprove \
  go gofumpt goimports golangci-lint gprbuild gprls \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy podchecker \
  prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required JavaScript package @types/node is not installed"
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required JavaScript package typescript-eslint is not installed"
gprls -P aunit >/dev/null 2>&1 || fail "required tool AUnit is not installed (no aunit.gpr)"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "user text: no task names, plan rows or private file names on the pages a user reads"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "workflow actions are pinned by full commit hash"
shopt -s nullglob
for workflow in .github/workflows/*.yml; do
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses: ]] && [[ ! "$line" =~ uses:[[:space:]]+\./ ]]; then
      if [[ ! "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[[:alnum:]_.-]+/[[:alnum:]_.-]+(/[[:alnum:]_./-]+)?@[[:xdigit:]]{40}[[:space:]]+#[[:space:]]+[^[:space:]].*$ ]]; then
        fail "workflow action must use a full commit hash and tag comment: $workflow: $line"
      fi
    fi
  done < "$workflow"
done
shopt -u nullglob

step "workflow files are valid YAML with a jobs mapping (PyYAML check)"
python3 -I tools/check_workflow_yaml.py --self-test
python3 -I tools/check_workflow_yaml.py .github/workflows

step "npm workflow: publish only on tag npm-v*, a manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit("release files: " + message)


fields = {}
for line in Path("CITATION.cff").read_text(encoding="utf-8").splitlines():
    match = re.fullmatch(r'\s*(?:-\s+)?([a-z-]+):\s*(.*?)\s*', line)
    if match:
        key, value = match.groups()
        if key in {"orcid", "doi", "date-released"}:
            require(value == '""', "CITATION.cff " + key + " must be empty")
        fields[key] = value
require(fields.get("cff-version", "").strip('"') == "1.2.0", "cff-version must be 1.2.0")
title = fields.get("title", "").strip('"')
require(bool(title), "CITATION.cff needs a title")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff license differs")
try:
    metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
except (ValueError, OSError) as error:
    raise SystemExit("release files: invalid .zenodo.json: " + str(error)) from error
require(isinstance(metadata, dict), ".zenodo.json must be an object")
require(metadata.get("title") == title, "release titles differ")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json license differs")
for key in ("doi", "publication_date"):
    require(metadata.get(key) == "", ".zenodo.json " + key + " must be empty")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json needs creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "",
            ".zenodo.json creator orcid must be empty")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import tarfile
import tempfile

# Paths of the Cargo.toml include list that tests read, outside src/, tests/ and examples/.
EXTRA = ()
FILES = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
         "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff"}
FOLDERS = ("src/", "tests/", "examples/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    raise SystemExit("crates.io package: " + message)


def allowed(path):
    if path in FILES or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                        capture_output=True, text=True, check=False)
if result.returncode != 0:
    fail("cargo package --list failed (exit " + str(result.returncode) + "): " + result.stderr.strip())
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail("path not allowed in the package: " + path)
for path in REQUIRED:
    if path not in paths:
        fail("required path missing from the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail("archive is " + str(size) + " bytes, more than " + str(LIMIT))
print("crates.io package: " + str(len(paths)) + " files, archive " + str(size) + " bytes")
PY_PACKAGE

step "crates.io package: unpack and run its tests with no python3, node or git"
python3 -I - <<'PY_PKGTEST'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = os.getcwd()
CRATE = "ricemath-conv"


def fail(message):
    raise SystemExit("package test: " + message)


for old in glob.glob(os.path.join(ROOT, "target", "package", CRATE + "-*.crate")):
    os.remove(old)
result = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
                        capture_output=True, text=True, check=False)
if result.returncode != 0:
    fail("cargo package failed: " + result.stderr.strip())
crates = glob.glob(os.path.join(ROOT, "target", "package", CRATE + "-*.crate"))
if len(crates) != 1:
    fail("expected exactly one .crate file, found " + str(len(crates)))
work = tempfile.mkdtemp(prefix="package-test-")
try:
    unpacked = os.path.join(work, "unpacked")
    os.mkdir(unpacked)
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(unpacked)
    # The archive keeps old file times; a new time makes cargo rebuild the tests for this folder.
    for base, names, files in os.walk(unpacked):
        for name in files:
            os.utime(os.path.join(base, name))
    folders = glob.glob(os.path.join(unpacked, CRATE + "-*"))
    if len(folders) != 1:
        fail("the package does not unpack to one folder")
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bindir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bindir, tool)
        with open(path, "w") as handle:
            handle.write("#!/bin/sh\necho 'package test: " + tool + " is not available' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bindir
    env["CARGO_TARGET_DIR"] = os.path.join(ROOT, "target", "package-test")
    env.setdefault("HOME", os.path.expanduser("~"))
    # Offline, the packed crate cannot find its core dependency in the registry: point it at the
    # checkout's local copy (the same path as the [patch] of Cargo.toml).
    core = os.path.join(ROOT, "vendor", "generated", "num-core")
    patch = 'patch.crates-io.ricemath-core.path="' + core + '"'
    run = subprocess.run(["cargo", "test", "--offline", "--config", patch], cwd=folders[0], env=env,
                         capture_output=True, text=True, check=False)
    if run.returncode != 0:
        sys.stdout.write(run.stdout)
        sys.stderr.write(run.stderr)
        fail("cargo test failed in the unpacked package (exit " + str(run.returncode) + ")")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print("package test: " + str(total) + " tests passed")
    if total == 0:
        fail("no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_PKGTEST

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography: every public function has its entry and method, or is in the gap list"
python3 -I tools/bibliography.py --check

step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete

step "third-party notices: NOTICE has the licence texts of the compiled crates (fails when old)"
python3 -I tools/third_party_notices.py --check

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "feature simd: clippy, tests, no_std build"
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --features simd
cargo build --offline --locked $J --no-default-features --features simd

step "feature simd: kernels as ARM64 code under the emulator"
require_tool qemu-aarch64
require_tool aarch64-linux-gnu-gcc
require_target aarch64-unknown-linux-gnu
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
cargo test --offline --locked $J --features simd --target aarch64-unknown-linux-gnu --test simd_direct --test plain_api --lib

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet ./...)
for copy in go/testdata/fixtures/*; do
  orig="tests/fixtures/${copy##*/}"
  cmp -s "$copy" "$orig" || fail "fixture copy differs: $copy and $orig"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
if command -v go >/dev/null 2>&1; then
  tmp=$(mktemp -d)
  git archive --format=tar HEAD -- go > "$tmp/go.tar"
  tar -xf "$tmp/go.tar" -C "$tmp"
  (cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 &&
    test "$(go list -m)" = ricemath.com/conv &&
    go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff) || { fail "the module alone failed in $tmp"; }
  rm -rf "$tmp"
fi

step "Ada: build with warnings as errors (ada/, objects in target/ada)"
ADA_OBJ="$PWD/target/ada"
export RICEMATH_ADA_OBJ="$ADA_OBJ"
gprbuild -q -p -P ada/ricemath_conv.gpr
gprbuild -q -p -P ada/tests/ricemath_conv_tests.gpr

step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_conv.gpr
gnatformat --check -P ada/tests/format_tests.gpr

step "Ada: gnatcheck"
# Findings go to the object folder; remove an old file so that no earlier finding is printed.
GNATCHECK_OUT="$ADA_OBJ/lib/gnatcheck.out"
rm -f "$GNATCHECK_OUT"
if ! gnatcheck_text=$(gnatcheck -q -P ada/ricemath_conv.gpr -rules -from="$PWD/ada/gnatcheck.rules" 2>&1); then
  printf 'gate: gnatcheck reported a failure; findings are read from %s\n' "$GNATCHECK_OUT" >&2
  findings=""
  if [ -f "$GNATCHECK_OUT" ]; then
    findings=$(grep -E '[^[:space:]]+:[0-9]+:[0-9]+' "$GNATCHECK_OUT" || true)
  fi
  if [ -n "$findings" ]; then
    printf '%s\n' "$findings" >&2
  else
    printf 'gate: no finding with file, line and column in %s (missing or empty)\n' "$GNATCHECK_OUT" >&2
    printf 'gate: gnatcheck output follows\n%s\n' "$gnatcheck_text" >&2
  fi
  fail "gnatcheck found rule violations (see the findings above)"
fi

step "Ada: gnatprove level 2 (silver) on the SPARK units"
gnatprove -P ada/ricemath_conv.gpr --level=2 --report=all -j2 --warnings=error

step "Ada: AUnit tests (Float and Long_Float)"
"$ADA_OBJ/bin/run_tests"

step "Ada: the build left no file under ada/"
if [ -n "$(git ls-files --others --exclude-standard -- ada)" ]; then
  git ls-files --others --exclude-standard -- ada >&2
  fail "the Ada build left a file under ada/ (or a new file is not added)"
fi

step "C library: header is generated"
source tools/gate.d/12-number-forms.sh
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-conv-capi
mkdir -p target/capi

step "Java: required JDK, Java 22 FFM binding, replay and documentation"
for tool in javac java javadoc; do require_tool "$tool"; done
mkdir -p target/java/classes target/java/javadoc
javac --release 22 -parameters -Xlint:all -Werror -d target/java/classes \
  $(find java/src -name '*.java' | sort)
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.conv.lib="$PWD/target/release/libricemath_conv_capi.so" \
  -cp target/java/classes com.ricemath.conv.Smoke
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.conv.lib="$PWD/target/release/libricemath_conv_capi.so" \
  -cp target/java/classes com.ricemath.conv.Replay
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/reference.c \
  target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o target/java/reference
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.conv.lib="$PWD/target/release/libricemath_conv_capi.so" \
  -cp target/java/classes com.ricemath.conv.Additional
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.conv.lib="$PWD/target/release/libricemath_conv_capi.so" \
  -cp target/java/classes com.ricemath.conv.LoaderTest
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java/javadoc \
  $(find java/src/main/java -name '*.java' | sort)

step "Java: jar with the native library, replay from the jar, pom.xml and maven.yml checks"
jar_dir=target/java/jar-root
rm -rf "$jar_dir"
mkdir -p "$jar_dir/native/linux-x86_64"
cp target/release/libricemath_conv_capi.so "$jar_dir/native/linux-x86_64/"
case "$(uname -m)" in
  x86_64) ;;
  aarch64) mv "$jar_dir/native/linux-x86_64" "$jar_dir/native/linux-aarch64" ;;
esac
jar --create --file target/java/ricemath-conv.jar -C target/java/classes . -C "$jar_dir" .
env -u RICEMATH_CONV_LIB java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp target/java/ricemath-conv.jar com.ricemath.conv.Replay
cargo_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
python3 -I - "$cargo_version" <<'PY'
import sys, xml.etree.ElementTree as ET
ns = {'m': 'http://maven.apache.org/POM/4.0.0'}
root = ET.parse('java/pom.xml').getroot()
def text(tag):
    node = root.find('m:' + tag, ns)
    return node.text if node is not None else None
assert text('groupId') == 'com.ricemath', 'groupId'
assert text('artifactId') == 'ricemath-conv', 'artifactId'
assert text('version') == sys.argv[1], 'pom version differs from Cargo.toml'
for tag in ('name', 'description', 'url'):
    assert text(tag), tag
assert len(root.findall('m:licenses/m:license', ns)) == 2, 'licenses'
assert root.find('m:developers/m:developer', ns) is not None, 'developer'
assert root.find('m:scm/m:url', ns) is not None, 'scm'
assert root.find('m:dependencies', ns) is None, 'pom has a dependency'
body = open('java/pom.xml').read()
assert 'maven-source-plugin' in body and 'maven-javadoc-plugin' in body
PY
maven_yml=.github/workflows/maven.yml
grep -q "tags: \['v\*'\]" "$maven_yml"
grep -q 'environment: maven-central' "$maven_yml"
if grep -E '^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+ricemath/' "$maven_yml"; then fail "maven.yml uses a ricemath workflow"; fi

step "C#: restore without a package source, build with warnings as errors, format check, console tests"
require_tool dotnet
dotnet restore csharp/tests/RiceMath.Conv.Tests.csproj --configfile csharp/NuGet.config
dotnet build csharp/tests/RiceMath.Conv.Tests.csproj --no-restore -warnaserror -nologo
dotnet format csharp/tests/RiceMath.Conv.Tests.csproj --verify-no-changes --no-restore
RICEMATH_CONV_LIB="$PWD/target/release/libricemath_conv_capi.so" \
  dotnet run --no-build --project csharp/tests/RiceMath.Conv.Tests.csproj
step "C#: NuGet package for this platform, checked, then the fixture replay from the local package folder"
bash csharp/pack.sh
nuget_yml=.github/workflows/nuget.yml
grep -q "tags: \['v\*'\]" "$nuget_yml"
grep -q 'name: nuget-package' "$nuget_yml"
if grep -Eqi 'nuget push|NUGET_API_KEY|secrets\.' "$nuget_yml"; then fail "nuget.yml publishes or holds a key"; fi
if grep -E '^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+ricemath/' "$nuget_yml"; then fail "nuget.yml uses a ricemath workflow"; fi

if git ls-files csharp | grep -E '(^|/)(obj|bin)/'; then fail "a file of an obj or bin folder is tracked under csharp/"; fi

step "C library: header names equal the exported symbols"
python3 -I - <<'PY_C_SYMBOLS'
import re
from pathlib import Path

header = Path("capi/include/ricemath_conv.h").read_text(encoding="utf-8")
names = re.findall(r"^(?:int32_t|const char \*)\s*(rm_conv_[a-z0-9_]+)\([^;\n]*\);$",
                   header, re.MULTILINE)
if not names or len(names) != len(set(names)):
    raise SystemExit("C header must declare distinct exported functions")
Path("target/capi/declared.txt").write_text("\n".join(sorted(names)) + "\n", encoding="utf-8")
PY_C_SYMBOLS
nm -D --defined-only target/release/libricemath_conv_capi.so | awk '$3 ~ /^rm_conv_/ { print $3 }' | LC_ALL=C sort > target/capi/exported.txt
diff -u target/capi/declared.txt target/capi/exported.txt

step "C library: header is valid C99 and C++11"
echo '#include "ricemath_conv.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
echo '#include "ricemath_conv.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o target/capi/example-static
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_conv_capi -lm -o target/capi/example-shared
target/capi/example-static > target/capi/example.static.out
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example.shared.out
diff -u target/capi/example.expected target/capi/example.static.out
node --test capi/tests/page_examples.mjs
diff -u target/capi/example.expected target/capi/example.shared.out

step "WebAssembly: example of docs/wasm.md, output as in the document"
mkdir -p target/wasm-example
cargo build --offline --locked $J --release -p ricemath-conv-wasm --target wasm32-unknown-unknown
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' docs/wasm.md > target/wasm-example/expected.txt
test -s target/wasm-example/expected.txt
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm > target/wasm-example/actual.txt
diff -u target/wasm-example/expected.txt target/wasm-example/actual.txt
node --test wasm/tests/readme.mjs
RICEMATH_CONV_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm" node --test wasm/tests/extended.mjs

mapfile -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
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
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-conv-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-conv-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_CONV_LIB="$PWD/target/release/libricemath_conv_capi.so" RICEMATH_CONV_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke test outside the repository"
PERL_LIB_PATH="$PWD/target/release/libricemath_conv_capi.so"
PERL_BUILD_DIR="$(mktemp -d)"
PERL_UNPACK_DIR="$(mktemp -d)"
cp -R perl "$PERL_BUILD_DIR/perl"
(cd "$PERL_BUILD_DIR/perl" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_BUILD_DIR/perl/Math-RiceMath-Conv-v0.1.2.tar.gz" -C "$PERL_UNPACK_DIR"
(cd "$PERL_UNPACK_DIR/Math-RiceMath-Conv-v0.1.2" && env -u RICEMATH_CONV_RESULTS RICEMATH_CONV_LIB="$PERL_LIB_PATH" perl Makefile.PL && env -u RICEMATH_CONV_RESULTS RICEMATH_CONV_LIB="$PERL_LIB_PATH" make test)
rm -rf "$PERL_BUILD_DIR" "$PERL_UNPACK_DIR"

step "Python: maturin wheel build, install, pyo3 import and replay"
bash tools/check_python_version.sh || fail "python/pyproject.toml version differs from the root Cargo.toml"
command -v maturin >/dev/null 2>&1 || fail "the wheel step needs maturin"
# The C library of the ctypes layer goes in pyrmathconv/_lib/ (git-ignored); maturin adds the pyo3 module.
rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathconv/_lib
mkdir -p python/pyrmathconv/_lib
cp target/release/libricemath_conv_capi.so python/pyrmathconv/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --quiet --release --locked --offline -i python3 --target-dir ../target/pyo3 -o ../target/wheels)
set -- target/wheels/pyrmathconv-0.1.2-cp311-abi3-*.whl
[ "$#" -eq 1 ] && [ -f "$1" ] || fail "expected exactly one pyrmathconv-0.1.2-cp311-abi3-*.whl in target/wheels"
WHEEL=$PWD/$1
python3 -m zipfile -l "$WHEEL" > target/wheel-list.txt
python3 -I - "$WHEEL" <<'PY_WHEEL_NOTICE'
import sys
import zipfile
from pathlib import Path

root = Path(".")
with zipfile.ZipFile(sys.argv[1]) as wheel:
    for name in ("NOTICE", "LICENSE-MIT", "LICENSE-APACHE"):
        copies = [n for n in wheel.namelist() if n.split("/")[-1] == name]
        if not copies:
            sys.exit(f"the wheel holds no {name}")
        for copy in copies:
            if wheel.read(copy) != (root / name).read_bytes():
                sys.exit(f"the wheel's {copy} differs from the root {name}")
PY_WHEEL_NOTICE
grep -q 'pyrmathconv/_lib/libricemath_conv_capi\.so' target/wheel-list.txt || fail "the wheel holds no pyrmathconv/_lib/ library"
grep -q 'pyrmathconv/_native_pyo3\.abi3\.so' target/wheel-list.txt || fail "the wheel holds no pyo3 module"
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$WHEEL"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  unset RICEMATH_CONV_LIB PYTHONPATH
  "$OLDPWD/target/wheel-venv/bin/python" -I -c 'import pyrmathconv._native as n, sys; p = str(n.library_path()); print(p); sys.exit(0 if "wheel-venv" in p and "_lib" in p else 1)'
  "$OLDPWD/target/wheel-venv/bin/python" -I -c 'import pyrmathconv as p, struct, sysconfig; from array import array; from pathlib import Path; m = p._native_pyo3; print(m.__file__); assert m.__name__ == "pyrmathconv._native_pyo3"; assert Path(m.__file__).resolve().is_relative_to(Path(sysconfig.get_path("platlib")).resolve()); x, k = array("d", [1.0, 2.0]), array("d", [1.0]); a, b = array("d", [0.0, 0.0]), array("d", [0.0, 0.0]); assert p.convolve(x, k, p.Mode.FULL, a) == m.convolve(x, k, p.Mode.FULL, b); assert struct.pack("2d", *a) == struct.pack("2d", *b)'
  RICEMATH_CONV_RESULTS="$OLDPWD/target/perl/fixture_results.tsv" RICEMATH_CONV_WHEEL="$WHEEL" "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. "$OLDPWD/python/tests"
)

step "Python: transform header coverage, fixture replay and uncertainty references"
node --test python/tests/conv_bindings.mjs
RICEMATH_PYTHON="$PWD/target/wheel-venv/bin/python" node --test python/tests/conv_bindings.mjs

step "Python: pyo3 module pyrmathconv._native_pyo3 (build, lint, tests)"
PYO3_CARGO=(--offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3)
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy "${PYO3_CARGO[@]}" --release --all-targets -- -D warnings
cargo build "${PYO3_CARGO[@]}" --release
cargo test "${PYO3_CARGO[@]}" --release --test manifest
ruff check --config tools/lint/ruff-baseline.toml python/pyo3/tests/test_pyo3_errors.py python/pyo3/tests/test_pyo3_parity.py python/pyrmathconv/__init__.py python/pyrmathconv/_functions.py python/pyrmathconv/_native.py python/pyrmathconv/_transforms.py python/tests/test_part1.py python/tests/test_part2.py python/tests/test_readme.py python/tests/test_replay.py python/tests/test_pyo3_wheel.py python/tests/test_threads_four.py
# The installed wheel of the wheel step holds the pyo3 module; these tests run against it.
(
  cd target/wheel-run
  unset RICEMATH_CONV_LIB PYTHONPATH
  "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. "$OLDPWD/python/pyo3/tests/test_pyo3_errors.py" "$OLDPWD/python/pyo3/tests/test_pyo3_parity.py"
)

step "Python: source package (no built C library), free-threaded check and keep.rs"
python3 -I tools/gen_keep.py --check || fail "python/pyo3/src/keep.rs differs from the C header: run tools/gen_keep.py"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded
rm -rf target/sdist-out
bash tools/python/build_sdist.sh target/sdist-out
python3 -I - target/sdist-out <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathconv-*.tar.gz"))
if len(archives) != 1:
    sys.exit("expected one pyrmathconv-*.tar.gz in " + sys.argv[1])
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
for want in ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs",
             "python/pyo3/src/keep.rs", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if names.count(want) != 1:
        sys.exit("the source package must hold exactly one root " + want)
for want in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if not (Path("python") / want).is_file():
        sys.exit("the source package script did not restore " + want)
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd")) or "/_lib/" in n]
if bad:
    sys.exit("the source package holds built files: " + ", ".join(bad))
print("source package ok:", len(names), "files")
PY_SDIST
bash tools/python/sdist_install_check.sh target/sdist-out target/perl/fixture_results.tsv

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
mh_style matlab/
mh_lint matlab/
mh_metric --ci matlab/

step "MATLAB: MEX gateway C lint"
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
MATLAB_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer)
gcc -std=c99 "${MATLAB_WARN[@]}" "${MATLAB_INC[@]}" -fsyntax-only matlab/src/mex_core.c
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" -i "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-conv-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_conv_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-conv-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CONV_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

excel_started=$SECONDS

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
mapfile -t EXCEL_FILES < <(find excel -type f \( -name '*.ts' -o -name '*.mjs' \) | sort)
perl -ne '
  if (/eslint-disable/ &&
      !m{^\s*// eslint-disable-next-line [\@a-zA-Z0-9_/-]+(?:,\s*[\@a-zA-Z0-9_/-]+)* -- \S.*$}) {
    die "$ARGV:$.: lint exception requires a named rule and a reason\n";
  }
  close ARGV if eof;
' "${EXCEL_FILES[@]}"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi

step "Excel: custom functions under Node over the wasm module"
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm target/wasm/ricemath_conv_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-conv-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_conv_wasm.wasm target/wasm/fixture_results.tsv
RICEMATH_CONV_WASM="$PWD/target/wasm/ricemath_conv_wasm.wasm" RICEMATH_CONV_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_started))"

xll_started=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-conv-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-conv-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_conv_capi.a"
"$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_conv.xll
"$XLL_CC" $XLL_FLAGS -Wl,--export-all-symbols excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYSTEM=$(dirname "$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")")/include
# Keep Clang's standard headers before MinGW's compatibility headers.
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -idirafter "$XLL_SYSTEM" 2>&1 | awk '!/warnings generated/'
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-conv-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe "target\\xll\\ricemath_conv.xll" target/xll/fixture_results.tsv tests/fixtures
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_started))"

step "pypi publish: wheels.yml publishes on a py-v tag only, with trusted publishing (plain text check)"
pypi_wheels=.github/workflows/wheels.yml
# Bash-only checks (no grep, sed or awk): the gate must not depend on them for this step.
pypi_fail() { echo "check_pypi_publish_workflow: $*" >&2; exit 1; }
[ -f "$pypi_wheels" ] || pypi_fail "missing $pypi_wheels"
whl_text=$(<"$pypi_wheels")
# has_line RE TEXT: some whole line of TEXT matches the ERE RE
has_line() { [[ $'\n'"$2"$'\n' =~ $'\n'$1$'\n' ]]; }
# has_fixed STR TEXT: STR occurs in TEXT literally
has_fixed() { [[ "$2" == *"$1"* ]]; }
# wheels.yml is the only workflow with a publish job
for f in .github/workflows/*; do
  [ "$f" = "$pypi_wheels" ] && continue
  has_fixed 'gh-action-pypi-publish' "$(<"$f")" && pypi_fail "$f publishes: the publish job belongs in wheels.yml"
done
# the triggers are exactly a py-v* tag push and a manual run
has_fixed $'\non:\n  push:\n    tags: ["py-v*"]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n' "$whl_text" || pypi_fail "the triggers must be tags py-v* and workflow_dispatch only, with contents: read"
[[ "${whl_text,,}" =~ twine|secrets|password: ]] && pypi_fail "wheels.yml contains twine, secrets or password"
# the publish job is the last job: split the text there
has_line '  publish:' "$whl_text" || pypi_fail "wheels.yml has no job publish"
build_text=${whl_text%%$'\n  publish:\n'*}
pub_text=${whl_text#*$'\n  publish:\n'}
has_fixed 'gh-action-pypi-publish' "$build_text" && pypi_fail "a job other than publish uploads"
has_line '    needs: wheels' "$pub_text" || pypi_fail "job publish does not need wheels"
has_fixed $'\n    if: startsWith(github.ref, \'refs/tags/py-v\')\n' "$pub_text" || pypi_fail "job publish is not limited to refs/tags/py-v"
has_fixed $'\n    environment:\n      name: pypi\n      url: https://pypi.org/p/pyrmathconv\n' "$pub_text" || pypi_fail "environment is not pypi with the url of pyrmathconv"
has_fixed 'pypa/gh-action-pypi-publish@' "$pub_text" || pypi_fail "job publish lacks the publish action"
has_fixed 'packages-dir: dist' "$pub_text" || pypi_fail "publish step lacks packages-dir: dist"
has_fixed 'pattern: wheels-*' "$pub_text" || pypi_fail "download step lacks pattern wheels-*"
has_fixed 'python/pyproject.toml' "$pub_text" || pypi_fail "no version check against python/pyproject.toml"
has_fixed 'GITHUB_REF_NAME#py-v' "$pub_text" || pypi_fail "version check does not strip py-v from the tag"
# the checkout empties the folder, so it comes before the download
has_fixed 'actions/checkout@' "${pub_text%%actions/download-artifact@*}" || pypi_fail "the checkout must come before the download"
# id-token: write exactly once, in publish
has_fixed 'id-token' "$build_text" && pypi_fail "id-token outside job publish"
has_fixed 'id-token: write' "$pub_text" || pypi_fail "id-token: write missing in publish"
rest=${pub_text#*id-token: write}
has_fixed 'id-token: write' "$rest" && pypi_fail "id-token: write must appear once, in publish"
# every uses: pinned to a 40-hex commit
while IFS= read -r line || [ -n "$line" ]; do
  has_fixed 'uses:' "$line" || continue
  [[ "$line" =~ uses:[[:space:]]+[^[:space:]]+@[0-9a-f]{40}([[:space:]]|$) ]] || pypi_fail "unpinned uses in $pypi_wheels: $line"
done < "$pypi_wheels"
echo "check_pypi_publish_workflow: wheels.yml passes"

step "wheels workflows name no retired macOS runner (macos-13, macos-14)"
retired_runner_check() {
  local dir=$1 file
  shopt -s nullglob
  for file in "$dir"/*.yml; do
    if grep -q -E 'macos-1[34]' "$file"; then
      fail "retired macOS runner in $file: use macos-15-intel or macos-15"
    fi
  done
  shopt -u nullglob
}
retired_dir=$(mktemp -d)
printf 'runs-on: macos-13\n' > "$retired_dir/self-test.yml"
if ( retired_runner_check "$retired_dir" ) 2>/dev/null; then
  rm -rf "$retired_dir"; fail "self-test: retired runner name was not rejected"
fi
rm -rf "$retired_dir"
retired_runner_check .github/workflows

step "R: install r/ against the C library of capi/ and run testthat"
for tool in R Rscript; do require_tool "$tool"; done
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo build --offline --locked $J --release -p ricemath-conv-capi
mkdir -p target/r/lib
RICEMATH_CONV_CPPFLAGS="-I\"$PWD/capi/include\"" \
RICEMATH_CONV_LIBS="\"$PWD/target/release/libricemath_conv_capi.a\"" \
  R CMD INSTALL --preclean --clean --library=target/r/lib r
R_LIBS="$PWD/target/r/lib" RICEMATH_CONV_FIXTURES="$PWD/tests/fixtures" \
  Rscript -e 'library(testthat); library(ricemathconv); test_dir("r/tests/testthat", package = "ricemathconv", load_package = "installed", stop_on_failure = TRUE)'

step "Perl, R, Fortran and COBOL: complete header coverage"
node --test docs/bindings-coverage.mjs
step "Fortran and COBOL: executable C ABI checks"
bash fortran/run_tests.sh
bash cobol/tests/run.sh

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: shared words, public functions, and page checker self-test"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "basics: files, one version, workflows, links, words, crate file (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file, one C example built with pkg-config"
basics_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-conv-capi "$basics_dir/capi.cdx.json"
test -s "$basics_dir/capi.cdx.json"
mkdir -p "$basics_dir/pkg/include" "$basics_dir/pkg/lib"
cp capi/include/ricemath_conv.h "$basics_dir/pkg/include/"
cp target/release/libricemath_conv_capi.so "$basics_dir/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_dir/pkg" ricemath_conv_capi
gcc -std=c99 -Wall -Wextra -Werror capi/examples/example.c \
  $(PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_conv_capi) \
  -Wl,-rpath,"$basics_dir/pkg/lib" -o "$basics_dir/example"
"$basics_dir/example" >/dev/null
rm -rf "$basics_dir"

step "languages: each language has each function of the C header; the library exports the header names"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_conv_capi.so

step "assistant descriptions: an entry and a true example for each function, and a word search that finds them"
export RICEMATH_CONV_LIB="$PWD/target/release/libricemath_conv_capi.so"
# These checks import the checkout package through PYTHONPATH; isolated mode ignores it.
PYTHONPATH=python python3 tools/check_assistant.py pyrmathconv --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathconv

step "lint of the languages other than Rust and Python (tools/lint.sh)"
sh tools/lint.sh --all

printf '\nGATE GREEN\n'
