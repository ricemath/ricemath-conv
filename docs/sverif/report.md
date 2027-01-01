# Independent SVERIF recheck

Reviewed base: `9533914502e9c044a44db42175f76209e4a4a0cb`, 2027-01-01.
Statements are the unchanged definitions in `docs/sverif/dod.md`.
This report supersedes the earlier repair summaries and grades. A successful
subset does not close a statement with a broader quantifier. Numerical code,
fixtures, tolerances, the task plan and APIs were not changed.

## Statement table

The unchanged `yes` rows below retain their named evidence; the complete sverif
target was replayed. Rows previously marked SKIPPED were rechecked individually.
`SKIPPED` means that the full statement remains unproved; its tested subset and
remaining reason are stated explicitly.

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
| D1.11 | SKIPPED | Core four-sample calls and open_findings::remaining_fresh_points_f64/_f32 pass. This is additional type coverage, not an exhaustive compile matrix of every float signature; F1 remains open. |
| D1.12 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` -> no code line; `grep -L 'status: implemented' spec/*.yaml` -> no file (22 spec files) |
| D1.13 | SKIPPED | Literal-name audit of PLAN.md and all 22 specs finds no correlation_lags, convolve2d or correlate2d. The original scope/omission statement is unproved; adding APIs is outside this review. Limit F2. |
| D1.14 | yes | tests/sverif.rs d1_14_later_items_of_the_plan_have_spec_and_module (PLAN.md has D-1 and D-7; axis, exact, lcurve, richardson_lucy, wiener_nsr each have an implemented spec and a module) |
| D1.15 | SKIPPED | d1_10_d1_15_every_spec_function_is_a_pub_fn_of_its_module and the remaining-point calls pass. Presence and compiling calls do not compare every spec signature, associated method and alias. F1. |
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
| D2.12 | SKIPPED | The previous missing-value subset is closed: open_findings::remaining_fresh_points_f64/_f32 pass against regenerated independent rows for baseline, Fourier/Kaiser resampling, spatial Gaussian, circular 3D and batch/axis correlation. All 11 focused family targets pass 73 tests. The entire stated fresh SciPy comparison matrix is not proved by those route-O checks. F1. |
| D2.13 | SKIPPED | Remaining-point f32/f64 tests pass for Fourier, Wiener, nonconstant NSR, GCV, baseline area, resolution and SNR uncertainties. Existing uncertainty tests also pass. No independent exhaustive audit of every _u form is claimed; in particular selection of an L-curve corner is distinct from propagation at its fixed selected strength. F1. |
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
| D5.3 | SKIPPED | Inspected wasm/js/conv.js: status/code fields distinguish errors in one ConvError class; extended.mjs has a header-coverage probe. `node --test wasm/tests/extended.mjs` stopped at setup: no compiled module was supplied. No wasm replay passed in this recheck. C equality cannot prove JavaScript exposure or exception behavior. F3. |
| D5.4 | yes | open_findings::go_exports_cover_every_spec_function maps all 79 spec names to public Go functions, with ComputeOverlapSave and ComputeDirectFir name mappings. Go TestCompleteReferenceAPI and TestComputeOverlapSaveComputeDirectFirReplays pass. DirectFir and NewDirectFir exist; both precisions replay. The historical grade-C absent-FIR claim is closed. |
| D5.5 | yes | In go/: nice -n 10 go test ./... -run 'Test.*(Error\|Invalid\|NoValue)' -count=1 -v passes seven tests. TestErrors checks errors.Is and errors.As for both typed errors, wrapping, fields and rejection of the other sentinel. This proves the stated error-type mapping, not every possible invalid call. |
| D5.6 | SKIPPED | Focused Node python_header_coverage, python_fixture_parity, python_invalid_uncertainty and python_baseline_peaks checks exercise ctypes against the freshly built C library. Header coverage is scoped to the required set in that test; a complete public-name/exception-class matrix remains unproved. F3. |
| D5.7 | SKIPPED | Read pyo3 parity and error test definitions; they require the compiled extension. `PYTHONPATH=python python3 -c 'import pyrmathconv._native_pyo3'` fails with ModuleNotFoundError for the extension. Runtime parity cannot run without that artifact. Neither C equality nor ctypes checks prove this statement. F3. |
| D5.8 | SKIPPED | Five focused C targets pass 37 tests, including 12 new open_findings cases; Python focused fixture replay also passes. This is partial binding replay, not every binding and every row. F3. |
| D5.9 | SKIPPED | The same 37 C tests include exact Rust/C value and standard-deviation bit comparisons. No complete C/wasm/Go/ctypes/pyo3 fresh-point cross-binding matrix was executed. F3. |
| D5.10 | yes | `cargo test --offline --test sverif -- d5_ d7_ d6_` -> `test result: ok. 8 passed; 0 failed` (d5_10_plan_md_line_about_later_bindings_is_a_doc_finding_not_a_code_finding): doc finding only |
| D6.1 | yes | `RUSTDOCFLAGS='-D missing_docs' nice -n 10 cargo doc --offline --locked -j 2 --no-deps` -> Finished, no error |
| D6.2 | SKIPPED | Semantic audit of units, range, citation and rounding for every public function is still absent. Read spec/direct.yaml and bibliography rules: read:none and locator:missing disclose unread sources. Compilation cannot supply the missing semantic/source audit. F4; no paid-standard dependency was established. |
| D6.3 | yes | `nice -n 10 cargo test --offline --locked -j 2 --doc` -> 82 passed; 0 failed; 0 ignored |
| D6.4 | yes | `cargo test --offline --test sverif d6_4` -> d6_4_every_spec_citation_has_source_locator_and_read ok: every citation of the 22 specs has source, locator and read; `read: none` always goes with locator `missing` |
| D6.5 | SKIPPED | Literal audit of all 79 spec names: root README lacks 38, Go README lacks 55, Python README lacks zero. Python name test passes. Go exported spellings differ and all 79 API mappings exist, so literal absence is not an API defect. README parity/documentation completeness remains open as F4. |
| D6.6 | yes | `cargo test --offline --test sverif -- d6_6 d7_6` -> `test d6_6_docs_state_the_non_finite_rules ... ok` (README.md and docs/methods/fftconv.md) |
| D7.1 | SKIPPED | Hash check passes all six MANIFEST entries. Actual temporary regeneration was replayed with --date 2026-12-01; see command and comparison below. The current oracle versions differ from the committed header; full byte reproduction remains a limit (F5). No fixture was replaced. |
| D7.2 | yes | `cargo test --offline --test sverif d7_2` -> d7_2_no_stated_test_tolerance_is_wider_than_the_spec_tolerance ok: for baseline, peaks, resample and smoothing (the specs that state a `tolerance`) each `agrees within` tolerance in tests/<spec>.rs is not wider than the widest one in the spec. Other specs state no tolerance field; their bounds come from the fixture rows |
| D7.3 | yes | `grep -rn 'allow(' src tests capi wasm` -> only a string in tests/lint_standard.rs:20; every `#[ignore` has a reason |
| D7.4 | yes | open_findings::every_family_has_an_independent_value_test passes for all 22 families; family_audit_rejects_missing_and_unreviewed_routes passes its negative cases. Independently inspected the fixture-free exact/volume/lcurve routes and ran their numerical targets. Family-level independent routes are present; token presence alone is not a numerical proof. |
| D7.5 | yes | `cargo test --offline --test replay_guard` -> `test result: ok. 9 passed; 0 failed` (should_panic tests reject a scaled fixture value); d7_5_replay_guard_test_file_has_rejecting_tests |
| D7.6 | yes | same command -> `test d7_6_every_test_file_named_in_a_spec_validation_field_exists ... ok` |

## Findings and grade

Grades here retain the existing scale: B is a verification or documentation gap;
C is an established missing or incorrect API; A has no open finding. The grade
is the lowest grade of the open findings, including limits. The old grade-C
Go finding was rechecked rather than inherited from a repair claim.

| Finding | Grade | State | Evidence and remaining scope |
|---|---|---|---|
| F1 | B | open | D1.11, D1.15, D2.12, D2.13: remaining-point numerical repairs pass independently regenerated references in both precisions. Exhaustive signature, fresh upstream and uncertainty matrices remain unproved. |
| F2 | B | limit | D1.13: correlation_lags, convolve2d and correlate2d occur in neither PLAN.md nor the 22 specs. No unsupported API addition is made to satisfy the historical scope statement. This is a scope-traceability limit, not an observed wrong result. |
| F3 | B | open | D5.3, D5.6 to D5.9: C and partial ctypes evidence pass, but complete binding exposure, error, fixture and fresh-point parity remain unproved. |
| F4 | B | open | D6.2, D6.5: semantic function-doc audit and README completeness remain open; literal counts alone cannot reconcile Go spellings. Unread citations must remain disclosed. No claim here requires a forbidden paid source; no such source was consulted. |
| F5 | B | limit | D7.1: original hashes pass; oracle versions differ from the committed versions, so byte reproduction is not established. The numerical cause of any differing float rows must not be guessed from version differences alone. |
| F6 | B | limit | Optional cargo public-api is absent; cargo llvm-cov is listed but coverage is reserved for the factory. Neither was silently counted as executed. These limits retain B and do not establish a numerical fault. |
| F7 | A | closed | Historical C claim that Go lacks direct FIR: DirectFir, NewDirectFir and ComputeDirectFir exist; go_exports_cover_every_spec_function covers all 79 spec functions, and Go TestComputeOverlapSaveComputeDirectFirReplays passes for both precisions. The spelling DirectFIR was an erroneous absence test. |
| F8 | A | closed | D7.4 family-level independent-route gap: every_family_has_an_independent_value_test and family_audit_rejects_missing_and_unreviewed_routes pass; exact, volume and lcurve numerical targets also pass. |
| F9 | A | closed | D5.5 error-type mapping: Go TestErrors verifies wrapped errors.Is/errors.As, fields and both sentinels. Six additional invalid-input tests pass. |
| F10 | A | closed | Previously missing fresh numerical subset: remaining_fresh_points_f64/_f32 and remaining_fresh_families_are_present pass against 160 byte-reproduced family rows. This closes the named repair subset, not the universal statements retained in F1. |

Overall grade: **B**. No numerical implementation defect was reproduced. The
historical overall B grade had overlooked its own grade-C Go claim; that claim
is now explicitly closed with independent source and runtime evidence, so B
follows from the current finding register rather than that earlier inconsistency.

## Replayed evidence

Commands run from the repository root unless a directory is named. All Cargo
commands use `nice -n 10 cargo`, `--offline --locked -j 2`. No network was used.

- `cargo test --offline --locked -j 2 --test sverif`: the unmodified base passed
  80 tests, zero ignored. The updated verification target adds grade and Go
  mapping checks. The final run passed 82 tests, zero failed or ignored, in 0.16 seconds.
- `cargo test --offline --locked -j 2 -p ricemath-conv-capi --test open_findings
  --test value_equality --test baseline_peaks --test uncertainty
  --test resample_smoothing`: 37 passed, zero failed or ignored. Twelve tests
  exercise the last C equality repairs in both precisions. This is C evidence.
- `cargo test --offline --locked -j 2 --test axis --test baseline --test batch
  --test circular_2d --test direct_fir --test exact --test lcurve --test peaks
  --test resample --test smoothing --test volume --test replay_guard`:
  82 passed (73 family tests and nine replay guards). The corruption guards
  actually rejected their deliberately wrong values.
- In `go/`, `nice -n 10 go test ./... -run
  'Test.*(Error|Invalid|NoValue)' -count=1 -v`: seven passed.
- In `go/`, `nice -n 10 go test ./... -run
  'TestCompleteReferenceAPI|TestErrors|TestComputeOverlapSaveComputeDirectFirReplays'
  -count=1 -v`: three passed. The existing reference-API test explicitly
  excludes some pending families and reports 52 mappings; the new Rust
  spec-name check separately covers all 79 spec declarations, without those
  exclusions. Name presence alone is not proof of numerical equality.
- `python3 -I -c 'import mpmath; print(mpmath.__version__)'`: 1.3.0, success;
  no alternative interpreter was needed. NumPy is 2.3.5 and SciPy is 1.16.3.
- `python3 -I tools/check_fixtures.py`: six files match the MANIFEST.
- `cargo --list`: lists llvm-cov, does not list public-api. Coverage and the
  full project gate were not run under the session instructions.
- `mw-test tests/sverif.rs` failed before executing tests: the wrapper supplied
  `--collect-only` to Cargo, which rejected it. Focused Cargo commands above
  are the executed evidence, not the wrapper's result.

Fresh-family references were independently regenerated with this command:

```sh
nice -n 10 python3 -I - <<'PY'
import runpy, tempfile
from pathlib import Path
import mpmath
module = runpy.run_path('tools/sverif/fresh_points.py')
with mpmath.workdps(60):
    rows = module['draw_families']()
with tempfile.TemporaryDirectory() as temporary:
    output = Path(temporary, 'fresh_families.tsv')
    module['write_families'](str(output), rows)
    print(len(rows), output.read_bytes() ==
          Path('tests/sverif/generated/fresh_families.tsv').read_bytes())
PY
```

Result: 160 rows, byte equality true. This operation invokes the independent
Python definitions, never the crate, and does not replace committed fixtures.
The negative fresh-reference comparison test still rejects corruption.

The original fixture regeneration was also run in temporary storage:

```sh
nice -n 10 python3 -I - <<'PY'
import runpy, sys, tempfile
from pathlib import Path
module = runpy.run_path('tools/oracle/gen_fixtures.py')
with tempfile.TemporaryDirectory() as temporary:
    module['main'].__globals__['FIX'] = Path(temporary)
    sys.argv = ['gen_fixtures.py', '--date', '2026-12-01']
    module['main']()
    for name in ('exact.tsv', 'values.tsv', 'values_f32.tsv'):
        old = Path('tests/fixtures', name).read_bytes()
        new = Path(temporary, name).read_bytes()
        a = [line for line in old.splitlines() if not line.startswith(b'#')]
        b = [line for line in new.splitlines() if not line.startswith(b'#')]
        first = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), None)
        print(name, old == new, len(a)-1, len(b)-1, a == b, first)
PY
```

Regeneration result (byte equality, old/new data-row counts, data equality,
first differing index including the column header):

| File | Byte equal | Data rows old/new | Data equal | First difference |
|---|---|---|---|---|
| exact.tsv | false | 1991 / 1991 | true | none |
| values.tsv | false | 702 / 702 | false | 237 |
| values_f32.tsv | false | 702 / 702 | false | 237 |

The recorded header versions are mpmath 1.4.1, NumPy 2.5.5, SciPy 1.18.1;
this run used 1.3.0, 2.3.5, 1.16.3 respectively. Header and float differences
prevent a byte-reproduction claim. The generator completed its own independent
route agreement checks. A version mismatch is not proof of the cause of a
particular numerical difference.

README counts and scope names were rechecked directly, not taken from the word
"repaired": parse the inline `functions: [...]` field of each of the 22 specs
(79 names), then test each word with `\bNAME\b` in the three READMEs. Root/Go/
Python missing counts are 38/55/0. Search PLAN.md and all specs for the exact
words correlation_lags, convolve2d, correlate2d: no matches. Go name mapping is
now a reproducible Rust test rather than a literal uppercase-FIR search.

The focused ctypes command, after `cargo build --offline --locked -j 2
-p ricemath-conv-capi`, was:

```sh
RICEMATH_CONV_LIB="$PWD/target/debug/libricemath_conv_capi.so" \
  node --test \
  --test-name-pattern='python_header_coverage|python_fixture_parity|python_invalid_uncertainty|python_baseline_peaks:' \
  python/tests/conv_bindings.mjs
```

Result: four passed, zero failed, zero skipped. These run Python checks through
the repository's Node harness and require no new Python test framework.

## Final verification

Binding setup probes were also executed, and are not passing runtime evidence:
`PYTHONPATH=python python3 -c 'import pyrmathconv._native_pyo3'` gives
`ModuleNotFoundError` for the extension; `node --test wasm/tests/extended.mjs`
stops with `set RICEMATH_CONV_WASM to the module`. These are setup failures,
not measured numerical mismatches; D5.3 and D5.7 remain SKIPPED. Their full
compiled-runtime checks remain follow-up work.

Final `nice -n 10 cargo test --offline --locked -j 2 --test sverif`:
82 passed, zero failed or ignored, in 0.16 seconds. The two new tests are
`open_findings::final_grade_is_the_lowest_open_finding` and
`open_findings::go_exports_cover_every_spec_function`.
Documentation examples: 82 passed, zero failed or ignored. Missing-docs rustdoc
also passed. Joined parts, fixture integrity, user text and lint-standard
checks passed; formatting and focused Clippy were checked without adding any
lint exception.

The grade-consistency test was run before the report rewrite and failed with
`expected an explicit open-finding register`. The changed report test no longer
requires a fixed count of 16 skipped rows or the word "repaired"; it checks the
current follow-up list for every unproved statement instead.

Full gate and coverage are factory checks: the session explicitly prohibits
running them here. Acceptance criterion 3 remains a factory validation item;
it is not satisfied by these focused runs or by a historical GATE GREEN line.

SVERIF: B 2027-01-01 9533914502e9c044a44db42175f76209e4a4a0cb
