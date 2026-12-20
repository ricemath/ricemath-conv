Read PLAN.md, AGENTS.md, and PROVENANCE.md; the checkout starts clean.
Replace the 11 specified action pins in the three workflows with the supplied SHA and version pairs.
Preserve all workflow inputs and prerequisite fixture strings.
Run the existing Node regression tests and the declared offline project gate; inspect the final diff.
This required session record is the only change outside the workflow uses lines.
Updated all 11 pins; the focused Node suite passed 79/79 tests. The full offline gate is running; no workflow inputs or fixture strings were changed.
Diff validation confirms exactly 11 uses-line changes and no old checkout/setup pins. A byte comparison failed because command output was truncated; git diff --exit-code confirms the prerequisite fixture is unchanged. Gate has passed lint checks and reached cargo tests.
