I will reproduce the retained Excel lint and documentation gate failures.
I will keep the existing transform bindings and acceptance criteria intact.
I will fix only the necessary package or documentation code, then run focused checks and the project gate.
Reproduced 21 canonical-page wording failures; strict Excel ESLint already passes. Aligned the existing Excel paragraphs with the canonical guide; the page checker now passes. Next: focused package and formatting checks.
Excel strict TypeScript, ESLint, Prettier and generated metadata checks pass. The full gate has passed page validation and initial lint checks and is building the Rust test targets; no package source changes are needed so far.
