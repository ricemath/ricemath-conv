Inspect the two Go errcheck sites and the lint baseline under the repository rules.
Replace ignored errors with explicit test failures while preserving numerical operations.
Run focused Go tests, lint checks, and the declared project gate.
Keep changes limited to the named sites, matching baseline entries, and this required record.
Inspection found Wiener already fixed and no matching baseline entries; stream still discards StreamScratchLen's error. Initial lint invocation at the Rust root lacked a Go module; rerunning in go/ before editing.
Explicitly handle the stream scratch error with zero scratch, preserving validation in ComputeOverlapSave. Focused stream/Wiener tests passed before and after (0.079 s / 0.165 s); full gate and post-change Go lint are running.
Go lint reports zero issues; gate passed Rust/std/no_std, fixtures, and docs, then staticcheck failed to write its external read-only cache. Rerun the unchanged gate with writable tool cache environment paths under target/.
Writable cache paths resolved the environment failure: gate Go build/vet/formatters/staticcheck/golangci-lint passed with zero issues. Race tests and remaining language checks are next; numerical code and public API remain unchanged.
Completed: unchanged project gate ended GATE GREEN with writable cache environment overrides; focused Go tests and lint passed, and diff whitespace checks passed. Wiener and matching baseline entries were already cleared in the base, so only stream error handling needed code changes. Gate skipped unavailable Perl tools/runtime tests as declared.
