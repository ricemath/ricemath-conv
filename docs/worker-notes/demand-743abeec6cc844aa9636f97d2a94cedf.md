Port the method selection, overlap-add, and automatic Go APIs from the repository Rust formulas.
Write table-driven fixture and behavior tests first, then preserve Rust validation and arithmetic order.
Restrict implementation edits to the six assigned Go files; run focused tests and the declared project gate.
Tests for overlap-add replays, arithmetic equality, auto dispatch, locality and layout are written first; checking the expected missing-symbol failure before implementing the APIs. The cost API int/uint inconsistency is pending clarification.
- 2026-12-03T04:23:25Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-743abeec6cc844aa9636f97d2a94cedf.md, go/auto_test.go, go/method_test.go, go/overlap_add.go, go/overlap_add_test.go.
All focused tests pass: 1100 exact cost/choice rows and all overlap-add/auto float replays in both precisions. Next verify batch/axis fixture routes and tighten the added-line budget before the full gate.
The first focused run is green; cost APIs use uint to preserve the full fixture domain, consistent with existing Go helpers. Adding batch/axis fixture replays and checking race/lints; omitting the two large monotonic-cost and one-to-five-block property ports if needed for the 800-line limit.
The full gate passed Rust, fixture integrity and no_std checks, then stopped because staticcheck attempted to write a read-only cache. Rerun with tool caches in /tmp after resolving new test lint and line-budget issues.
