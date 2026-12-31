Plan: inspect the number-forms generator, gate wiring, and the reported package check failure.
I will keep changes inside the packet scope and preserve the existing number-forms behavior.
I will identify why the offline gate cannot prepare a local package, then make the smallest viable correction.
I will run focused generator and lint checks; the full gate is prohibited for this run.
Generator --check succeeds. Ruff formatting exposed three long lines; I wrapped those without changing behavior.
The explicit repo Ruff config, formatting check, lint-standard checker, and cargo fmt check now pass.
The retained gate failure is reproducible: offline cargo package cannot resolve required core 0.1.3 (index only has 0.1.2, 0.1.1, 0.1.0). Next I am checking Clippy and deciding whether this needs an owner scope decision.
Clippy passed with warnings denied. I recorded the package resolver issue in NEEDS_OWNER.json because a strict fix requires registry state or an explicitly approved change to the gate's guarantee.
Final state: number-forms implementation and focused lint checks are complete; the retained package-gate failure awaits the owner's choice.
