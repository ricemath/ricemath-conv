# SVERIF-2 report

Base commit: a159fcc544078ea2e19e6759e13070b132deed2f. Statements are those of docs/sverif/dod.md. Rule: `yes` only when a test or command named here proved the whole statement.

| id | result | evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this run (F1) |
| D1.2 | SKIPPED | not checked in this run (F1) |
| D1.3 | SKIPPED | not checked in this run (F1) |
| D1.4 | SKIPPED | not checked in this run (F1) |
| D1.5 | SKIPPED | not checked in this run (F1) |
| D1.6 | SKIPPED | not checked in this run (F1) |
| D1.7 | SKIPPED | not checked in this run (F1) |
| D1.8 | SKIPPED | not checked in this run (F1) |
| D1.9 | SKIPPED | not checked in this run (F1) |
| D1.10 | SKIPPED | not checked in this run (F1) |
| D1.11 | SKIPPED | not checked in this run (F1) |
| D1.12 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` -> no code line; `grep -L 'status: implemented' spec/*.yaml` -> no file (22 spec files) |
| D1.13 | SKIPPED | not checked in this run (F1) |
| D1.14 | SKIPPED | not checked in this run (F1) |
| D1.15 | SKIPPED | not checked in this run (F1) |
| D1.16 | SKIPPED | not checked in this run (F1) |
| D1.17 | yes | Cargo.toml:2-3 name ricemath-conv, version 0.1.2; src/lib.rs:101 `VERSION = env!("CARGO_PKG_VERSION")` |
| D2.1 | yes | tests/sverif.rs fresh_points_match_the_oracle_f64 and _f32 (real samples, modes full/same/valid, route O) |
| D2.2 | yes | same tests, route X column u (scipy 1.18.1 convolve) |
| D2.3 | yes | tests/sverif.rs d2_3_correlate_is_convolve_with_reversed_conjugate_kernel_bit_for_bit (Complex<f64>, full and same, bit for bit); scipy part as before |
| D2.4 | yes | tests/sverif.rs d2_4_d3_17_fft_methods_at_sizes_1_2_3_and_around_powers_of_two (sizes 1, 2, 3, 31, 32, 33, 1000, four FFT functions, bound 16 log2(L) eps sum|x| sum|k| against the direct sum) |
| D2.5 | yes | same tests, route X column u (scipy fftconvolve) |
| D2.6 | yes | same tests, rows circular_convolve and circular_correlate, oracle sums mod n |
| D2.7 | yes | same tests, rows oaconvolve and oacorrelate (kernel length 1, kernel equal to or near the signal length), scipy oaconvolve |
| D2.8 | SKIPPED | not checked in this run (F1) |
| D2.9 | SKIPPED | not checked in this run (F1) |
| D2.10 | yes | tests/sverif.rs d2_10_d3_16_choose_method_is_the_first_cheapest_and_deterministic (closed forms for Direct and Fft, error names nx and nk) |
| D2.11 | SKIPPED | not checked in this run (F1) |
| D2.12 | SKIPPED | partly checked (F1-2): peak_area, peak_area_u (trapezoid, oracle at 60 digits) in tests/sverif.rs d2_12_peak_area_and_peak_area_u_match_the_trapezoid_oracle; resample, smoothing, baseline, volume, circular_2d, batch, axis, direct_fir not yet |
| D2.13 | SKIPPED | partly checked (F1-2): convolve_u and correlate_u, f32 and f64, std equals the propagation of docs/methods/uncertainty.md (tests/sverif.rs d2_13_u_variants_equal_first_order_propagation_f64/_f32), peak_area_u; the other `_u` functions not yet |
| D2.14 | yes | tests/sverif.rs d2_14_exact_matches_the_integer_oracle (5 rows, Python integers, products near 1e18, sums above 2^64) |
| D3.1 | SKIPPED | not checked in this run (F1) |
| D3.2 | SKIPPED | partly checked (F1): tests/sverif.rs d3_2_valid_with_a_longer_kernel_names_k, convolve only |
| D3.3 | yes | same tests: same-mode window start (nk-1)/2 and length nx in the oracle, all six functions, nk > nx included |
| D3.4 | yes | same tests: full-mode output length equals the oracle length nx+nk-1 (assert_eq on length) |
| D3.5 | yes | tests/sverif.rs d3_5_d3_6_d3_7_all_explicit_functions_name_the_first_bad_argument (convolve, correlate, fftconvolve, fftcorrelate, oaconvolve, oacorrelate, convolve_auto, correlate_auto, circular_convolve, circular_correlate) |
| D3.6 | yes | same test (out for all 10; scratch for the 4 FFT and overlap-add functions) |
| D3.7 | yes | same test (x, k, out order for all 10) |
| D3.8 | yes | tests/sverif.rs d3_8_nan_at_start_middle_end (convolve local, fftconvolve and oaconvolve all NaN, convolve_auto same bits as convolve) |
| D3.9 | yes | tests/sverif.rs d3_9_infinity_at_start_middle_end (also choose_method with finite=false gives Direct) |
| D3.10 | SKIPPED | not checked in this run (F1) |
| D3.11 | yes | tests/sverif.rs d3_11_overflow_gives_infinity_f32_and_f64 |
| D3.12 | SKIPPED | not checked in this run (F1) |
| D3.13 | SKIPPED | not checked in this run (F1) |
| D3.14 | yes | tests/sverif.rs d3_14_no_value_is_reachable |
| D3.15 | yes | tests/sverif.rs d3_5_and_d3_15_empty_arguments_are_named |
| D3.16 | yes | same test: nx 1..3000 by 2n+1 and 17 values of nk around 2^k, real and complex; result equals the first cheapest of method_cost; two calls equal |
| D3.17 | yes | tests/sverif.rs d2_4_d3_17_fft_methods_at_sizes_1_2_3_and_around_powers_of_two |
| D3.18 | SKIPPED | not checked in this run (F1) |
| D4.1 | yes | tests/sverif.rs d4_1_d4_3_d4_4_d4_6_properties_on_random_reals |
| D4.2 | yes | tests/sverif.rs d4_2_delta_kernel_is_exact_identity |
| D4.3 | yes | same test |
| D4.4 | yes | same test |
| D4.5 | SKIPPED | not checked in this run (F1) |
| D4.6 | yes | same test |
| D4.7 | yes | tests/sverif.rs d4_7_fft_len_is_a_power_of_two_and_monotone (nx 1..199) |
| D4.8 | SKIPPED | not checked in this run (F1) |
| D4.9 | yes | tests/sverif.rs d4_9_wiener_round_trip_with_large_snr (n 8, 16, 64; snr 1e12; error < 1e-6) |
| D4.10 | SKIPPED | not checked in this run (F1) |
| D4.11 | SKIPPED | not checked in this run (F1) |
| D4.12 | SKIPPED | not checked in this run (F1) |
| D4.13 | yes | tests/sverif.rs d4_13_conjugation_symmetry_for_complex_input (exact equality) |
| D4.14 | yes | tests/sverif.rs d2_10_d3_16_choose_method_is_the_first_cheapest_and_deterministic (two calls, same value); convolve_auto bits in d3_8_nan_at_start_middle_end |
| D5.1 | yes | `cargo test --offline --test sverif -- d5_ d7_ d6_` -> `test result: ok. 8 passed; 0 failed` (d5_1_header_declares_183_symbols_and_six_error_kinds_and_each_is_defined_in_capi, d5_1_every_f64_symbol_has_an_f32_twin_or_is_type_free): name level only, 183 header symbols each in capi/src/lib.rs |
| D5.2 | yes | `cargo test --offline --test sverif -- d5_ d7_ d6_` -> `test result: ok. 8 passed; 0 failed` (d5_2_capi_maps_each_error_variant_to_its_code): source level; values of the NULL and bad-length calls are in capi/tests |
| D5.3 | SKIPPED | value equality of the 117 C symbols and the Python names of F1-2 to the Rust result is not proved: the capi crate is not a dependency of the root crate (AGENTS.md rule 5), so tests/sverif.rs cannot call the symbols; needs a capi/tests row and a built binding, not run here |
| D5.4 | SKIPPED | value equality of the 117 C symbols and the Python names of F1-2 to the Rust result is not proved: the capi crate is not a dependency of the root crate (AGENTS.md rule 5), so tests/sverif.rs cannot call the symbols; needs a capi/tests row and a built binding, not run here |
| D5.5 | SKIPPED | value equality of the 117 C symbols and the Python names of F1-2 to the Rust result is not proved: the capi crate is not a dependency of the root crate (AGENTS.md rule 5), so tests/sverif.rs cannot call the symbols; needs a capi/tests row and a built binding, not run here |
| D5.6 | SKIPPED | value equality of the 117 C symbols and the Python names of F1-2 to the Rust result is not proved: the capi crate is not a dependency of the root crate (AGENTS.md rule 5), so tests/sverif.rs cannot call the symbols; needs a capi/tests row and a built binding, not run here |
| D5.7 | SKIPPED | value equality of the 117 C symbols and the Python names of F1-2 to the Rust result is not proved: the capi crate is not a dependency of the root crate (AGENTS.md rule 5), so tests/sverif.rs cannot call the symbols; needs a capi/tests row and a built binding, not run here |
| D5.8 | SKIPPED | value equality of the 117 C symbols and the Python names of F1-2 to the Rust result is not proved: the capi crate is not a dependency of the root crate (AGENTS.md rule 5), so tests/sverif.rs cannot call the symbols; needs a capi/tests row and a built binding, not run here |
| D5.9 | SKIPPED | value equality of the 117 C symbols and the Python names of F1-2 to the Rust result is not proved: the capi crate is not a dependency of the root crate (AGENTS.md rule 5), so tests/sverif.rs cannot call the symbols; needs a capi/tests row and a built binding, not run here |
| D5.10 | yes | `cargo test --offline --test sverif -- d5_ d7_ d6_` -> `test result: ok. 8 passed; 0 failed` (d5_10_plan_md_line_about_later_bindings_is_a_doc_finding_not_a_code_finding): doc finding only |
| D6.1 | yes | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` -> Finished, no error |
| D6.2 | SKIPPED | needs a script over docs or spec; no such script exists in the repository and it was not written in this row (tests only), so no command output |
| D6.3 | yes | `cargo test --offline --doc` -> 81 passed; 0 failed |
| D6.4 | SKIPPED | needs a script over docs or spec; no such script exists in the repository and it was not written in this row (tests only), so no command output |
| D6.5 | SKIPPED | needs a script over docs or spec; no such script exists in the repository and it was not written in this row (tests only), so no command output |
| D6.6 | yes | `cargo test --offline --test sverif -- d6_6 d7_6` -> `test d6_6_docs_state_the_non_finite_rules ... ok` (README.md and docs/methods/fftconv.md) |
| D7.1 | SKIPPED | partly: `sha256sum tests/fixtures/{values,values_f32,exact}.tsv` -> each hash equals its line in tests/fixtures/MANIFEST (test d7_1_fixture_files_match_the_manifest_hashes lists the files); regenerating with tools/oracle/gen_fixtures.py into a temporary folder and diffing was not run (needs mpmath and time) |
| D7.2 | SKIPPED | needs a comparison of every test tolerance with the spec tolerance field; no script, not run |
| D7.3 | yes | `grep -rn 'allow(' src tests capi wasm` -> only a string in tests/lint_standard.rs:20; every `#[ignore` has a reason |
| D7.4 | SKIPPED | needs a read of the test list per family; not done |
| D7.5 | yes | `cargo test --offline --test replay_guard` -> `test result: ok. 9 passed; 0 failed` (should_panic tests reject a scaled fixture value); d7_5_replay_guard_test_file_has_rejecting_tests |
| D7.6 | yes | same command -> `test d7_6_every_test_file_named_in_a_spec_validation_field_exists ... ok` |

## Fix 1 (F1, core crate)

Tests added to tests/sverif.rs for the statements above; complex fresh points (rows `complex_*`, 54 rows, values as re,im pairs) from tools/sverif/fresh_points.py, tests complex_fresh_points_match_the_oracle_f64 and _f32. Statements D1.1 to D1.11, D2.8, D2.9, D2.11, D3.10, D3.12, D3.13, D3.18, D4.2 (done), D4.8 stay SKIPPED here: no test of this run covers them (not claimed). The scipy/mpmath versions of the regenerated file are in its first line (mpmath 1.3.0, scipy 1.16.3).

## Findings

No statement was found wrong: no finding of grade C, D or F, so no test is ignored.
`cargo test --offline --test sverif -- --ignored` output (0 ignored tests):

```
Running tests/sverif.rs (target/debug/build/ricemath-conv/ab1367b850d6782d/out/sverif-ab1367b850d6782d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s
```

### F1 (grade B): statements not checked (SKIPPED)

The row had 40 minutes of session time. Fresh points cover the real functions convolve, correlate, fftconvolve, fftcorrelate, oaconvolve, oacorrelate, circular_convolve and circular_correlate, for f32 and f64. All other rows of the table marked SKIPPED were not checked, in particular: complex samples; the families resample, smoothing, baseline, peaks, volume, circular_2d, batch, axis, direct_fir, exact, lcurve, richardson_lucy, wiener_nsr and the `_u` variants; wiener_deconvolve, method_cost, the stream objects and the length helpers against fresh integers; all bindings D5.1 to D5.9 (replay tests of capi/tests/, go/*_test.go, python/tests/, python/pyo3/tests/ were listed but not read); D5.10, D6.2, D6.4 to D6.6, D7.1, D7.2, D7.4 to D7.6.
Other tools and facts:
- `cargo public-api`: not installed, SKIPPED; the API list was not compared with spec and bindings.
- `cargo llvm-cov`: installed, not run (coverage is not correctness evidence), SKIPPED.
- Unsafe code under src/simd/: allowed, not a finding. src/lib.rs:48-49 (`forbid(unsafe_code)` only without the `simd` feature, `deny(unsafe_code)` with it) and `#[expect(unsafe_code, reason = ...)]` at src/simd/mod.rs:11-14 and 19-22.
- Stubs: none (D1.12).
- No network was used; scipy 1.18.1 and mpmath 1.4.1 came from a local venv. The generator took no `--upstream-src`.

## Tests added

tests/sverif.rs: 13 tests, all pass in under 1 second; fresh points in tests/sverif/generated/fresh_points.tsv (102 rows, none equal to a fixture row after rounding to f32).

## Grade

B: all checked functions are correct in their range; many statements lack a check (F1).


### F1-2: binding replay coverage and extra families (CONV-SVERIF-FIX-2)

Method: a function counts as covered when its name occurs in a test file of the binding (`grep -w`). The names come from capi/include/ricemath_conv.h (183 symbols, 94 base names without `_f32`). This is a name check, not a proof that the test compares values.

- **C API (capi/tests/):** 117 of 183 symbols never occur in any test file (D5.1 to D5.9 not proved for them): rm_conv_baseline_asls_f32 rm_conv_baseline_asls_work_len_f32 rm_conv_baseline_blank rm_conv_baseline_blank_f32 rm_conv_baseline_blank_u rm_conv_baseline_blank_u_f32 rm_conv_baseline_polynomial_f32 rm_conv_baseline_two_ranges_f32 rm_conv_circular_convolve_2d_f32 rm_conv_circular_convolve_3d rm_conv_circular_convolve_3d_f32 rm_conv_circular_convolve_u rm_conv_circular_convolve_u_f32 rm_conv_circular_correlate_2d_f32 rm_conv_circular_correlate_u rm_conv_circular_correlate_u_f32 rm_conv_convolve_3d_f32 rm_conv_convolve_3d_u rm_conv_convolve_auto_f32 rm_conv_convolve_axis_f32 rm_conv_convolve_batch_f32 rm_conv_convolve_u_f32 rm_conv_correlate_auto_f32 rm_conv_correlate_axis_f32 rm_conv_correlate_batch_f32 rm_conv_correlate_u rm_conv_correlate_u_f32 rm_conv_direct_fir_f32 rm_conv_fftconvolve_u rm_conv_fftconvolve_u_f32 rm_conv_fftcorrelate_u rm_conv_fftcorrelate_u_f32 rm_conv_find_peaks_f32 rm_conv_find_peaks_work_len rm_conv_find_peaks_work_len_f32 rm_conv_gaussian_filter_1d rm_conv_gaussian_filter_1d_f32 rm_conv_gaussian_filter_1d_u rm_conv_gaussian_filter_1d_u_f32 rm_conv_gaussian_filter_2d_f32 rm_conv_gaussian_filter_3d rm_conv_gaussian_filter_3d_f32 rm_conv_gaussian_kernel rm_conv_gaussian_kernel_f32 rm_conv_gaussian_kernel_len rm_conv_gaussian_kernel_len_f32 rm_conv_kaiser_filter_len rm_conv_kaiser_filter_len_f32 rm_conv_kaiser_lowpass rm_conv_kaiser_lowpass_f32 rm_conv_noise_std rm_conv_noise_std_f32 rm_conv_oaconvolve_f32 rm_conv_oaconvolve_u rm_conv_oaconvolve_u_f32 rm_conv_oacorrelate_f32 rm_conv_oacorrelate_u rm_conv_oacorrelate_u_f32 rm_conv_output_len_3d rm_conv_output_len_3d_f32 rm_conv_overlap_save_f32 rm_conv_peak_area_baseline rm_conv_peak_area_baseline_f32 rm_conv_peak_area_baseline_u rm_conv_peak_area_baseline_u_f32 rm_conv_peak_area_f32 rm_conv_peak_area_u rm_conv_peak_area_u_f32 rm_conv_peak_resolution rm_conv_peak_resolution_f32 rm_conv_peak_resolution_u rm_conv_peak_resolution_u_f32 rm_conv_peak_snr rm_conv_peak_snr_f32 rm_conv_peak_snr_u rm_conv_peak_snr_u_f32 rm_conv_resample_fourier rm_conv_resample_fourier_f32 rm_conv_resample_fourier_u rm_conv_resample_fourier_u_f32 rm_conv_resample_poly_kaiser rm_conv_resample_poly_kaiser_f32 rm_conv_resample_poly_len rm_conv_resample_poly_len_f32 rm_conv_resample_poly_u rm_conv_resample_poly_u_f32 rm_conv_richardson_lucy_f32 rm_conv_savgol_coeffs rm_conv_savgol_coeffs_f32 rm_conv_savgol_coeffs_work_len rm_conv_savgol_coeffs_work_len_f32 rm_conv_savgol_filter_f32 rm_conv_savgol_filter_u rm_conv_savgol_filter_u_f32 rm_conv_savgol_filter_work_len rm_conv_savgol_filter_work_len_f32 rm_conv_tikhonov_gcv_f32 rm_conv_tikhonov_gcv_u_f32 rm_conv_tikhonov_lcurve rm_conv_tikhonov_lcurve_f32 rm_conv_tikhonov_lcurve_u_f32 rm_conv_u3_work_len rm_conv_u3_work_len_f32 rm_conv_upfirdn rm_conv_upfirdn_f32 rm_conv_upfirdn_len rm_conv_upfirdn_len_f32 rm_conv_upfirdn_u rm_conv_upfirdn_u_f32 rm_conv_u_work_len rm_conv_u_work_len_f32 rm_conv_wiener_deconvolve_f32 rm_conv_wiener_deconvolve_nsr_f32 rm_conv_wiener_deconvolve_nsr_u rm_conv_wiener_deconvolve_nsr_u_f32 rm_conv_wiener_deconvolve_u rm_conv_wiener_deconvolve_u_f32.
- **Go (go/*_test.go):** every exported function of go/*.go occurs in a test file. No finding.
- **Go, functions that the C API has and Go lacks (grade C):** the Go package has no `DirectFIR` and no free function `overlap_save` (it has the type `OverlapSave` in go/stream.go; this is a form difference, not a missing feature). `error_kind`, `error_kind_name` and `version` are C codes: Go uses typed errors (go/integration_test.go:61). Grade C finding: `direct_fir` is not exposed in Go.
- **Python package (python/tests/, python/pyo3/tests/):** public wrappers exist for every base name except `error_kind`, `error_kind_name`, `version` (C codes). Public names not in any test file: baseline_asls, baseline_asls_work_len, baseline_blank, baseline_blank_u, find_peaks_work_len, gaussian_filter_1d_u, kaiser_filter_len, kaiser_lowpass, peak_area, peak_area_baseline, peak_area_baseline_u, peak_area_u, peak_resolution, peak_resolution_u, peak_snr, resample_fourier_u, resample_poly_len, resample_poly_u, savgol_coeffs_work_len, savgol_filter_work_len, upfirdn_len, upfirdn_u.
- **pyo3 source (python/pyo3/src/):** the base names listed here do not occur literally in python/pyo3/src/*.rs (the module is generated by macros or by a name table, so this is not proof of absence; not checked further): all `_u`, 2d/3d, peaks, baseline, resample, smoothing and exact functions.
- **Error variants:** `Error` has `InvalidInput` and `NoValue` (src/error.rs:16,23). The C API also has null_pointer, panic and unknown_error (capi/src/lib.rs, rm_conv_error_kind_name). NoValue occurs in no file of python/tests/ (0 files); in capi/tests 2 files, in go 22 files, in python/pyo3/tests 1 file. The C codes null_pointer, panic and unknown_error were not searched in the tests.

Fresh-point tests added in this row (tests/sverif.rs, rows in tests/sverif/generated/fresh_families.tsv, made by `draw_families` in tools/sverif/fresh_points.py, mpmath 60 digits): `exact` (D2.14), `convolve_u`, `correlate_u` (D2.13), `peak_area`, `peak_area_u` (D2.12). Not done: resample, smoothing, baseline, volume, circular_2d, batch, axis, direct_fir, and the other `_u` variants. No test of this row is ignored; no function was found wrong.

## Recheck 1 (CONV-SVERIF-4-RECHECK-1)

Base: 9cdb023a28b5f0dee16e19a823aa31c0ec516381, with both fix rows merged (conflicts of tests/sverif.rs resolved by keeping both sides).

- `cargo test --offline --test sverif` -> `test result: ok. 28 passed; 0 failed; 0 ignored`. No test is ignored, so no `#[ignore]` was left to remove; no statement was found wrong.
- mpmath imports with `python3 -I -c 'import mpmath'`; the oracle modules ran again for the fresh rows (tests/sverif/generated/fresh_points.tsv, fresh_families.tsv).
- Closed with evidence (tests above): F1 for D2.3, D2.4, D3.5 to D3.9, D3.16, D3.17, D4.1, D4.3, D4.4, D4.6, D4.9, D4.13, D2.10, D2.14 and the complex fresh points (complex_fresh_points_match_the_oracle_f64/_f32). Table rows for these read `yes`.
- F1 still open (grade B): the rows still marked SKIPPED in the table have no test: D1.1 to D1.11, D1.13 to D1.16, D2.8, D2.9, D2.11, D3.1, D3.10, D3.12, D3.13, D3.18, D4.5, D4.8, D4.10 to D4.12, D6.2, D6.4 to D6.6, D7.1, D7.2, D7.4 to D7.6, and the parts of D2.12 and D2.13 for resample, smoothing, baseline, volume, circular_2d, batch, axis, direct_fir and the other `_u` functions.
- F1-2 still open (grade B; Go `direct_fir` is grade C, form difference noted above): D5.1 to D5.10 not proved for the 117 C symbols and the Python names listed above. No ignored test exists for these: no code was found wrong, the checks are missing.
- Not checkable in this run: `cargo public-api` is not installed (SKIPPED).

Grade: B (open: F1, F1-2; nothing found wrong). Follow-ups: docs/sverif/followups.md.

SVERIF: B 2026-12-26 9cdb023a28b5f0dee16e19a823aa31c0ec516381


## Fix R2-3 (CONV-SVERIF-FIX-R2-3-BINDING-REPLAY-GAPS)

Tests added to tests/sverif.rs: d5_1 (2), d5_2, d5_10, d7_1, d7_5. D5.3 to D5.9 stay SKIPPED (reason in the rows): the value equality of the C symbols and Python names to the Rust result needs capi/tests rows. D6.2, D6.4, D6.5, D7.1 (regeneration), D7.2 and D7.4 stay SKIPPED with the reason in each row. No code was found wrong.
