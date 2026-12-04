import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go', 'gofumpt',
  'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile', 'nm',
  'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'podchecker', 'prove', 'ruff',
  'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc', 'eslint', 'prettier',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const packages = ['@types/node', 'typescript-eslint'];
const marker = 'step "fixtures match';

function runGate({
  missingTool, missingTarget, rustupFails, missingModule, missingComponent, missingPackage, workflow,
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
    const blockCargo = missingTool || missingTarget || rustupFails || missingModule || missingPackage;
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
      env: { HOME: bin, PATH: bin },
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
