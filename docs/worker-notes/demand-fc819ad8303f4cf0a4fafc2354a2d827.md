Repair the reported Python binding lint and typing findings using existing package conventions.
Preserve transform behavior and public signatures; keep core Rust and C sources unchanged.
Run focused binding and importer checks, then the declared offline project gate.
Replaced opaque binding annotations with callable and container types; first focused Rust-hosted binding run is compiling. Next verify typing and all seven existing criteria checks.
All ten Rust-hosted Python manifest checks passed in 0.72 seconds. Added an executable complex uncertainty example so the public amplitude/phase API has a visible caller for static analysis; full gate is running.
The gate passed Rust and no_std checks, then staticcheck failed because its default cache is read-only. Re-running with XDG_CACHE_HOME under the writable checkout; no source or gate settings changed.
Restored the original std_dev conversion/error behavior using a typed iterable cast. Ruff, Pyright, Refurb and targeted Vulture checks pass; second full gate is using a writable cache.
The executable complex example and its Rust documentation check pass. Public linear stubs now accept the supported complex inputs, and all reported static-analysis findings are clear.
The writable-cache gate now passes Go lint, race tests and cross-builds. Python static checks are clean; waiting for remaining language bindings and wheel validation.
Java header coverage, both floating fixture replays, exact replay and expanded uncertainty checks passed in the full gate. No source changes remain pending verification beyond the ongoing gate.
C header/export checks and documented C examples passed. The full gate is progressing through WebAssembly and the remaining binding checks.
WebAssembly transform checks and Perl suites passed; the gate has reached the Python wheel build and installed-package replay.
Offline wheel creation succeeded; the installed-package tests and downstream gate checks are running.
Installed wheel: 179 tests passed; pyo3 importer/parity suite: 559 passed and 6 skipped; all ten Rust-hosted Python criteria checks passed in 0.83 seconds. MATLAB checks are now running.
Python wheel, importer, fixture, uncertainty and documentation validations are green. MATLAB fixture replay reports 3390 rows with zero differences; waiting for the final gate sections.
MATLAB and Excel checks passed, including 3390 MATLAB fixture rows and 2615 Excel f64 rows. The gate has reached the final XLL cross-build and validation sections.
XLL cross-build and Wine harness passed with zero differences and zero failures. R package installation and tests are the remaining full-gate work.
Completed: all reported lint/type/bloat findings are addressed; targeted static checks and all Python criteria tests pass. Full offline gate exited zero with GATE GREEN after 179 wheel tests, 559 importer/parity tests and all language checks. No core Rust, C ABI, fixtures, plan or operational controls were changed.
