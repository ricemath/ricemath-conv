This attempt addresses the author post-check: reduce the Wiener NSR/GCV change to the 400-line budget.
Read repository scope and provenance, inspect the existing implementation and reuse oracle helpers where useful.
Preserve behavior and fixture provenance, then run focused Rust tests and the declared gate.
Inspected the existing row: 470 code/spec/generator lines; focus on shared validation/filtering and simpler test and serialization code.
Focused tests pass before reduction. Reused common oracle layout and power-of-two helpers; consolidating validation cases while retaining every edge case and full-precision reference comparisons.
