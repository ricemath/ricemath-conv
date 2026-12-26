import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  chmodSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'dotnet', 'g++', 'gcc', 'gnat', 'gnatcheck',
  'gnatformat', 'gnatprove', 'go', 'gofumpt', 'goimports', 'golangci-lint', 'gprbuild', 'gprls', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile', 'nm',
  'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'podchecker', 'prove', 'ruff',
  'python3', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc', 'eslint', 'prettier',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const packages = ['@types/node', 'typescript-eslint'];
const marker = 'step "release files: CITATION.cff and .zenodo.json"';

function runGate({
  missingTool, missingTarget, rustupFails, missingModule, missingComponent, missingPackage, missingAunit, checkAunitPath, workflow,
} = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    mkdirSync(join(dir, 'tools'));
    const modules = join(bin, '.local/share/ricemath-js-tools/node_modules');
    for (const name of packages) {
      if (name !== missingPackage) mkdirSync(join(modules, name), { recursive: true });
    }
    const blockCargo = missingTool || missingTarget || rustupFails || missingModule || missingPackage || missingAunit;
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let body = 'exit 0';
      if (tool === 'cargo') {
        if (blockCargo) body = 'echo "unexpected cargo invocation" >&2\nexit 73';
        else if (missingComponent) {
          body = `if [ "$1 $2" = "${missingComponent} --version" ]; then exit 1; fi\nexit 0`;
        } else {
          body = 'case "$1 $2" in "fmt --version"|"clippy --version") exit 0 ;; esac\n'
            + 'echo "unexpected cargo invocation" >&2\nexit 73';
        }
      } else if (tool === 'gprls') {
        if (missingAunit) body = 'exit 4';
        else if (checkAunitPath) {
          body = '[ "$GPR_PROJECT_PATH" = "/custom/gpr:/usr/share/gpr" ]';
        }
      } else if (tool === 'rustup') {
        const listed = targets.filter((item) => item !== missingTarget);
        body = rustupFails ? 'exit 9' : `printf '%s\\n' ${listed.join(' ')}`;
      } else if (tool === 'perl' && missingModule) {
        body = `if [ "$1" = "-M${missingModule}" ]; then exit 1; fi\nexit 0`;
      }
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    if (workflow !== undefined) {
      mkdirSync(join(dir, '.github/workflows'), { recursive: true });
      writeFileSync(join(dir, '.github/workflows/ci.yml'), workflow);
    }
    const at = gate.indexOf(marker);
    assert.ok(at > 0, 'prerequisite block must sit before the first build step');
    writeFileSync(join(dir, 'tools/gate.sh'), gate.slice(0, at));
    return spawnSync('/bin/bash', ['tools/gate.sh'], {
      cwd: dir,
      env: { HOME: bin, PATH: bin, GPR_PROJECT_PATH: '/custom/gpr' },
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function assertFailure(result, message) {
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok((result.stderr || '').includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(`${result.stdout}${result.stderr}`, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

function assertPass(result) {
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.doesNotMatch(`${result.stdout}${result.stderr}`, /SKIPPED|GATE GREEN|unexpected cargo invocation|gate: ERROR:/);
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it fails before cargo`, () => {
    assertFailure(
      runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}
test('Given AUnit in the system project directory, when checked, then existing project paths are preserved', () => {
  assertPass(runGate({ checkAunitPath: true }));
});
test('Given no AUnit project, when the gate runs, then it names AUnit before cargo', () => {
  assertFailure(runGate({ missingAunit: true }), 'required tool AUnit is not installed (no aunit.gpr)');
});

test('Given failing rustup, when the gate runs, then it reports the target-list failure', () => {
  assertFailure(runGate({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0']) {
  test(`Given no ${module}, when the gate runs, then it reports the missing module`, () => {
    assertFailure(runGate({ missingModule: module }), `required Perl module ${module} is missing`);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`Given no ${name}, when the gate runs, then it reports the missing component`, () => {
    assertFailure(runGate({ missingComponent: component }), `required Rust component ${name} is missing`);
  });
}
for (const name of packages) {
  test(`Given no ${name}, when the gate runs, then it reports the missing package`, () => {
    assertFailure(runGate({ missingPackage: name }), `required JavaScript package ${name} is not installed`);
  });
}

test('Given an unpinned action, when pin validation runs, then it fails', () => {
  assertFailure(
    runGate({ workflow: '    - uses: actions/checkout@v4\n' }),
    'workflow action must use a full commit hash and tag comment',
  );
});
test('Given a pinned action, when pin validation runs, then it passes', () => {
  assertPass(runGate({ workflow: `    - uses: actions/checkout@${'a'.repeat(40)} # v4\n` }));
});
test('Given a pinned action subpath without a final newline, when checked, then it passes', () => {
  assertPass(runGate({ workflow: `    uses: owner/repo/path@${'A'.repeat(40)} # v1` }));
});
test('Given a short hash, when pin validation runs, then it fails', () => {
  assertFailure(
    runGate({ workflow: `    - uses: actions/checkout@${'a'.repeat(39)} # v4\n` }),
    'workflow action must use a full commit hash and tag comment',
  );
});
test('Given no workflow folder, when pin validation runs, then it passes', () => {
  assertPass(runGate());
});

test('Given the gate text, when read, then a SKIPPED line names only a missing repository file', () => {
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.equal(skips.length, 5);
  for (const line of skips) {
    assert.match(
      line,
      /SKIPPED: (no C files|no JavaScript files|excel\/tools\/addin\.mjs is not present|excel\/manifest\.xml is not present)/,
    );
  }
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|\bxll_ready\b|if rustup target|command -v cc/);
  assert.equal((gate.match(/rustup target list --installed/g) ?? []).length, 1);
});

test('Given a hash without a tag, when pin validation runs, then it fails', () => {
  assertFailure(
    runGate({ workflow: `    - uses: actions/checkout@${'a'.repeat(40)}\n` }),
    'workflow action must use a full commit hash and tag comment',
  );
});


test('Given the XLL harness, when Wine starts it, then LoadLibrary receives a Windows path', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-xll-path-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    writeFileSync(join(bin, 'wine'), `#!${process.execPath}\nconsole.log(JSON.stringify(process.argv.slice(2)));\n`);
    chmodSync(join(bin, 'wine'), 0o755);
    const command = gate.split('\n').find((line) => line.startsWith('WINEPREFIX='));
    assert.ok(command, 'XLL harness invocation must exist');
    const result = spawnSync('/bin/bash', ['-c', command], {
      cwd: dir,
      env: { PATH: bin },
      encoding: 'utf8',
      timeout: 5000,
    });
    assert.equal(result.status, 0, result.stderr);
    const [harness, module, results, fixtures] = JSON.parse(result.stdout);
    assert.equal(harness, 'target/xll/harness.exe');
    assert.equal(module, 'target\\xll\\ricemath_conv.xll');
    assert.equal(results, 'target/xll/fixture_results.tsv');
    assert.equal(fixtures, 'tests/fixtures');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});


test('Given an XLL using GCC unwinding, when linked, then no external GCC runtime is imported', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-xll-runtime-'));
  try {
    const source = join(dir, 'unwind.c');
    const module = join(dir, 'unwind.dll');
    writeFileSync(source, '#include <unwind.h>\nvoid resume_unwind(struct _Unwind_Exception *exception);\nvoid resume_unwind(struct _Unwind_Exception *exception) { _Unwind_Resume(exception); }\n');
    const flags = gate.split('\n').find((line) => line.startsWith('XLL_FLAGS='));
    assert.ok(flags, 'XLL link flags must exist');
    const result = spawnSync('/bin/bash', ['-c', `${flags}\nx86_64-w64-mingw32-gcc $XLL_FLAGS -shared "$1" -o "$2"`, 'gate-xll-runtime', source, module], {
      cwd: root,
      encoding: 'utf8',
      timeout: 10000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(readFileSync(module).includes(Buffer.from('libgcc_s_seh-1.dll')), false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('Given Windows headers before stddef, when XLL lint runs, then size_t has its standard provider', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-xll-headers-'));
  try {
    const source = join(dir, 'headers.c');
    writeFileSync(source, '#include <minwindef.h>\n#include <stddef.h>\nsize_t header_size(void);\nsize_t header_size(void) { return sizeof(DWORD); }\n');
    const setup = gate.split('\n').find((line) => line.startsWith('XLL_SYSTEM='));
    const lint = gate.split('\n').find((line) => line.startsWith('clang-tidy --config-file=excel-xll/'));
    assert.ok(setup && lint, 'XLL header setup and lint command must exist');
    const command = lint.replace('excel-xll/src/xll.c excel-xll/tests/harness.c', '"$1"');
    const result = spawnSync('/bin/bash', ['-c', `XLL_CC=x86_64-w64-mingw32-gcc\n${setup}\n${command}`, 'gate-xll-headers', source], {
      cwd: root,
      encoding: 'utf8',
      timeout: 60000,
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

const releaseMarker = 'step "release files: CITATION.cff and .zenodo.json"';

function runRelease({ citation, zenodo } = {}) {
  const start = gate.indexOf(releaseMarker);
  assert.ok(start > 0, 'release metadata step must exist');
  const end = gate.indexOf('step "crates.io package: file list and size"', start);
  assert.ok(end > start, 'release metadata must be checked before builds');
  const dir = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    writeFileSync(join(dir, 'CITATION.cff'), citation ?? readFileSync(join(root, 'CITATION.cff')));
    writeFileSync(join(dir, '.zenodo.json'), zenodo ?? readFileSync(join(root, '.zenodo.json')));
    return spawnSync('/bin/bash', ['-c', 'set -euo pipefail\nstep() { :; }\n' + gate.slice(start, end)], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test('Given real release files, when the release step runs, then empty owner fields pass', () => {
  const result = runRelease();
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const field of ['doi', 'publication_date', 'orcid', 'title', 'license']) {
  test(`Given a filled or incorrect Zenodo ${field}, when checked, then it fails`, () => {
    const metadata = JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8'));
    if (field === 'orcid') metadata.creators[0].orcid = 'filled';
    else metadata[field] = 'filled';
    const result = runRelease({ zenodo: JSON.stringify(metadata) });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}
for (const field of ['doi', 'date-released', 'orcid']) {
  test(`Given a filled CITATION ${field}, when checked, then it fails`, () => {
    const citation = readFileSync(join(root, 'CITATION.cff'), 'utf8') + `\n${field}: "filled"\n`;
    const result = runRelease({ citation });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

test('Given explicitly empty CITATION owner fields, when checked, then they pass', () => {
  const citation = readFileSync(join(root, 'CITATION.cff'), 'utf8')
    + '\ndoi: ""\ndate-released: ""\n  orcid: ""\n';
  const result = runRelease({ citation });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('Given invalid Zenodo JSON, when checked, then it fails', () => {
  assert.equal(runRelease({ zenodo: '{' }).status, 1);
});
for (const field of ['cff-version', 'title', 'license']) {
  test(`Given no CITATION ${field}, when checked, then it fails`, () => {
    const citation = readFileSync(join(root, 'CITATION.cff'), 'utf8')
      .split('\n').filter((line) => !line.startsWith(`${field}:`)).join('\n');
    assert.equal(runRelease({ citation }).status, 1);
  });
}

const packageMarker = 'step "crates.io package: file list and size"';

function repositoryList() {
  const list = ['Cargo.toml', 'Cargo.toml.orig', 'Cargo.lock', '.cargo_vcs_info.json', 'README.md',
    'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE', 'PROVENANCE.md', 'CHANGELOG.md', 'CITATION.cff'];
  for (const folder of ['src', 'tests', 'examples']) {
    for (const entry of readdirSync(join(root, folder), { recursive: true, withFileTypes: true })) {
      if (entry.isFile()) list.push(relative(root, join(entry.parentPath, entry.name)));
    }
  }
  // The `!` entries of the Cargo.toml include list.
  const left = new Set(['tests/doc_examples.rs', 'tests/lint_standard.rs', 'examples/validation_report.rs']);
  return list.filter((path) => !left.has(path));
}

function runPackage({ list = repositoryList(), cargoFails = false } = {}) {
  const start = gate.indexOf(packageMarker);
  assert.ok(start > 0, 'crates.io package step must exist');
  const end = gate.indexOf('step "fixtures match', start);
  assert.ok(end > start, 'crates.io package step must sit before the fixture step');
  const dir = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    writeFileSync(join(bin, 'list.txt'), `${list.join('\n')}\n`);
    const body = cargoFails ? 'echo "stub failure" >&2\nexit 1' : `cat '${join(bin, 'list.txt')}'`;
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\n${body}\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: dir, encoding: 'utf8', timeout: 5000, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test('Given the package list of this repository, when the package step runs, then it passes', () => {
  const result = runPackage();
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('Given an extra path tools/gate.sh, when the package step runs, then it fails and names it', () => {
  const result = runPackage({ list: [...repositoryList(), 'tools/gate.sh'] });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: path not allowed in the package: tools\/gate\.sh/);
});

test('Given a list without LICENSE-MIT, when the package step runs, then it fails', () => {
  const result = runPackage({ list: repositoryList().filter((path) => path !== 'LICENSE-MIT') });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: required path missing from the package: LICENSE-MIT/);
});

test('Given a cargo that exits 1, when the package step runs, then it fails', () => {
  const result = runPackage({ cargoFails: true });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\npermissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  assert.doesNotMatch(workflow, /secrets\./);
  const split = workflow.indexOf('\n  publish-crate:\n');
  const start = workflow.indexOf('\n  check:\n');
  assert.ok(start > 0 && split > start, 'jobs check and publish-crate must exist');
  const check = workflow.slice(start, split);
  const publish = workflow.slice(split);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup|gate-prerequisites/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  assert.match(publish, /^ {6}id-token: write$/m);
  assert.match(publish, /^ {6}contents: read$/m);
  assert.match(publish, /curl -sf "https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}"/);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1\.0\.6/);
  assert.match(publish, /if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  for (const line of workflow.split('\n').filter((item) => /uses:/.test(item))) {
    assert.match(line, /@[0-9a-f]{40}/, line);
  }
  assert.ok(workflow.startsWith('# Publishes to crates.io when a v* tag is pushed. It uses trusted publishing: the job gets a\n'
    + '# short-lived token from crates.io through OpenID Connect, so no stored token is needed.\n'));
}

test('Given the release workflow, when checked, then only a v tag triggers it and it uses trusted publishing without a secret', () => {
  checkReleaseWorkflow(readFileSync(join(root, '.github/workflows/release.yml'), 'utf8'));
});

test('Given a stored token at job level or in a step, when the release workflow is checked, then it fails', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  checkReleaseWorkflow(workflow);
  const jobLevel = workflow.replace('    environment: crates-io\n',
    '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
  const secondStep = workflow + '      - run: cargo --version\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n';
  for (const misplaced of [jobLevel, secondStep]) {
    assert.notEqual(misplaced, workflow);
    assert.throws(() => checkReleaseWorkflow(misplaced), { code: 'ERR_ASSERTION' });
  }
});

test('Given id-token write moved to the check job, when the release workflow is checked, then it fails', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  const moved = workflow
    .replace('    permissions:\n      contents: read\n      id-token: write\n', '    permissions:\n      contents: read\n')
    .replace('    runs-on: ubuntu-24.04\n    steps:\n', '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n');
  assert.notEqual(moved, workflow);
  assert.throws(() => checkReleaseWorkflow(moved), { code: 'ERR_ASSERTION' });
});

test('Given the crates-io environment removed, when the release workflow is checked, then it fails', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  const noEnvironment = workflow.replace('    environment: crates-io\n', '');
  assert.notEqual(noEnvironment, workflow);
  assert.throws(() => checkReleaseWorkflow(noEnvironment), { code: 'ERR_ASSERTION' });
});

test('Given CI, when read, then push and pull requests run setup, tests and the gate with pinned actions', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\n(?=concurrency:)/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
  assert.match(workflow, /rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay/);
  const commands = [
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ];
  let previous = -1;
  for (const command of commands) {
    const at = workflow.indexOf(command);
    assert.ok(at > previous, `${command} must appear in order`);
    previous = at;
  }
  const uses = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(uses.length, 3);
  for (const line of uses) assert.match(line, /uses: [\w./-]+@[a-f0-9]{40} # v[\d.]+$/);
  assertPass(runGate({ workflow }));
});

for (const metadata of [null, [], { creators: [] }]) {
  test(`Given malformed metadata ${JSON.stringify(metadata)}, when checked, then it fails`, () => {
    assert.equal(runRelease({ zenodo: JSON.stringify(metadata) }).status, 1);
  });
}

test('Given a filled ORCID on a second creator, when checked, then it fails', () => {
  const metadata = JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8'));
  metadata.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' });
  assert.equal(runRelease({ zenodo: JSON.stringify(metadata) }).status, 1);
});

test('Given runner setup, when checked, then its shell syntax and pinned prerequisites are present', () => {
  const path = join(root, '.github/workflows/gate-setup.sh');
  const setup = readFileSync(path, 'utf8');
  const result = spawnSync('/bin/bash', ['-n', path], { encoding: 'utf8', timeout: 5000 });
  assert.equal(result.status, 0, result.stderr);
  for (const target of targets) assert.ok(setup.includes(target), target);
  for (const prerequisite of [
    'binutils', 'build-essential', 'clang-tidy', 'cppcheck', 'gcc-mingw-w64-x86-64',
    'libffi-platypus-perl', 'octave-dev', 'libperl-critic-perl', 'libtest2-suite-perl',
    'octave', 'cpanminus', 'Perl::Tidy@20260826', 'wine', 'wine64', 'typescript@5.9.3', 'ruff==0.17.6',
    'miss_hit==0.9.44', 'mvdan.cc/gofumpt@v0.8.0',
    'golang.org/x/tools/cmd/goimports@v0.31.0', 'honnef.co/go/tools/cmd/staticcheck@v0.8.2',
    'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0',
    'eslint@', 'prettier@', 'typescript-eslint@', '@types/node@',
  ]) assert.ok(setup.includes(prerequisite), prerequisite);
  assert.match(setup, /^cargo fetch --locked$/m);
  const manifests = [...gate.matchAll(/--manifest-path ([\w/.-]+)/g)].map((match) => match[1]);
  for (const manifest of manifests) assert.ok(setup.includes(`cargo fetch --locked --manifest-path ${manifest}`));
});

test('Given runner setup, when Perl::Tidy is set up, then one fixed version is installed and not the apt package', () => {
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  assert.match(setup, /^sudo cpanm --notest Perl::Tidy@\d{8}$/m, 'Perl::Tidy');
  assert.doesNotMatch(setup, /\bperltidy\b/, 'perltidy');
});
