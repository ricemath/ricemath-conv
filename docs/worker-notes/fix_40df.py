import sys
path = sys.argv[1]
text = open(path, encoding="utf8").read()
start = text.index("function checkReleaseWorkflow(workflow) {")
end = text.index("test('Given CI, when read, then push and pull requests")
new = r"""function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\npermissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.doesNotMatch(workflow, /CARGO_REGISTRY_TOKEN/);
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

"""
text = text[:start] + new + text[end:]
open(path, "w", encoding="utf8").write(text)
