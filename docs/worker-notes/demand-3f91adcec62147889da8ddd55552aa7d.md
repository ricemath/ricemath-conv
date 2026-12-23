I will verify source-derived Go API coverage and both fixture precisions against the merged implementation.
I will add missing integration checks and document uncertainty inputs, outputs, assumptions, and an executable example.
Changes stay within Go, documentation, and necessary gate integration; core Rust and C remain unchanged.
I will run focused Go tests and the declared offline gate, recording concrete results.
Source audit: existing Rust runtime comparisons cover both precisions; the API inventory omits new modules and README contains stale uncertainty exclusions. Adding source-derived integration checks and fixture-backed measured replay next.
- 2026-12-23T07:29:52Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: CHANGELOG.md, README.md, cobol/copy/RMCONV-ARGS.cpy, cobol/copy/RMCONV-CALLS.cpy, cobol/src/float_args.c, cobol/tests/functions.cob, cobol/tests/replay-values.cob, cobol/tests/run.sh, cobol/tests/uncertainty.cob, docs/bindings-coverage.mjs, docs/cobol.md, docs/excel.md.
Red test confirmed: documentation checks fail for missing measured/exact function contracts. Added contracts and independent-error assumptions; existing example runner will execute the new value-plus-uncertainty fragment.
Focused source coverage, README executable examples, and both-precision Rust reference comparisons pass (5.453 s). Adding measured replay over generated finite fixture inputs; no fixture sources or values are changed.
