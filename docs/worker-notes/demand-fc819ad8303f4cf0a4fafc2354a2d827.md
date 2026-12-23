I will inspect the repository plan and current Python bindings before changing code.
I will fill the required binding and uncertainty gaps using the existing C ABI.
I will validate coverage, fixtures, uncertainty behavior and documentation offline.
I will keep changes within Python, documentation and gate tooling and run the project gate.
The header has real-only C uncertainty exports; I am adding those bindings and preserving the buffer API, with Python complex linear propagation above the real calls.
- 2026-12-23T07:02:10Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-fc819ad8303f4cf0a4fafc2354a2d827.md, python/pyo3/tests/manifest.rs, python/pyrmathconv/_functions.py, python/pyrmathconv/_native.py.
The new header-coverage test failed on the unmodified bindings as expected. Exact and 3-D adapters are written; focused tests now cover uncertainty bits, zero uncertainty and invalid inputs in both precisions. The gate is running.
Both precisions now pass the header, uncertainty parity and invalid-input Rust integration tests. Independent complex covariance and fixed-seed GCV checks and generated fixture replay are added next; no core or C source changed.
The gate passed core tests and no_std checks, then staticcheck failed because its default cache is outside the writable checkout. I restarted the same gate with XDG_CACHE_HOME under target/. Linear covariance and seeded nonlinear propagation checks pass.
Documentation now specifies every requested transform, units, buffer lengths and propagation assumptions, with an executable uncertainty example. The gate cache override worked: Go static analysis passes and the gate continues through importer checks.
All seven acceptance scenarios now have Rust integration tests, including concurrent importer isolation. I corrected clippy raw-string formatting and added checks against the installed wheel when available; the offline gate is still running cross-platform checks.
The ten Rust integration tests pass in 0.35 seconds, including seven new acceptance checks. Public stubs parse, strict adapter lint passes, and Java gate checks pass; final wheel and cross-language gate checks remain.
The wheel built offline and all 13 existing wheel importer tests passed. Final acceptance tests now also exercise the installed wheel and f32 complex covariance; the gate is completing the remaining checks.
