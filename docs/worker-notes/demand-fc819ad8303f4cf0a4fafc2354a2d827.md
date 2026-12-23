Read the repository plan and provenance before changing the Python binding row.
Check the existing implementation and reproduce the reported refurb failure.
Keep changes within the Python, documentation and tool paths; preserve the core and C API.
Run focused binding checks and the offline project gate, recording concrete results.
The gate is running; refurb reproduced three style findings in existing importer tests. Transform adapters exist but their acceptance regression file is missing; add bounded executable checks.
- 2026-12-23T07:37:00Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/pages/python.md, docs/python.md, docs/worker-notes/demand-fc819ad8303f4cf0a4fafc2354a2d827.md, python/README.md, python/examples/complex_uncertainty.py, python/pyo3/tests/manifest.rs, python/pyo3/tests/test_pyo3_errors.py, python/pyo3/tests/test_pyo3_parity.py, python/pyrmathconv/__init__.py, python/pyrmathconv/__init__.pyi, python/pyrmathconv/_functions.py, python/pyrmathconv/_native.py.
Added seven Node-driven Python acceptance scenarios; first execution exposed test harness quoting and now checks the actual adapters. Gate reached Go checks but its default cache was read-only; rerun uses a temporary writable cache.
Regression tests reproduced f32 negative-underflow acceptance before the fix. Validation now checks original finite nonnegative values before narrowing, and rejects range overflow after narrowing. Refurb style fixes are applied.
Six scenarios passed; corrected the circular reference fold order and now condition L-curve Monte Carlo on its selected strength, matching documented assumptions. Added NSR/GCV generated fixture replay and wired both ctypes and installed-wheel checks into the gate.
Seven acceptance scenarios and 151 focused importer tests pass. Full gate passed Go with the temporary cache, Java, C, WebAssembly and Perl and is building the Python wheel. Next verify the installed compiled backend and finish the remaining gate stages.
