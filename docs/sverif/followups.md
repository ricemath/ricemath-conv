KEY_TAIL: SVERIF-FIX-1-FILL-TEST-GAPS
TITLE: Conv SVERIF fix 1: tests for the statements that SVERIF-2 could not check (core functions, edges, errors)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B, SKIPPED statements). Add tests to tests/sverif.rs for the SKIPPED statements of the report that concern the core crate: D1.1 to D1.11, D2.3, D2.4 (sizes 1, 2, 3, 31, 32, 33, 1000), D2.8 to D2.11, D3.5 to D3.10, D3.12, D3.13, D3.16 to D3.18, D4.1 and D4.3 to D4.9, D4.13, D4.14, and complex samples for the fresh points. No test is ignored: the report found no wrong result. Extend tools/sverif/fresh_points.py for the new rows. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the 12 explicit functions, when x or k is empty, out is short or scratch is short, then the error is InvalidInput with the name of the first bad argument in signature order.
2. Given NaN or infinity at the start, middle and end of x, when convolve, fftconvolve, oaconvolve and convolve_auto run, then the result is local (direct) or all NaN (FFT) as PLAN.md D-4 states.
3. Given fresh Complex<f32> and Complex<f64> points from the oracle, when the six functions of tests/sverif.rs run, then each output is within the route bound.
4. Given fresh (nx, nk) around the cost crossings, when choose_method runs, then it returns the first cheapest method of method_cost, and the same bits in two calls.
5. Given random fresh real inputs, when the properties D4.1, D4.3, D4.4, D4.6 and D4.9 are tested, then each holds within the spec tolerance.

KEY_TAIL: SVERIF-FIX-2-BINDINGS-AND-FAMILIES
TITLE: Conv SVERIF fix 2: check the binding replay tests and the extra families against fresh points
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B). Read the replay tests of capi/tests/, go/*_test.go, python/tests/ and python/pyo3/tests/; list each function or error variant that none of them covers (D5.1 to D5.9). Add fresh-point rows for resample, smoothing, baseline, peaks, volume, circular_2d, batch, axis, direct_fir, exact and the `_u` variants (D2.12 to D2.14) and tests for them in tests/sverif.rs. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. A binding that lacks a function on the base is a finding of grade C. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding on the base, when its replay tests are read, then every public function and error variant not covered is named in docs/sverif/report.md.
2. Given fresh oracle points for the extra families, when the Rust functions run, then each output is within the spec tolerance of the oracle value.
3. Given the `_u` variants, when they run on fresh points, then the output std equals the first-order propagation of the oracle formula.
