I will inspect PLAN.md, repository rules, existing exact-number/error APIs, and the shared number crate.
I will adapt the requested number module to the current library and scope, then integrate its exports and dependency metadata.
I will run the focused Rust tests and lint steps for changed files, avoiding the whole gate per the run instructions.
- 2026-12-31T09:26:48Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-f0dbe6dd631249dba991fef55b2f4279.md.
Focused tests passed: cargo test --offline --locked --lib number::tests (4 tests).
Workspace clippy, fmt, lint checker, Ruff, generated NOTICE check, and NOTICE copy comparisons passed; the whole gate was intentionally not run per session instructions.
Final review: the number module, root exports, both Cargo lock/patch setups, changelog part, lint baseline part, and notices are written and synchronized.
