# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, decisions D-1 to D-7, design points G1 to G8,
fixture layout, rows).

## 1. Sources (provenance)

1. Use only the sources in `PROVENANCE.md`. To add a source: check its licence, then add a row to
   `PROVENANCE.md` first. No standard is a source (see item 7).
2. The crate holds the mathematics of discrete convolution, correlation, the radix-2 FFT and Wiener
   deconvolution only. Numbers in tests and docs are test numbers.
3. Do not read, download, run or copy the code of another convolution or FFT library (scipy.signal,
   numpy.fft, rustfft, fft-convolver, FFTW, pocketfft, ROOT and others). The generator calls scipy
   and numpy for route X values only; their source is not read.
4. Write the Rust code new from the formulas in the spec and the stub doc.
5. Dependencies of the library: `libm` and the checked shared number crate (alias `num_core`) in
   `vendor/generated/num-core/`. No other dependency, no dev-dependency and no other ricemath
   crate without the owner's approval. Tests may call `libm`.
6. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.
7. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
8. Write "the formula is published in ...". Do not write that a paper makes a work public domain.
9. A function whose only named source is a paid standard stays in `docs/missing-citations.txt` with the
   reason "only a paid standard; closed by the owner's decision of 2026-12-25", with a comment of the
   same words beside its code. Do not extend it.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py` and the float mirror `tools/oracle/mirror.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md`
   ("Fixture rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O and route S (mpmath and Python
   `Fraction`) and route X (scipy.signal, numpy.fft) share no code with the crate. Route P is in the
   test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy and scipy versions,
   the date and the rules. The tolerance of each row is in the row. The layout is in `PLAN.md`,
   section "Fixture layout"; the reader is `tests/common/mod.rs`.
6. The generator needs mpmath, numpy and scipy (the oracle environment). The gate does not run it and
   needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), makes its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It edits no other file:
   not `src/lib.rs`, `src/float.rs`, `src/complex.rs`, `src/sample.rs`, `src/error.rs`, `src/mode.rs`,
   `src/fft.rs`, the seed modules `src/direct.rs` and `src/fftconv.rs`, `tests/common/`, `tools/`,
   `README.md`, `CHANGELOG.md`, `PLAN.md` or `Cargo.toml`. It may call the crate-internal helpers of
   those files (`crate::mode::check_linear`, `crate::error::{invalid, at_least, not_empty}`,
   `crate::fft::{twiddles, fft}`, `crate::fftconv::{split_scratch, load}`,
   `crate::sample::all_finite`, `crate::float::index_f64`) and their public items.
2. The stub module doc gives the signatures, the input rules and the method. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `#[allow]` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the
   float methods of `std`. Test files in `tests/` may use `std`.
9. This repository has no Python tests. Prove each criterion of a row with Rust tests.
10. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method
    section in `docs/methods/<module>.md` (form in `docs/bibliography/README.md`).
    `python3 -I tools/bibliography.py --check` (in the gate) fails without them. The checker is
    tested by the Rust test `tests/bibliography.rs`, which runs it on small samples.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it),
   `via` (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A
   missing locator is written `missing`. In the seed every citation is `read: none`.

## 5. Lint standard v1

1. This crate follows lint standard v1 (`tools/lint/`): the lint tables of `Cargo.toml`,
   `.cargo/config.toml`, `tools/lint/clippy.toml`, `tools/lint/ruff.toml` and the checker
   `tools/lint/check_lints.py`. New code passes it. No row weakens `tools/lint/` or the lint tables.
2. An exception is an item-level `#[expect(<lint>, reason = "...")]`, never `#[allow]`. Each exception
   is counted in `tools/lint/baseline.txt` (today: `src/float.rs 1`, the f64 to f32 narrowing). A row
   that adds an exception changes its count in the same commit; the aim is an empty baseline.
3. Python files have no `# noqa`. Python exceptions are pairs in `tools/lint/ruff-baseline.toml`
   (today: `tools/lint/check_lints.py` S603, the call of ruff; the oracle files FBT001 (boolean flags
   of the formulas), and `gen_fixtures.py` C901, PLR0913, PLR0915, PLR0917 (the row builders) and
   S311 (a seeded `random.Random` for test signals)).
4. Library code may not index slices (`indexing_slicing`): use iterators, `get`, `split_at_mut`,
   `chunks_exact_mut` and `zip`. Tests may index. Tests compare floats by bits or by a bound
   (`float_cmp` is denied).

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All float math that
   is not plain IEEE arithmetic goes through `libm` (through the `Float` trait).
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library); ruff, gcc and node steps print
   SKIPPED when the tool is missing.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other
   project's tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::Conv) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.conv`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `CONV`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. Java rows edit `java/`, the gate, and user pages named by their task. Java uses the JDK Foreign Function and Memory API, no JNI or third-party dependency; executable tests use plain Java main methods.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, decisions, design points, routes, rows, later work |
| `src/float.rs`, `src/complex.rs`, `src/sample.rs`, `src/error.rs`, `src/mode.rs`, `src/fft.rs` | The shared API: float trait, complex type, sample trait, error type and checks, modes, methods and length helpers, the private FFT (seed; rows do not edit) |
| `src/direct.rs`, `src/fftconv.rs` | The seed modules: direct sums and the FFT method; the models for a function, its docs and its tests |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures, input rules and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values (`values.tsv`, `values_f32.tsv`, `exact.tsv`) and their MANIFEST |
| `tools/oracle/` | The oracle (mpmath, Python `Fraction`), the float mirror (numpy) and the fixture generator (route X with scipy and numpy) |
| `tools/lint/` | Lint standard v1 |
| `spec/` | One spec per module |
| `docs/` | Generated reports (made by rows) |
| `kotlin/`, `php/`, `swift/`, `vb/` | One folder for each language: its package, its tests, its page and its own `gate.sh`; a task of one language changes only its folder and its generator in `tools/` |

## C library error details
The last argument is a caller-owned detail pointer; null is allowed.
The fixed kind, kind-name and version functions have no detail argument.
`Fault` holds a failure; `finish` writes the whole detail once and returns the code.
Check null pointers first, call the core, write outputs only on success, then write detail.
Only numeric fields present in the core error set a detail field and its bit.
Text fields use the core argument name and reason, truncated at a character boundary.
No error state is stored in the library.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio`
to src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list.
Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
