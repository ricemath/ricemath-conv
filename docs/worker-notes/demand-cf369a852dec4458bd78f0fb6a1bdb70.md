Continue the existing C number-form implementation and resolve retained review failures.
Read PLAN.md and AGENTS.md, then inspect C symbol coverage and Go exclusions.
Keep public behavior and fixtures unchanged; run focused tests and relevant lint checks.
The factory will run the whole gate; this session will not invoke it.
The C-header base-count fix is already present; Go still includes the C ratio/i64 forms despite documented deferral. Initial mw-test calls used unsupported command syntax; corrected to Rust test paths, and Go uses its native focused command because mw-test config invokes Cargo.
Reproduced both retained Go failures and confirmed the existing C-header count test passes. Added a source-derived C inventory filter and a regression test retaining orphan suffix names, unknown helpers, and existing f32 APIs; running focused C and Go checks next.
Focused Go tests pass with the race detector (1.676 s); C form tests and Rust sverif/api_names/number_forms pass. Cargo fmt, workspace Clippy -D warnings, lint checker/self-test and Ruff pass. Header generators for C, PHP, Swift, Kotlin, keep and MATLAB pass --check; language coverage reports 183 functions across 13 languages.
The additional Node binding-coverage check failed: it did not read the existing shared language-coverage exceptions. Updated it to consume per-language exceptions with nonempty reasons, and added a parser regression for wrong-language and missing-reason rows; rerunning focused coverage.
