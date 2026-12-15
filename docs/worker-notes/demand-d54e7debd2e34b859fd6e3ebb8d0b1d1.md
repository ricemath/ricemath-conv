I will update the release workflow to use the organisation registry secret only in the publish step.
I will retain the existing release checks and add a negative test for misplaced token configuration.
I will first demonstrate the revised check fails against the OIDC workflow, then run the focused checks and project gate offline.
Only the release workflow, its test files, and this required worker note will change.
The revised release test failed against the OIDC workflow as expected; the workflow now uses the organisation secret, and focused checks are next.
Both focused tests pass in milliseconds, including both misplaced-token variants; all 79 gate prerequisite tests passed, and the full offline gate is running.
The gate passed all prerequisite tests, lint checks, Rust tests, doctests, and validation-report comparison; no_std and binding checks are next.
The no_std tests, documentation build, and microcontroller build passed; the gate is now checking Go and other bindings.
The gate stopped at staticcheck because its default cache is read-only in the sandbox; rerunning with XDG_CACHE_HOME under the permitted temporary directory.
The gate rerun with a writable temporary cache is still running; monitoring completion without changing project code.
The gate rerun with a writable temporary cache is still running; monitoring completion without changing project code.
The gate rerun with a writable temporary cache is still running; monitoring completion without changing project code.
The gate rerun with a writable temporary cache is still running; monitoring completion without changing project code.
The gate rerun with a writable temporary cache is still running; monitoring completion without changing project code.
The gate rerun with a writable temporary cache is still running; monitoring completion without changing project code.
The gate continues through the binding and package checks with the writable cache; no project changes are needed while it runs.
The gate continues through the binding and package checks with the writable cache; no project changes are needed while it runs.
The gate continues through the binding and package checks with the writable cache; no project changes are needed while it runs.
The gate continues through the binding and package checks with the writable cache; no project changes are needed while it runs.
The gate continues through the binding and package checks with the writable cache; no project changes are needed while it runs.
The gate continues through the binding and package checks with the writable cache; no project changes are needed while it runs.
The second gate run passed through XLL lint, then Wine could not write under /run/user/1000; rerunning with both cache and runtime directories under the permitted temporary directory.
The gate rerun with writable temporary cache and runtime directories is progressing; awaiting its final result.
The gate rerun with writable temporary cache and runtime directories is progressing; awaiting its final result.
The gate rerun with writable temporary cache and runtime directories is progressing; awaiting its final result.
The gate rerun with writable temporary cache and runtime directories is progressing; awaiting its final result.
The gate rerun with writable temporary cache and runtime directories is progressing; awaiting its final result.
Final: release workflow and regression tests are complete; both focused tests and all 79 prerequisite tests passed. The full gate passed all stages before the Wine harness, which remains blocked by read-only /run/user/1000/wine even with temporary XDG cache and runtime overrides. No publishing, tagging, or pushing was performed.
