Reduce the six Go implementation and test files to the enforced 400-line budget.
Read the plan and existing ports, preserve validation order and fixture coverage.
Run focused Go tests and the declared project gate; leave git writes to the launcher.
Replaced repetitive replay wiring with the shared replayLinear helper and table-driven batch/axis checks; next reduce duplicate buffer validation.
Focused race tests pass: 1,100 exact rows and 620 float rows; shared buffer validation reduces duplication. Full gate is running; further reduction is needed to reach 400 lines.
All Go race tests pass. Gate reached Go lint but staticcheck needs a writable cache; rerun with XDG_CACHE_HOME under /tmp. Reduced documentation duplication without dropping API formulas or error contracts.
