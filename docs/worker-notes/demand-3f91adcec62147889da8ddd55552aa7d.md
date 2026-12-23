I will verify source-derived Go API coverage and both fixture precisions against the merged implementation.
I will add missing integration checks and document uncertainty inputs, outputs, assumptions, and an executable example.
Changes stay within Go, documentation, and necessary gate integration; core Rust and C remain unchanged.
I will run focused Go tests and the declared offline gate, recording concrete results.
Source audit: existing Rust runtime comparisons cover both precisions; the API inventory omits new modules and README contains stale uncertainty exclusions. Adding source-derived integration checks and fixture-backed measured replay next.
- 2026-12-23T07:29:52Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: CHANGELOG.md, README.md, cobol/copy/RMCONV-ARGS.cpy, cobol/copy/RMCONV-CALLS.cpy, cobol/src/float_args.c, cobol/tests/functions.cob, cobol/tests/replay-values.cob, cobol/tests/run.sh, cobol/tests/uncertainty.cob, docs/bindings-coverage.mjs, docs/cobol.md, docs/excel.md.
Red test confirmed: documentation checks fail for missing measured/exact function contracts. Added contracts and independent-error assumptions; existing example runner will execute the new value-plus-uncertainty fragment.
Focused source coverage, README executable examples, and both-precision Rust reference comparisons pass (5.453 s). Adding measured replay over generated finite fixture inputs; no fixture sources or values are changed.
Fixture extension exposed expected API differences (3-D shape error naming and direct circular NaN locality versus FFT oracle X); retaining original semantics. Float32 variance cancellation requires a variance-scale bound, rather than a fixed standard-deviation bound. Gate reached Go lint but its default cache is read-only; retrying with writable tool caches.
Source coverage, documentation contracts, and executable README example pass. Measured replay now compares variance before sqrt with an epsilon/variance-scale FFT bound and records the circular nonfinite X limitation explicitly. Retrying gate with writable staticcheck/golangci caches.
Added measured Wiener fixture replay and mutation checks proving source-derived API comparison rejects removed exports and newly unmapped reference APIs. Existing generated fixtures, Rust and C remain unchanged.
All Go tests pass offline (8.657 s); source-derived API, generated fixture replay, README execution and runtime Rust comparisons are included. Page checks and golangci-lint pass; gate has passed Rust, no_std and Go lint and is running race tests.
Gate Go race tests pass (13.732 s); cross-platform builds are running. Source mappings reject synthetic missing APIs, and no core/C/fixture files changed. Remaining work is final gate completion and scope verification.
All 28 new test/subtest cases passed; maximum observed duration 0.21 s. The integration inventory maps 52 numeric reference APIs. Final diff checks confirm unchanged Rust, C and generated fixtures.
Gate completed Go cross-platform builds and reached the standalone-module check. Scope is four files: Go README, two Go integration tests, and this required narrative note; 625 added lines remain below the row limit.
Standalone Go module tests pass (3.669 s), along with Java header/fixture/uncertainty checks and C header/smoke checks. Gate is continuing through the existing language integrations.
C documentation examples pass; WebAssembly documentation/build checks are running. No further implementation edits are needed after full Go test and lint success.
WebAssembly documentation examples and JavaScript uncertainty/header coverage pass. Gate is now checking Perl; the Go change remains fully tested and lint-clean.
Waiting for the remaining declared gate integrations; no implementation failures remain. Perl syntax and severity-3 lint checks have passed.
Perl integration tests pass (303 tests) and the standalone distribution smoke test is running. The final deliverable still changes only the four authorized Go/documentation files.
Perl standalone distribution tests also pass (151 tests). Gate has reached the offline Python wheel build; awaiting remaining binding checks before recording the final result.
Offline Python wheel installation/replay passes (13 tests); native pyo3 lint passes. Gate continues with native-module and remaining language checks.
Python native checks pass (343 passed, 6 skipped); MATLAB lint and 3390-row replay pass with zero differences. Awaiting the final Excel/XLL and later gate steps.
Excel strict type/lint/build checks and all 20 Node tests pass; wasm replay has 3390 equal-bit rows. Gate is building the Windows XLL dependency.
Windows C static dependency compiled successfully; XLL cross-build is running with warnings treated as errors. Awaiting final gate completion.
XLL cross-build and static analysis pass. The existing Wine UDF harness is running; all requested Go work is complete and verified.
XLL reports zero differences and zero failures; R reports 853 passes; all four remaining header-coverage tests pass. Gate is executing final Fortran/COBOL checks.
COMPLETE: declared offline gate exited 0 with final line GATE GREEN using writable lint caches. All Go tests, both-precision Rust comparisons, 52-API coverage, executable uncertainty example, duration checks and final scope checks passed.
