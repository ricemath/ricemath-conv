Implement the first C library row within its named file scope after reading the plan, provenance, core error API and lint rules. Write boundary unit tests first, then implement stateless codes, details and exports; run focused Rust checks and the repository gate; record outcomes here.
- 2026-12-03T06:14:26Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-a0a31fcbc80f4dca863fe348d999198b.md.
Tests first failed because the C crate did not exist; the implementation now passes all five focused tests, replaying exact output_len rows through both exports.
Clippy exposed core-path, MSRV const-context and safety-comment issues; all are corrected without lint exceptions, and the required no_std rlib command passes.
The full gate is running; to meet the row size limit, tests now use the requested representative fixture input plus explicit error and null cases.
A shortened test reused the success output without resetting its sentinel; corrected the test setup and reran the focused tests and gate.
The gate passed Rust tests/docs, then Go staticcheck hit a read-only cache; rerunning with XDG_CACHE_HOME in /tmp.
- 2026-12-03T06:21:29Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-a0a31fcbc80f4dca863fe348d999198b.md.
- 2026-12-03T06:22:30Z launcher: no commit for 60 s; 603 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-a0a31fcbc80f4dca863fe348d999198b.md.
Completed: five boundary tests and the required no_std rlib build pass; the full gate with its temporary cache exits 0 with last line GATE GREEN. No core API change or lint exception was needed.
