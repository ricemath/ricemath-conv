I will verify source-derived Go API coverage and both fixture precisions against the merged implementation.
I will add missing integration checks and document uncertainty inputs, outputs, assumptions, and an executable example.
Changes stay within Go, documentation, and necessary gate integration; core Rust and C remain unchanged.
I will run focused Go tests and the declared offline gate, recording concrete results.
Source audit: existing Rust runtime comparisons cover both precisions; the API inventory omits new modules and README contains stale uncertainty exclusions. Adding source-derived integration checks and fixture-backed measured replay next.
