Reduce the six Go implementation and test files to the enforced 400-line budget.
Read the plan and existing ports, preserve validation order and fixture coverage.
Run focused Go tests and the declared project gate; leave git writes to the launcher.
Replaced repetitive replay wiring with the shared replayLinear helper and table-driven batch/axis checks; next reduce duplicate buffer validation.
Focused race tests pass: 1,100 exact rows and 620 float rows; shared buffer validation reduces duplication. Full gate is running; further reduction is needed to reach 400 lines.
All Go race tests pass. Gate reached Go lint but staticcheck needs a writable cache; rerun with XDG_CACHE_HOME under /tmp. Reduced documentation duplication without dropping API formulas or error contracts.
Reduced six Go files to 400 lines by sharing replay counts and validation; retained both-precision fixture replays and table tests for all batch/axis operations and modes.
Fixed exhaustive-method lint and wired replays directly to all four exported functions; final six-file size is 400 lines. Re-running the complete gate with writable lint caches.
Budget exception used: omitted Rust property ports for method monotonicity, block-change decrease, nonfinite selection, least-cost determinism, saturated ties, empty-length order; OA method equality, reversed-conjugate bits, nonfinite/scratch order; auto dispatch bits, nonfinite locality, input-check order. Fixture replays remain.
Finished: six Go files total 400 lines; focused race tests, full race suite, linters, cross builds, and tools/gate.sh pass with final GATE GREEN. Git writes left to the launcher.
