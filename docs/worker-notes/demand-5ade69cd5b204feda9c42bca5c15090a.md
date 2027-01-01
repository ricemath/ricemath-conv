Continue the existing C number forms implementation and retain the packet criteria.
Read repository rules and inspect the retained coverage failures before editing.
Fix coverage consumers for generated number forms, then run focused tests and lint steps.
The full gate is reserved for factory validation by the session instructions.
Confirmed earlier retained fixes exist; XLL page lacks the exclusion line its harness reads. Added a regression before fixing the page. mw-test failed before execution because it passes unsupported --collect-only to cargo; use focused cargo targets directly.
The new regression failed on the retained base with “XLL page omits gaussian_kernel_len_ratio”. Added both exported forms to the harness-readable page line with the existing deferral reason; now validate C targets and the actual XLL harness.
Focused C tests pass (3 replay and 9 resample/number-form tests); root API names, page text, release-job coverage and all 82 sverif tests pass. Windows C library build and lint checks are running; next run the XLL executable and header-generator checks.
Rust formatting, C API Clippy with warnings denied, lint-standard checks/self-test, and Ruff pass. Header generators passed except the COBOL generator requires normal Python import paths rather than -I; rerun it normally. The first XLL section extraction used stale line numbers; rerun by section markers.
All header generators now pass (COBOL without isolated mode), PHP coverage passes for 185 symbols, and all eight shared language-coverage checks pass. The XLL gate-block invocation hit a shell parse error; inspect the exact flag line and invoke the focused build directly.
Workspace Clippy passes with -D warnings. The direct XLL link needs the Rust target's full native-library list (the fallback misses WaitOnAddress); obtain that list before rerunning. No source or API changes are needed for this link setup.
Go reference API and documentation coverage pass. Added the XLL regression fix to the task changelog part and rejoined; parts and formatting checks pass. Native-link flags are now taken from the Rust target's printed artifact list; XLL harness and analyzers are running.
