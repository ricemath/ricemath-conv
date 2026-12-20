Read PLAN.md, AGENTS.md, and PROVENANCE.md; the checkout starts clean.
Replace the 11 specified action pins in the three workflows with the supplied SHA and version pairs.
Preserve all workflow inputs and prerequisite fixture strings.
Run the existing Node regression tests and the declared offline project gate; inspect the final diff.
This required session record is the only change outside the workflow uses lines.
Updated all 11 pins; the focused Node suite passed 79/79 tests. The full offline gate is running; no workflow inputs or fixture strings were changed.
Diff validation confirms exactly 11 uses-line changes and no old checkout/setup pins. A byte comparison failed because command output was truncated; git diff --exit-code confirms the prerequisite fixture is unchanged. Gate has passed lint checks and reached cargo tests.
- 2026-12-20T16:49:41Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/npm.yml, .github/workflows/release.yml, docs/worker-notes/demand-03d3b582504c4263afcf9ab23cab0f5f.md.
The standard Rust tests and doctests passed, and the generated validation report matches. The gate is now building and testing no_std mode; no source changes are needed.
The gate passed Rust/std/no_std tests, docs, and the microcontroller build, then failed on staticcheck's read-only default cache. Rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp.
Writable temporary caches resolved the staticcheck failure; golangci-lint reports 0 issues. The gate is continuing through Go and language binding checks.
- 2026-12-20T16:51:45Z launcher: no commit for 60 s; 306 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/npm.yml, .github/workflows/release.yml, docs/worker-notes/demand-03d3b582504c4263afcf9ab23cab0f5f.md.
Go race tests passed; cross builds are still running. No further edits to the three workflows have been necessary.
Go cross builds and standalone module tests, C ABI/smoke/examples, and WebAssembly examples passed. The gate has reached Perl checks with the temporary cache workaround.
Perl checks passed, including the distribution build. The Python wheel built successfully; the gate is running its installed-package checks.
Python package/native checks passed (343 tests plus wheel checks). MATLAB lint passed and Octave replay reports 3390 rows, 31 functions, 0 differences. Continuing the remaining binding checks.
MATLAB/Octave checks passed. Excel type checking, lint, formatting, all 19 Node tests, and the add-in build passed. The gate has reached the Windows XLL build.
The XLL cross build and C lint passed; the gate is running its UDF harness under Wine. No additional repository files have been edited.
XLL harness passed: 31 registrations, 2634 replayed fixture rows, 0 differences and 0 failures. Publishing workflow checks passed; the gate is now running R package tests.
Finished: the full offline gate exited 0 with GATE GREEN using writable temporary caches. Focused prerequisite tests passed 79/79. Final scope is the 11 requested workflow uses-line replacements plus this required session record; inputs and fixture strings are unchanged.
