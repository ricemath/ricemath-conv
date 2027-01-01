# Open independent-verification findings

Rechecked 2027-01-01 against 9533914502e9c044a44db42175f76209e4a4a0cb.
Current grade: B. This is the current open-work list, replacing the old repair
plans; it does not change any existing task plan or authorize implementation.
See report.md for the commands, closed findings and final grade.

| Finding | Statements | Remaining observable evidence |
|---|---|---|
| F1 (B) | D1.11, D1.15 | Compare every published spec signature, including associated methods and aliases, with compiling f32/f64 calls. The remaining-family calls pass, but are not an exhaustive signature matrix. |
| F1 (B) | D2.12 | Complete the stated fresh SciPy comparison matrix. The missing numerical families now pass independent Python formulas, and 73 focused family tests pass. Formula agreement does not by itself establish every stated upstream comparison. |
| F1 (B) | D2.13 | Audit every uncertainty form against its defined first-order formula, including the selected fixed-strength L-curve result. Do not substitute uncertainty through corner selection for the fixed-strength contract. New Fourier/Wiener/NSR/GCV/peak uncertainty checks pass in both precisions. |
| F2 (B, scope limit) | D1.13 | Reconcile the historical scope statement with the plan/spec omission of correlation_lags, convolve2d and correlate2d. Their absence is confirmed, but this recheck cannot add APIs or rewrite the definitions of done. |
| F3 (B) | D5.3 | Run the compiled WebAssembly exposure/error probe and reconcile every public family. The attempted extended.mjs command stops at its missing-module setup assertion. Status/code distinctions of ConvError must be tested as implemented; C equality is not JS proof. |
| F3 (B) | D5.6 | Complete the ctypes public-name and exception-class matrix. The focused Node header, fixture, invalid-uncertainty and baseline/peak checks provide only their named coverage. |
| F3 (B) | D5.7 | Build the pyo3 extension and run its full ctypes-name and exception parity checks. Direct import currently raises ModuleNotFoundError for that extension. Reading the test definitions cannot close the runtime claim. |
| F3 (B) | D5.8, D5.9 | Complete all-binding fixture and fresh-point parity, including f32/f64, errors and standard deviations. The 37 passing C tests and focused ctypes replay are partial evidence. |
| F4 (B) | D6.2 | Audit every function doc for units, range, citation and rounding. Unread sources remain read:none/locator:missing; no fabricated locator or prohibited source can close a citation. No finding was shown to depend solely on a paid standard. |
| F4 (B) | D6.5 | Reconcile the README inventory with Rust/Go spelling mappings. Literal counts: 38 absent names in root README, 55 in Go README, zero in Python README. All 79 Go API mappings exist; README word counts cannot establish missing Go APIs. |
| F5 (B, reproducibility limit) | D7.1 | Reproduce original fixtures in the recorded oracle environment before attributing float differences to a cause. Current headers and installed versions differ. Original MANIFEST integrity passes; committed fixtures and tolerances remain unchanged. |
| F6 (B, tool/run limits) | cargo public-api, cargo llvm-cov | Optional public-api is unavailable; no compatibility diff was run. Coverage is deferred to factory validation by the session rules. Neither substitutes for numerical proof. |

Closed: the historical missing-Go-FIR grade-C finding (D5.4), Go error-type
mapping (D5.5), the independent-route audit (D7.4), and the named remaining
numerical repair subset. Their passing evidence is in report.md. No ignored
verification test was used to conceal an open finding.

Full project gate: deferred to the factory by the explicit session rule. Its
exit status and final GATE GREEN line are still required before merge; no local
full-gate success is claimed.
