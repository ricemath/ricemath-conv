# Release checklist 0.1 (owner steps)

This row publishes nothing. The crate keeps `publish = false`; the owner does the first publish.

## Steps

1. Confirm the crate name `ricemath-conv`, the version number (decision D-6 in `PLAN.md`: `0.1.0` or a
   `0.0.x` seed number) and the scope (1-D only; N-d, batches, NTT, Tikhonov and Richardson-Lucy are 0.2).
2. Remove `publish = false` from `Cargo.toml`.
3. Run `tools/gate.sh`; its last line must be `GATE GREEN`.
4. Run `cargo package --offline --locked --list` and compare it with the file list below.
5. Run `cargo publish --dry-run`.
6. Run `cargo publish`.
7. Tag `v0.1.0` (use the version of step 1).

## Package file list

Output of `cargo package --offline --locked --list --allow-dirty` (the run also lists the worker note
file of the factory run, `docs/worker-notes/...`; it is not in a clean checkout and is not shown):

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/validation-report.json`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/auto.yaml`
- `spec/circular.yaml`
- `spec/direct.yaml`
- `spec/fftconv.yaml`
- `spec/method.yaml`
- `spec/mode.yaml`
- `spec/overlap_add.yaml`
- `spec/stream.yaml`
- `spec/wiener.yaml`
- `src/auto.rs`
- `src/circular.rs`
- `src/complex.rs`
- `src/direct.rs`
- `src/error.rs`
- `src/fft.rs`
- `src/fftconv.rs`
- `src/float.rs`
- `src/lib.rs`
- `src/method.rs`
- `src/mode.rs`
- `src/overlap_add.rs`
- `src/sample.rs`
- `src/stream.rs`
- `src/wiener.rs`
- `tests/auto.rs`
- `tests/circular.rs`
- `tests/common/mod.rs`
- `tests/direct.rs`
- `tests/fftconv.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/exact.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/method.rs`
- `tests/mode.rs`
- `tests/overlap_add.rs`
- `tests/replay_guard.rs`
- `tests/stream.rs`
- `tests/wiener.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

The list shows that `tests/fixtures/` (`MANIFEST`, `exact.tsv`, `values.tsv`, `values_f32.tsv`; about
5 MB together, the two float files about 2.5 MB each) and `tools/` (gate, lint and oracle files) are in
the package. Tests and the gate need them. The owner decides whether the package holds the fixture
files; to leave them out, add an `exclude` or `include` list to `Cargo.toml` (then `cargo test` of the
packaged crate needs the fixtures and fails without them).

## crates.io package

Gate step `crates.io package: file list and size` (output on this repository):

    crates.io package: 61 files, archive 1230177 bytes

Extra paths of the `include` list in `Cargo.toml` (tuple `EXTRA` of the gate step): none. The data
files of the function tests are in `tests/data/` and `tests/fixtures/`, inside `/tests/**`.

Left out of the package by `!` entries at the end of `include` (owner answer 2026-12-07: the package
holds the crate and the tests of its functions, not the tests of the repository):

- `tests/doc_examples.rs`: reads `docs/guide/`, `docs/metadata.toml`, and checks that each link of
  `README.md` (to `PLAN.md`, `spec/`, the `docs/` pages) resolves.
- `tests/lint_standard.rs`: runs `tools/lint/check_lints.py --self-test`, which reads the workspace
  lint tables of the repository `Cargo.toml` (cargo writes a normalized `Cargo.toml` in the package).
- `examples/validation_report.rs`: compares its output with `docs/validation-report.json`
  (`include_bytes!`).

Trusted publishing, owner steps after the first publish by hand:

1. crates.io: crate `ricemath-conv`, Settings, Trusted Publishing, add a GitHub publisher:
   repository `ricemath/ricemath-conv-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository settings, Environments, add `crates-io` with required reviewers.
3. Later versions: push a tag `v<version>`; `.github/workflows/release.yml` runs the gate, checks the
   tag against `Cargo.toml`, and publishes only a version that is not already present in the registry.

Proof (run once, not a gate step), last line of each command:

- `cargo package --allow-dirty --offline`:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.63s``
- `cargo test --offline` in a copy of `package/ricemath-conv-0.1.0/` in a temporary folder outside
  the repository: ``error: test failed, to rerun pass `--test lint_standard` `` (exit 101). All other
  test targets passed, `tests/doc_examples.rs` included (the earlier list held the documents).
  The temporary folder is removed.

These two lines are from the first run, with the earlier `include` list that held the documents,
`tools/lint/check_lints.py` and `PLAN.md`. The current list leaves out `tests/lint_standard.rs`, the
only failing target, and the two repository checks above. OPEN: run both commands again with the
current list and write their last lines here; the second run could not call `cargo` outside
`tools/gate.sh`.

## Open points (PLAN.md, "Not measured or not done in the seed")

- No book or paper was read: the citations are `read: none` with locator `missing`.
- Speed is not measured; the cost model (G8) is not calibrated (milestone M3 is later work).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- The fixtures assume a 64-bit `usize`; the microcontroller target is built, not tested.
- No CI workflow file: adding one is an owner step.
