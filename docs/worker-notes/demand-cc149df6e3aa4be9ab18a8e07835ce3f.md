I will inspect the specified functions and existing test helpers, then add tests for the eight reported mutations.
Production code, fixtures, tools, and specs will remain unchanged.
I will verify each mutation with cargo-mutants or temporary manual edits, restore production code, and run the project gate.
The initial mutation run is active (243 mutants); six of the eight listed changes appear equivalent, with two observable boundary gaps covered by new integration tests.
Both new tests pass in 0.00 seconds on the original code; manual one-at-a-time mutation checks are running, and the report records six equivalence proofs.
Manual mutation checks confirmed both targeted regressions fail with their respective changed operator; production sources were restored, and the full gate is now running.
The gate has passed fixture/spec checks, formatting, Clippy, and lint standard v1; no production source diff remains and the new tests plus report total 87 lines.
