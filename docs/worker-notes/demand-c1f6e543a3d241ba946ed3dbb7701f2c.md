This attempt addresses the author post-check: reduce the Wiener NSR/GCV change to the 400-line budget.
Read repository scope and provenance, inspect the existing implementation and reuse oracle helpers where useful.
Preserve behavior and fixture provenance, then run focused Rust tests and the declared gate.
Inspected the existing row: 470 code/spec/generator lines; focus on shared validation/filtering and simpler test and serialization code.
Focused tests pass before reduction. Reused common oracle layout and power-of-two helpers; consolidating validation cases while retaining every edge case and full-precision reference comparisons.
Consolidated edge cases into generated error rows: all 41 rows per type pass in 0.04 s; sentinel handling now passes exactly the requested output length. Replaced duplicate loader setup with standard runpy.
Full gate passed, including no_std and microcontroller checks. Keeping headroom below 400 lines and checking generator reproducibility after helper reuse.
Finished: 386 code/spec/generator lines (below 400); 41 generated rows per type and route P pass; generator reproduces its data byte-for-byte; final gate ends GATE GREEN.
