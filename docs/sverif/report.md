# SVERIF-2 report

Base commit: a159fcc544078ea2e19e6759e13070b132deed2f. Statements are those of docs/sverif/dod.md. Rule: `yes` only when a test or command named here proved the whole statement.

| id | result | evidence |
|---|---|---|
| D1.1 | yes | tests/sverif.rs d1_1_length_helpers_and_types_are_exported_at_the_root (7 helpers by fn pointer and name in the `pub use mode` list of src/lib.rs; Mode, Method) |
| D1.2 | yes | tests/sverif.rs d1_2_to_d1_9_d1_11_every_function_exists_for_the_four_sample_types (convolve, correlate called for f32, f64, Complex<f32>, Complex<f64>) |
| D1.3 | yes | same test (fftconvolve, fftcorrelate with scratch, 4 types) |
| D1.4 | yes | same test (circular_convolve, circular_correlate, 4 types) |
| D1.5 | yes | same test (oaconvolve, oacorrelate, 4 types) |
| D1.6 | yes | tests/sverif.rs d1_6_overlap_save_has_new_process_flush (new, process, flush run; `pub fn` names in src/stream.rs; overlap_save in the D1.2 probe) |
| D1.7 | yes | same test as D1.2 (method_cost, choose_method called) |
| D1.8 | yes | same test as D1.2 (wiener_deconvolve called for 4 types) |
| D1.9 | yes | same test as D1.2 (convolve_auto, correlate_auto for 4 types) |
| D1.10 | yes | tests/sverif.rs d1_10_d1_15_every_spec_function_is_a_pub_fn_of_its_module (22 spec files, 79 listed functions, each a `pub fn` in the module named by `module:`, every spec `status: implemented`) |
| D1.11 | SKIPPED | partly checked (F1 round 2): tests/sverif.rs d1_2_to_d1_9_d1_11_every_function_exists_for_the_four_sample_types calls the core functions with f32 and f64; the float-only families (resample, smoothing, baseline, peaks, volume, `_u`) are called with f64 only in their tests, no compile probe for f32 of each |
| D1.12 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` -> no code line; `grep -L 'status: implemented' spec/*.yaml` -> no file (22 spec files) |
| D1.13 | SKIPPED | checked with grep of PLAN.md and spec/*.yaml (F1 round 2): correlation_lags, convolve2d and correlate2d appear in neither PLAN.md nor any spec, so the statement is not proved; `deconvolve` appears only as a word of the Wiener text. The other 9 names are in a spec or PLAN.md. Whether the pinned scipy `dir()` has more public names was not compared (no source of scipy is read here) |
| D1.14 | yes | tests/sverif.rs d1_14_later_items_of_the_plan_have_spec_and_module (PLAN.md has D-1 and D-7; axis, exact, lcurve, richardson_lucy, wiener_nsr each have an implemented spec and a module) |
| D1.15 | SKIPPED | partly checked (F1 round 2): tests/sverif.rs d1_10_d1_15_every_spec_function_is_a_pub_fn_of_its_module proves each listed function of the added families is a `pub fn` of its module; the signature text of the spec was not compared with the code |
| D1.16 | yes | tests/sverif.rs d1_16_error_shape (both variants, Copy, Display text, core::error::Error bound, `#[non_exhaustive]` line before `pub enum Error`) |
| D1.17 | yes | Cargo.toml:2-3 name ricemath-conv, version 0.1.2; src/lib.rs:101 `VERSION = env!("CARGO_PKG_VERSION")` |
| D2.1 | yes | tests/sverif.rs fresh_points_match_the_oracle_f64 and _f32 (real samples, modes full/same/valid, route O) |
| D2.2 | yes | same tests, route X column u (scipy 1.18.1 convolve) |
| D2.3 | yes | tests/sverif.rs d2_3_correlate_is_convolve_with_reversed_conjugate_kernel_bit_for_bit (Complex<f64>, full and same, bit for bit); scipy part as before |
| D2.4 | yes | tests/sverif.rs d2_4_d3_17_fft_methods_at_sizes_1_2_3_and_around_powers_of_two (sizes 1, 2, 3, 31, 32, 33, 1000, four FFT functions, bound 16 log2(L) eps sum|x| sum|k| against the direct sum) |
| D2.5 | yes | same tests, route X column u (scipy fftconvolve) |
| D2.6 | yes | same tests, rows circular_convolve and circular_correlate, oracle sums mod n |
| D2.7 | yes | same tests, rows oaconvolve and oacorrelate (kernel length 1, kernel equal to or near the signal length), scipy oaconvolve |
| D2.8 | yes | tests/sverif.rs d2_8_stream_equals_the_full_convolution_f64 and _f32 (fresh `convolve` full rows, block 1, 7, 64, bound 16 log2(L) eps sum|x| sum|k|; the object fed block by block equals overlap_save bit for bit) |
| D2.9 | yes | tests/sverif.rs d2_9_wiener_matches_the_oracle_formula_f64 and _f32 (5 fresh rows `wiener_deconvolve` of tests/sverif/generated/fresh_points.tsv, route O DFT sums at 60 digits, spec norm bound with factor 16) |
| D2.10 | yes | tests/sverif.rs d2_10_d3_16_choose_method_is_the_first_cheapest_and_deterministic (closed forms for Direct and Fft, error names nx and nk) |
| D2.11 | yes | tests/sverif.rs d2_11_length_helpers_equal_their_closed_forms (406 size pairs, closed forms by a doubling loop; all 7 helpers) |
| D2.12 | SKIPPED | partly checked (F1-2): peak_area, peak_area_u (trapezoid, oracle at 60 digits) in tests/sverif.rs d2_12_peak_area_and_peak_area_u_match_the_trapezoid_oracle; circular_2d, direct_fir, baseline_blank_u (tests/sverif.rs d2_13_circular_2d_direct_fir_and_baseline_blank_u_match_oracle_f64/_f32); R3-1: upfirdn, resample_poly (d2_12_resample_upfirdn_and_poly_match_oracle_f64/_f32), convolve_3d (d2_12_volume_convolve_3d_and_u_match_oracle_f64/_f32), convolve_batch, convolve_axis (d2_12_batch_and_axis_match_oracle_f64/_f32), gaussian_filter_1d, savgol_filter with zero padding (d2_12_smoothing_gaussian_and_savgol_match_oracle_f64/_f32); still not proved with fresh points: baseline_polynomial, baseline_asls, baseline_two_ranges, resample_fourier, resample_poly_kaiser, gaussian_filter_2d/3d, circular_convolve_3d, correlate_batch/axis, savgol derivatives and other edge modes |
| D2.13 | SKIPPED | partly checked (F1-2): convolve_u and correlate_u, f32 and f64, std equals the propagation of docs/methods/uncertainty.md (tests/sverif.rs d2_13_u_variants_equal_first_order_propagation_f64/_f32), peak_area_u; fftconvolve_u, fftcorrelate_u, oaconvolve_u, oacorrelate_u, circular_convolve_u, circular_correlate_u (tests/sverif.rs d2_13_fft_oa_and_circular_u_variants_equal_first_order_propagation_f64/_f32); R3-1: upfirdn_u, resample_poly_u, convolve_3d_u, gaussian_filter_1d_u, savgol_filter_u (same tests as above, the std column is the first-order propagation); not yet: resample_fourier_u, wiener, tikhonov_lcurve_u, peak_area_baseline_u, peak_resolution_u, peak_snr_u |
| D2.14 | yes | tests/sverif.rs d2_14_exact_matches_the_integer_oracle (5 rows, Python integers, products near 1e18, sums above 2^64) |
| D3.1 | yes | `cargo test --offline --test sverif d3_1` -> d3_1_every_range_note_names_a_valid_range ok: all 22 spec/*.yaml have a range_note that names a valid range (bound, length, finite or positive rule). Earlier step-inside and step-outside probes: see the tests named in the earlier round (d2_11, d3_2, d3_12, d3_18, d3_10, d4_12, d2_4_d3_17) |
| D3.2 | yes | `cargo test --offline --test sverif d3_2` -> d3_2_valid_with_a_longer_kernel_names_k_for_every_linear_function ok: convolve, correlate, fftconvolve, fftcorrelate, oaconvolve, oacorrelate, convolve_auto and correlate_auto return InvalidInput named k |
| D3.3 | yes | same tests: same-mode window start (nk-1)/2 and length nx in the oracle, all six functions, nk > nx included |
| D3.4 | yes | same tests: full-mode output length equals the oracle length nx+nk-1 (assert_eq on length) |
| D3.5 | yes | tests/sverif.rs d3_5_d3_6_d3_7_all_explicit_functions_name_the_first_bad_argument (convolve, correlate, fftconvolve, fftcorrelate, oaconvolve, oacorrelate, convolve_auto, correlate_auto, circular_convolve, circular_correlate) |
| D3.6 | yes | same test (out for all 10; scratch for the 4 FFT and overlap-add functions) |
| D3.7 | yes | same test (x, k, out order for all 10) |
| D3.8 | yes | tests/sverif.rs d3_8_nan_at_start_middle_end (convolve local, fftconvolve and oaconvolve all NaN, convolve_auto same bits as convolve) |
| D3.9 | yes | tests/sverif.rs d3_9_infinity_at_start_middle_end (also choose_method with finite=false gives Direct) |
| D3.10 | yes | tests/sverif.rs d3_10_stream_and_wiener_do_not_check_non_finite_input (Ok returned, NaN spreads to every Wiener output; docs say "finite") |
| D3.11 | yes | tests/sverif.rs d3_11_overflow_gives_infinity_f32_and_f64 |
| D3.12 | yes | tests/sverif.rs d3_12_float_parameters_ends_and_out_of_domain_values (snr, sigma, truncate, delta, lambda of baseline_asls and tikhonov_gcv, p, tol, beta: 0, negative, NaN, infinity name the parameter; subnormal values are accepted, and a subnormal snr gives 0 as the formula limit) |
| D3.13 | yes | tests/sverif.rs d3_13_f32_overflow_and_underflow_where_f64_is_fine (1e30 products: inf in f32, 1e60 in f64; 1e-30 products: 0 in f32, 1e-60 in f64; f32 sum of 1e-30 terms) |
| D3.14 | yes | tests/sverif.rs d3_14_no_value_is_reachable |
| D3.15 | yes | tests/sverif.rs d3_5_and_d3_15_empty_arguments_are_named |
| D3.16 | yes | same test: nx 1..3000 by 2n+1 and 17 values of nk around 2^k, real and complex; result equals the first cheapest of method_cost; two calls equal |
| D3.17 | yes | tests/sverif.rs d2_4_d3_17_fft_methods_at_sizes_1_2_3_and_around_powers_of_two |
| D3.18 | yes | tests/sverif.rs d3_18_stream_block_and_history_errors (block 0 names block; history of wrong length names history; 1<<40 names scratch; a block beyond usize is NoValue, as the Error docs say, not InvalidInput) |
| D4.1 | yes | tests/sverif.rs d4_1_d4_3_d4_4_d4_6_properties_on_random_reals |
| D4.2 | yes | tests/sverif.rs d4_2_delta_kernel_is_exact_identity |
| D4.3 | yes | same test |
| D4.4 | yes | same test |
| D4.5 | yes | tests/sverif.rs d4_5_circular_is_the_folded_linear_convolution (6 size pairs, folded linear convolution mod n, sum of output = product of sums) |
| D4.6 | yes | same test |
| D4.7 | yes | tests/sverif.rs d4_7_fft_len_is_a_power_of_two_and_monotone (nx 1..199) |
| D4.8 | yes | tests/sverif.rs d4_8_direct_fft_and_overlap_add_agree_pairwise (7 size pairs up to 500 x 100, three pairs) |
| D4.9 | yes | tests/sverif.rs d4_9_wiener_round_trip_with_large_snr (n 8, 16, 64; snr 1e12; error < 1e-6) |
| D4.10 | yes | tests/sverif.rs d4_10_savgol_polynomial_and_gaussian_sum (cubic, window 7 degree 3, interior exact to 1e-11; Gaussian kernel sums to 1 and periodic filter keeps the sum, 3 sigmas) |
| D4.11 | yes | tests/sverif.rs d4_11_resample_poly_identity_and_length (up=down=1 bit for bit; 6 rate pairs, length = ceil(nx up / down) = resample_poly_len) |
| D4.12 | yes | tests/sverif.rs d4_12_peak_area_of_a_constant_and_resolution_symmetry (3 constants, 3 intervals; 2 peak pairs, both orders equal) |
| D4.13 | yes | tests/sverif.rs d4_13_conjugation_symmetry_for_complex_input (exact equality) |
| D4.14 | yes | tests/sverif.rs d2_10_d3_16_choose_method_is_the_first_cheapest_and_deterministic (two calls, same value); convolve_auto bits in d3_8_nan_at_start_middle_end |
| D5.1 | yes | `cargo test --offline --locked -j 2 -p ricemath-conv --test sverif` -> `73 passed; 0 failed`: d5_1_header_declares_base_symbols_and_number_forms_and_each_is_defined_in_capi checks the 183 base symbols, added forms with a plain function, all declarations against both C source files, and six error kinds; d5_1_every_f64_symbol_has_an_f32_twin_or_is_type_free checks the float twins. |
| D5.2 | yes | `cargo test --offline --test sverif -- d5_ d7_ d6_` -> `test result: ok. 8 passed; 0 failed` (d5_2_capi_maps_each_error_variant_to_its_code): source level; values of the NULL and bad-length calls are in capi/tests |
| D5.3 | SKIPPED | remaining value equality is not proved: the other C symbols of the 117 (the `_u` variants, peak_*, resample_fourier, baseline_blank, 3D circular and others) have no capi/tests row yet, and the wasm, Go, ctypes and pyo3 results need a built binding, not run here; proved so far: `cargo test --offline -p ricemath-conv-capi --test value_equality` (7 tests, bit-for-bit equality to the Rust core for 14 base names of the 117 C symbols: upfirdn, upfirdn_len, resample_poly_len, kaiser_filter_len, kaiser_lowpass, savgol_coeffs, savgol_coeffs_work_len, savgol_filter_work_len, find_peaks_work_len, gaussian_kernel_len, gaussian_kernel, gaussian_filter_1d, output_len_3d, noise_std, in f64 and where stated f32) |
| D5.4 | SKIPPED | remaining value equality is not proved: the other C symbols of the 117 (the `_u` variants, peak_*, resample_fourier, baseline_blank, 3D circular and others) have no capi/tests row yet, and the wasm, Go, ctypes and pyo3 results need a built binding, not run here; proved so far: `cargo test --offline -p ricemath-conv-capi --test value_equality` (7 tests, bit-for-bit equality to the Rust core for 14 base names of the 117 C symbols: upfirdn, upfirdn_len, resample_poly_len, kaiser_filter_len, kaiser_lowpass, savgol_coeffs, savgol_coeffs_work_len, savgol_filter_work_len, find_peaks_work_len, gaussian_kernel_len, gaussian_kernel, gaussian_filter_1d, output_len_3d, noise_std, in f64 and where stated f32) |
| D5.5 | SKIPPED | remaining value equality is not proved: the other C symbols of the 117 (the `_u` variants, peak_*, resample_fourier, baseline_blank, 3D circular and others) have no capi/tests row yet, and the wasm, Go, ctypes and pyo3 results need a built binding, not run here; proved so far: `cargo test --offline -p ricemath-conv-capi --test value_equality` (7 tests, bit-for-bit equality to the Rust core for 14 base names of the 117 C symbols: upfirdn, upfirdn_len, resample_poly_len, kaiser_filter_len, kaiser_lowpass, savgol_coeffs, savgol_coeffs_work_len, savgol_filter_work_len, find_peaks_work_len, gaussian_kernel_len, gaussian_kernel, gaussian_filter_1d, output_len_3d, noise_std, in f64 and where stated f32) |
| D5.6 | SKIPPED | remaining value equality is not proved: the other C symbols of the 117 (the `_u` variants, peak_*, resample_fourier, baseline_blank, 3D circular and others) have no capi/tests row yet, and the wasm, Go, ctypes and pyo3 results need a built binding, not run here; proved so far: `cargo test --offline -p ricemath-conv-capi --test value_equality` (7 tests, bit-for-bit equality to the Rust core for 14 base names of the 117 C symbols: upfirdn, upfirdn_len, resample_poly_len, kaiser_filter_len, kaiser_lowpass, savgol_coeffs, savgol_coeffs_work_len, savgol_filter_work_len, find_peaks_work_len, gaussian_kernel_len, gaussian_kernel, gaussian_filter_1d, output_len_3d, noise_std, in f64 and where stated f32) |
| D5.7 | SKIPPED | remaining value equality is not proved: the other C symbols of the 117 (the `_u` variants, peak_*, resample_fourier, baseline_blank, 3D circular and others) have no capi/tests row yet, and the wasm, Go, ctypes and pyo3 results need a built binding, not run here; proved so far: `cargo test --offline -p ricemath-conv-capi --test value_equality` (7 tests, bit-for-bit equality to the Rust core for 14 base names of the 117 C symbols: upfirdn, upfirdn_len, resample_poly_len, kaiser_filter_len, kaiser_lowpass, savgol_coeffs, savgol_coeffs_work_len, savgol_filter_work_len, find_peaks_work_len, gaussian_kernel_len, gaussian_kernel, gaussian_filter_1d, output_len_3d, noise_std, in f64 and where stated f32) |
| D5.8 | SKIPPED | remaining value equality is not proved: the other C symbols of the 117 (the `_u` variants, peak_*, resample_fourier, baseline_blank, 3D circular and others) have no capi/tests row yet, and the wasm, Go, ctypes and pyo3 results need a built binding, not run here; proved so far: `cargo test --offline -p ricemath-conv-capi --test value_equality` (7 tests, bit-for-bit equality to the Rust core for 14 base names of the 117 C symbols: upfirdn, upfirdn_len, resample_poly_len, kaiser_filter_len, kaiser_lowpass, savgol_coeffs, savgol_coeffs_work_len, savgol_filter_work_len, find_peaks_work_len, gaussian_kernel_len, gaussian_kernel, gaussian_filter_1d, output_len_3d, noise_std, in f64 and where stated f32) |
| D5.9 | SKIPPED | remaining value equality is not proved: the other C symbols of the 117 (the `_u` variants, peak_*, resample_fourier, baseline_blank, 3D circular and others) have no capi/tests row yet, and the wasm, Go, ctypes and pyo3 results need a built binding, not run here; proved so far: `cargo test --offline -p ricemath-conv-capi --test value_equality` (7 tests, bit-for-bit equality to the Rust core for 14 base names of the 117 C symbols: upfirdn, upfirdn_len, resample_poly_len, kaiser_filter_len, kaiser_lowpass, savgol_coeffs, savgol_coeffs_work_len, savgol_filter_work_len, find_peaks_work_len, gaussian_kernel_len, gaussian_kernel, gaussian_filter_1d, output_len_3d, noise_std, in f64 and where stated f32) |
| D5.10 | yes | `cargo test --offline --test sverif -- d5_ d7_ d6_` -> `test result: ok. 8 passed; 0 failed` (d5_10_plan_md_line_about_later_bindings_is_a_doc_finding_not_a_code_finding): doc finding only |
| D6.1 | yes | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` -> Finished, no error |
| D6.2 | SKIPPED | no check of the doc text of each public function for units, range, citation and the f32 rule was written: the rule is prose, and a grep for `f32` cannot tell a correct statement from a wrong one. Not run in this row |
| D6.3 | yes | `cargo test --offline --doc` -> 81 passed; 0 failed |
| D6.4 | yes | `cargo test --offline --test sverif d6_4` -> d6_4_every_spec_citation_has_source_locator_and_read ok: every citation of the 22 specs has source, locator and read; `read: none` always goes with locator `missing` |
| D6.5 | SKIPPED | partly: d6_5_python_readme_names_every_spec_function ok (python/README.md names all 79 spec function names). README.md lacks 39 and go/README.md lacks 55 of the spec function names (for example Go may use other case); the diff was not reconciled in this row (tests only), so the statement is not proved |
| D6.6 | yes | `cargo test --offline --test sverif -- d6_6 d7_6` -> `test d6_6_docs_state_the_non_finite_rules ... ok` (README.md and docs/methods/fftconv.md) |
| D7.1 | SKIPPED | partly: `sha256sum tests/fixtures/{values,values_f32,exact}.tsv` -> each hash equals its line in tests/fixtures/MANIFEST (test d7_1_fixture_files_match_the_manifest_hashes lists the files); regenerating with tools/oracle/gen_fixtures.py into a temporary folder and diffing was not run (needs mpmath and time) |
| D7.2 | yes | `cargo test --offline --test sverif d7_2` -> d7_2_no_stated_test_tolerance_is_wider_than_the_spec_tolerance ok: for baseline, peaks, resample and smoothing (the specs that state a `tolerance`) each `agrees within` tolerance in tests/<spec>.rs is not wider than the widest one in the spec. Other specs state no tolerance field; their bounds come from the fixture rows |
| D7.3 | yes | `grep -rn 'allow(' src tests capi wasm` -> only a string in tests/lint_standard.rs:20; every `#[ignore` has a reason |
| D7.4 | SKIPPED | needs a read of the test list per family; not done |
| D7.5 | yes | `cargo test --offline --test replay_guard` -> `test result: ok. 9 passed; 0 failed` (should_panic tests reject a scaled fixture value); d7_5_replay_guard_test_file_has_rejecting_tests |
| D7.6 | yes | same command -> `test d7_6_every_test_file_named_in_a_spec_validation_field_exists ... ok` |

## Fix 1 (F1, core crate)

Tests added to tests/sverif.rs for the statements above; complex fresh points (rows `complex_*`, 54 rows, values as re,im pairs) from tools/sverif/fresh_points.py, tests complex_fresh_points_match_the_oracle_f64 and _f32. Statements D1.1 to D1.10, D1.14, D1.16, D2.8, D2.9, D2.11, D3.10, D3.12, D3.13, D3.18, D4.5, D4.8, D4.10 to D4.12 were closed in round 2 of F1 (tests named in the table; wiener fresh rows `wiener_deconvolve` added to the same file). D1.13 and D3.1 stay SKIPPED with the reason in their rows. The scipy/mpmath versions of the regenerated file are in its first line (mpmath 1.3.0, scipy 1.16.3).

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

Fresh-point tests added in this row (tests/sverif.rs, rows in tests/sverif/generated/fresh_families.tsv, made by `draw_families` in tools/sverif/fresh_points.py, mpmath 60 digits): `exact` (D2.14), `convolve_u`, `correlate_u` (D2.13), `peak_area`, `peak_area_u` (D2.12). Also added: the six FFT, overlap-add and circular `_u` functions (D2.13). R3-1 added upfirdn, resample_poly, convolve_3d, convolve_batch, convolve_axis, gaussian_filter_1d, savgol_filter and their `_u` forms (see D2.12, D2.13). Still not done: baseline_polynomial/asls/two_ranges, resample_fourier(_u), resample_poly_kaiser, gaussian 2d/3d, circular_convolve_3d, wiener and tikhonov `_u`, peak_*_u (see followups.md); D2.12 and D2.13 stay SKIPPED until they are done. No test of this row is ignored; no function was found wrong.

## Recheck 1 (CONV-SVERIF-4-RECHECK-1)

Base: 9cdb023a28b5f0dee16e19a823aa31c0ec516381, with both fix rows merged (conflicts of tests/sverif.rs resolved by keeping both sides).

- `cargo test --offline --test sverif` -> `test result: ok. 28 passed; 0 failed; 0 ignored`. No test is ignored, so no `#[ignore]` was left to remove; no statement was found wrong.
- mpmath imports with `python3 -I -c 'import mpmath'`; the oracle modules ran again for the fresh rows (tests/sverif/generated/fresh_points.tsv, fresh_families.tsv).
- Closed with evidence (tests above): F1 for D2.3, D2.4, D3.5 to D3.9, D3.16, D3.17, D4.1, D4.3, D4.4, D4.6, D4.9, D4.13, D2.10, D2.14 and the complex fresh points (complex_fresh_points_match_the_oracle_f64/_f32). Table rows for these read `yes`.
- F1 round 2 closed D1.1 to D1.10, D1.14, D1.16, D2.8, D2.9, D2.11, D3.10, D3.12, D3.13, D3.18, D4.5, D4.8, D4.10 to D4.12 (`cargo test --offline --test sverif` -> 48 passed; 0 failed; 0 ignored). F1 still open (grade B): D1.11 and D1.15 (partly), D1.13 (3 names in neither PLAN.md nor spec), D3.1 (partly), D6.2, D6.4 to D6.6, D7.1, D7.2, D7.4 to D7.6, and the parts of D2.12 and D2.13 for resample, smoothing, baseline, volume, circular_2d, batch, axis, direct_fir and the other `_u` functions.
- F1-2 still open (grade B; Go `direct_fir` is grade C, form difference noted above): D5.1 to D5.10 not proved for the 117 C symbols and the Python names listed above. No ignored test exists for these: no code was found wrong, the checks are missing.
- Not checkable in this run: `cargo public-api` is not installed (SKIPPED).

Grade: B (open: F1, F1-2; nothing found wrong). Follow-ups: docs/sverif/followups.md.

SVERIF: B 2026-12-26 9cdb023a28b5f0dee16e19a823aa31c0ec516381


## Fix R2-3 (CONV-SVERIF-FIX-R2-3-BINDING-REPLAY-GAPS)

Tests added to tests/sverif.rs: d5_1 (2), d5_2, d5_10, d7_1, d7_5. D5.3 to D5.9 stay SKIPPED (reason in the rows): the value equality of the C symbols and Python names to the Rust result needs capi/tests rows. D6.2, D6.4, D6.5, D7.1 (regeneration), D7.2 and D7.4 stay SKIPPED with the reason in each row. No code was found wrong.

## Recheck 2 (CONV-SVERIF-4-RECHECK-2)

Base: 79ebd4f358791d17ad5b04785eae86cad03efcb2, with CONV-SVERIF-FIX-R2-1 merged and the work of R2-2 and R2-3 present as far as it reached the branch.

- `cargo test --offline --test sverif` -> `test result: ok. 60 passed; 0 failed; 0 ignored`. No test is ignored, so no `#[ignore]` was left to remove; no statement was found wrong.
- `python3 -I -c 'import mpmath'` works; the oracle modules were usable. The statements still SKIPPED lack a test or a script, not a tool.
- Closed (evidence: the tests above, and tests d5_1, d5_2, d5_10, d7_1, d7_5, d7_6, d6_6): D5.1, D5.2, D5.10, D7.5, D7.6 and the file-hash part of D7.1.
- Still open (grade B, rows marked SKIPPED with the reason): D1.11, D1.13, D1.15, D2.12 and D2.13 (resample, smoothing, baseline, volume, circular_2d, batch, axis, direct_fir and the other `_u` functions; the R2-2 row was not merged), D3.1, D3.2, D5.3 to D5.9 (need capi/tests rows), D6.2, D6.4, D6.5, D7.1 (regeneration), D7.2, D7.4.
- `cargo public-api` is not installed (SKIPPED).

Grade: B (open: F1, F1-2; nothing found wrong). Follow-ups: docs/sverif/followups.md.

SVERIF: B 2026-12-26 79ebd4f358791d17ad5b04785eae86cad03efcb2

## Recheck 3 (CONV-SVERIF-4-RECHECK-3)

Base: a1111809a7b7b65542c33955d1ff55f331dca032, with the heads of CONV-SVERIF-FIX-R3-1, R3-2 and R3-3 merged.

- `cargo test --offline --test sverif` -> `test result: ok. 73 passed; 0 failed; 0 ignored`. No test is ignored, so no `#[ignore]` was left to remove. No statement was found wrong; no code was changed.
- `cargo test --offline -p ricemath-conv-capi --test value_equality` -> `test result: ok. 7 passed; 0 failed; 0 ignored`.
- `python3 -I -c 'import mpmath'` works; the oracle modules were usable. The statements still SKIPPED lack a test or a script, not a tool.
- Closed (evidence: rows in the table): D3.1, D3.2, D6.4 and D7.2 (tests d3_1, d3_2, d6_4, d7_2 in tests/sverif.rs).
- Still open (grade B, rows marked SKIPPED with the reason): D1.11, D1.13, D1.15, D2.12 and D2.13 (baseline, resample_fourier, gaussian 2d/3d, circular_3d, the last `_u` functions), D5.3 to D5.9 (7 base names of capi/tests/value_equality.rs proved; the rest of the C symbols and the Python names are not), D6.2, D6.5, D7.1 (regeneration), D7.4.
- `cargo public-api` is not installed (SKIPPED).

Grade: B (open: F1, F1-2; nothing found wrong). Follow-ups: docs/sverif/followups.md.

SVERIF: B 2026-12-26 a1111809a7b7b65542c33955d1ff55f331dca032

## Repair evidence (2026-12-31; no reassessment)

The earlier checks and grades above are historical. The current repair record
for every open or SKIPPED finding is in `docs/sverif/followups.md`, section
"Repair record (2026-12-31)". This section assigns no grade.

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes 80 tests,
  zero ignored, including seven new tests in `tests/sverif/open_findings.rs`.
- `tools/sverif/fresh_points.py` now also calls `remaining_points.py` and writes
  160 family rows, adding 56 independent rows. The new f32/f64 tests exercise
  16 previously missing value/uncertainty groups. Only the family file was
  regenerated; the earlier `fresh_points.tsv` was preserved.
- `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-conv-capi
  --test open_findings --test value_equality --test baseline_peaks
  --test uncertainty --test resample_smoothing` passes 37 tests, including
  twelve new bit-equality tests. This evidence is for C only, not all bindings.
- D7.4 now has a checked independent route for every spec family, including the
  three fixture-free families. The route-presence test has rejecting cases.
- D7.1 now has a regeneration attempt in temporary storage: all exact data rows
  match, float rows do not all match, and the environment versions differ from
  the headers. Hash integrity of the original fixtures still passes. This is
  a reproducibility limit, not permission to replace the fixtures.
- D1.13, the full signature/prose audits, literal README parity, optional tools,
  and universal binding parity retain the precise limitations in the repair
  record. Source-name presence and C tests do not certify those claims.
- No numerical implementation was changed, no tolerance was widened, no new
  lint exception was added, and no ignored verification test was left behind.

The full gate and coverage remain factory checks under the session rules.
