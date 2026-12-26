SVERIF definitions of done, written from the inputs only, 2026-12-26, base a159fcc544078ea2e19e6759e13070b132deed2f

Input limits: only PLAN.md, spec/, PROVENANCE.md, the `pub use` lines of src/lib.rs, the header capi/include/ricemath_conv.h and `grep` of the public names of wasm/, go/ and python/ were read. No code body, test or oracle file was read and no test was run. SKIPPED: no upstream source of mpmath, numpy or scipy is on this machine and none was downloaded; upstream function names come from PROVENANCE.md, the spec fields and PLAN.md, so D1.13 is a list from those names and SVERIF-2 must confirm it with the pinned packages. D5 covers the binding surfaces present on the base only.

| id | statement | input | check by SVERIF-2 |
|---|---|---|---|
| D1.1 | Each of the 7 length helpers of `mode` (`output_len`, `fft_len`, `fft_scratch_len`, `oa_block_len`, `oa_scratch_len`, `stream_scratch_len`, `wiener_scratch_len`) and the types `Mode`, `Method` exist and are exported at the crate root. | PLAN.md:28; spec/mode.yaml functions | `grep -n 'pub use mode' src/lib.rs`, then a read of the names |
| D1.2 | `convolve` and `correlate` exist for f32 and f64 and for the 4 sample types (f32, f64, Complex<f32>, Complex<f64>). | PLAN.md:29,G2; spec/direct.yaml signatures | a compile probe that calls each for the 4 types |
| D1.3 | `fftconvolve` and `fftcorrelate` exist with a `scratch` argument, for the 4 sample types. | PLAN.md:30; spec/fftconv.yaml | compile probe |
| D1.4 | `circular_convolve` and `circular_correlate` exist for the 4 sample types. | PLAN.md:31; spec/circular.yaml | compile probe |
| D1.5 | `oaconvolve` and `oacorrelate` exist for the 4 sample types. | PLAN.md:32; spec/overlap_add.yaml | compile probe |
| D1.6 | `OverlapSave` has `new`, `process`, `flush`; `overlap_save` exists. | PLAN.md:33; spec/stream.yaml | compile probe, then `grep -n 'pub fn' src/stream.rs` |
| D1.7 | `method_cost` and `choose_method` exist. | PLAN.md:34; spec/method.yaml | compile probe |
| D1.8 | `wiener_deconvolve` exists. | PLAN.md:35; spec/wiener.yaml | compile probe |
| D1.9 | `convolve_auto` and `correlate_auto` exist. | PLAN.md:36; spec/auto.yaml | compile probe |
| D1.10 | Every function in the `functions` field of each of the 22 spec files exists as a `pub fn` in the module named by the spec `module` field. | spec/*.yaml functions | script: list `functions` per spec, `grep -n 'pub fn NAME'` in src/ |
| D1.11 | Every function of a spec with two float types is callable with f32 and f64 (spec `signatures` field). | spec/*.yaml signatures | compile probe per function |
| D1.12 | No `todo!`, `unimplemented!` or stub error is in src/, and no spec has `status: planned`. | PLAN.md:207; spec status field | `grep -rn 'todo!\\|unimplemented!' src/`, `grep -L 'status: implemented' spec/*.yaml` |
| D1.13 | Each public function of scipy.signal `convolve`, `correlate`, `fftconvolve`, `oaconvolve`, `correlation_lags`, `choose_conv_method`, `convolve2d`, `correlate2d`, `deconvolve`, `resample_poly`, `upfirdn`, `savgol_filter`, `find_peaks` is in scope or in the PLAN.md list "Later, not in 0.1" (PLAN.md:192). Named in neither: `correlation_lags`, `convolve2d`, `correlate2d`, `deconvolve` (scipy.signal) and `numpy.convolve`/`numpy.correlate` (wrappers of `direct`). SKIPPED: no upstream source copy was read; names come from PROVENANCE.md and the spec fields. | PROVENANCE.md; PLAN.md:192 | SVERIF-2 lists the public names of the pinned package with `dir()` and compares |
| D1.14 | The PLAN.md decisions D-1 to D-7 each have code or a doc that carries them (N-d, NTT exact, Tikhonov GCV, Richardson-Lucy and Wiener with noise spectrum are listed as later but present in spec/; each is a doc finding if PLAN.md is out of date). | PLAN.md:192-205; spec/axis,exact,lcurve,richardson_lucy,wiener_nsr | read of spec names against PLAN.md |
| D1.15 | The functions added after the seed (resample, smoothing, baseline, peaks, volume, circular_2d, batch, axis, direct_fir, exact, lcurve, richardson_lucy, wiener_nsr, uncertainty `_u`) each exist with the spec signature. | PLAN.md:203-205; spec/*.yaml | script as D1.10 |
| D1.16 | `Error` has the variants `InvalidInput { name, reason }` and `NoValue { reason }`, is `#[non_exhaustive]`, `Copy`, and implements `Display` and `core::error::Error`. | PLAN.md:G3 | `grep -n 'pub enum Error' -B3 src/error.rs`; compile probe |
| D1.17 | `VERSION` equals the Cargo.toml package version and `ricemath-conv` is the package name. | PLAN.md:D-6; Cargo.toml | `grep -n '^version\\|^name' Cargo.toml` |
| D2.1 | `convolve` equals the direct sum y[n] = sum_j x[j] k[n-j] at fresh points not in tests/fixtures/, within the spec tolerance, for f32 and f64. | spec/direct.yaml formula, tolerance | fresh oracle points (route O), compare |
| D2.2 | `convolve` agrees with scipy.signal.convolve (method direct) at fresh points. | PROVENANCE.md; spec/direct.yaml | route X, fresh points |
| D2.3 | `correlate(x,k)` equals `convolve(x, reverse(conj(k)))` bit for bit and agrees with scipy.signal.correlate for real and complex input. | PLAN.md:G7 | property test on fresh inputs; route X |
| D2.4 | `fftconvolve` and `fftcorrelate` agree with the oracle (DFT sums at 60 digits) within the spec factor times epsilon times a growth term. | spec/fftconv.yaml formula, tolerance | fresh route O points at sizes 1, 2, 3, 31, 32, 33, 1000 |
| D2.5 | `fftconvolve` agrees with scipy.signal.fftconvolve at fresh points. | PROVENANCE.md | route X |
| D2.6 | `circular_convolve` and `circular_correlate` equal the wrapped sums mod n and agree with the numpy.fft route. | spec/circular.yaml | route O and X, fresh points |
| D2.7 | `oaconvolve` and `oacorrelate` agree with `convolve` within the FFT tolerance and with scipy.signal.oaconvolve, including kernel length 1 and kernel near the signal length. | spec/overlap_add.yaml | route O and X |
| D2.8 | `overlap_save` and `OverlapSave` fed in blocks give the same output as the full `convolve` within tolerance, for block sizes 1, 7, 64. | spec/stream.yaml | fresh points, compare |
| D2.9 | `wiener_deconvolve` agrees with the oracle formula X(w)=conj(H) Y / (\|H\|^2 + 1/snr) within the spec tolerance. | spec/wiener.yaml formula | route O, fresh points |
| D2.10 | `method_cost` agrees with the cost model of PLAN.md G8 (direct 2 or 8 per product; 10 per butterfly; 6 per complex product) for fresh (nx, nk). | PLAN.md:G8; spec/method.yaml | hand-free recomputation by the oracle formula |
| D2.11 | Each of the 7 length helpers equals the closed form of its spec (for example `fft_len` is the least power of two >= nx+nk-1). | spec/mode.yaml; PLAN.md:G5 | fresh integers, compare to Python formula |
| D2.12 | The extra families (resample, smoothing, baseline, peaks, volume, circular_2d, batch, axis, direct_fir, exact) agree with their spec formula and with scipy (upfirdn, resample_poly, savgol_filter, gaussian_filter1d, find_peaks) at fresh points. | spec/*.yaml formula | route O and X, fresh points |
| D2.13 | The uncertainty variants (`_u`) give an output std equal to the first-order propagation of the spec formula. | spec/*.yaml formula (`_u`) | oracle propagation at fresh points |
| D2.14 | `convolve_exact` equals the exact integer sum (Python integers) for int64 inputs with sums above 2^64. | spec/exact.yaml | route S (Fraction/int), fresh points |
| D3.1 | Each `range_note` end of each spec is exercised: the value at the end, and one step inside and outside. | spec/*.yaml range_note | script reading `range_note` per spec; fresh probes |
| D3.2 | Mode `valid` with kernel longer than signal returns `InvalidInput` named `k`; no swap. | PLAN.md:D-2 | call each function with `valid`, nk > nx |
| D3.3 | Mode `same` returns nx outputs centred from offset (nk-1)/2, also for nk > nx. | PLAN.md:D-3 | compare to scipy.signal.convolve mode same |
| D3.4 | Mode `full` length is nx+nk-1 for every function that takes a mode. | spec/mode.yaml | `output_len` and a call |
| D3.5 | Empty `x` or empty `k` returns `InvalidInput` named `x` or `k` for each of the 12 explicit functions of the scope. | PLAN.md:G3 | probe |
| D3.6 | An `out` shorter than the result returns `InvalidInput` named `out`; a `scratch` shorter than the helper length names `scratch`. | PLAN.md:G3,G4 | probe |
| D3.7 | The first bad argument is the one reported, in signature order. | PLAN.md:G3 | call with two bad arguments |
| D3.8 | NaN in one input sample: `convolve` keeps NaN local; `fftconvolve` and `oaconvolve` set every output to NaN. | PLAN.md:D-4 | probe with NaN at start, middle, end |
| D3.9 | Infinity in input: the direct methods give IEEE results; `convolve_auto` takes the direct method; FFT methods set all outputs to NaN. | PLAN.md:D-4 | probe, `choose_method` with finite=false |
| D3.10 | Stream and Wiener do not check non-finite input (their docs say so). | PLAN.md:D-4 | read of docs, probe |
| D3.11 | A sum that overflows gives an infinite output, no error, for f32 and f64 (largest finite inputs). | PLAN.md:D-5 | probe with f32::MAX and f64::MAX |
| D3.12 | Zero, negative and subnormal inputs give the oracle result for each float parameter (`snr`, `lambda`, `sigma`, `beta`, `p`, `tol`); out-of-domain values give `InvalidInput` named for the parameter. | spec/*.yaml range_note, validation | probe table per parameter |
| D3.13 | A value that is fine in f64 but overflows or loses precision in f32 (for example 1e30 products, 1e-30 sums) behaves as the spec states for f32. | spec/*.yaml range_note; PLAN.md:D-5 | paired f32/f64 probe |
| D3.14 | `NoValue` is reachable from a public call: a length helper with `usize::MAX` arguments. | PLAN.md:G3 | `fft_len(usize::MAX, 2)` |
| D3.15 | `InvalidInput` is reachable from a public call (empty `x`). | PLAN.md:G3 | probe |
| D3.16 | Regime switches are tested at both sides: `choose_method` at the nx, nk where the cost of Direct, Fft and OverlapAdd cross; ties go to the first of Direct, Fft, OverlapAdd. | PLAN.md:G8 | scan nx, nk; compare to `method_cost` |
| D3.17 | Lengths 1, 2, 3 and powers of two minus and plus 1 give correct results for FFT methods (no power-of-two assumption). | PLAN.md:G5,G6 | probe |
| D3.18 | Oversize `block` or `history` values in the stream object return `InvalidInput`; a zero block is an error named `block`. | PLAN.md:G3,G5 | probe |
| D4.1 | Convolution is commutative for full mode: convolve(x,k) = convolve(k,x) within tolerance. | spec/direct.yaml formula | random fresh pairs |
| D4.2 | Convolution is linear and has delta identity: convolve(x,[1]) = x exactly. | spec/direct.yaml | property |
| D4.3 | Convolution is associative within tolerance (x*k)*h = x*(k*h). | spec/direct.yaml | property |
| D4.4 | Sum of full output = (sum x)(sum k) within tolerance. | conservation law | property |
| D4.5 | Circular convolution has the same DFT-product identity; sum of output equals the product of sums. | spec/circular.yaml | property |
| D4.6 | Correlation of x with itself at lag 0 is the sum of \|x\|^2 and is the maximum modulus of the output. | spec/direct.yaml | property |
| D4.7 | `fft_len` is non-decreasing in nx and nk and is always a power of two >= nx+nk-1. | PLAN.md:G5 | scan |
| D4.8 | The outputs of direct, FFT and overlap-add agree pairwise within tolerance on the same input. | PLAN.md:G7,G8 | property on fresh inputs |
| D4.9 | Wiener with large snr and noise-free data gives back x (round trip: wiener(convolve(x,k), k, big snr) ~ x). | spec/wiener.yaml | round trip, fresh points |
| D4.10 | Savitzky-Golay of a polynomial of degree <= the order is exact; the Gaussian filter conserves the sum of the signal; its kernel sums to 1. | spec/smoothing.yaml | property |
| D4.11 | `resample_poly` with up=down=1 is the identity; the resampled length equals `resample_poly_len`. | spec/resample.yaml | property |
| D4.12 | Peak area of a constant over [lo,hi] equals the constant times (hi-lo); `peak_resolution` is symmetric in its two peaks. | spec/peaks.yaml | property |
| D4.13 | Complex input: conjugation symmetry conv(conj x, conj k) = conj conv(x,k). | spec/direct.yaml | property |
| D4.14 | Results are deterministic: the same input gives the same bits in two calls (no timing in `choose_method`). | PLAN.md:G8 | double call |
| D5.1 | C (capi/include/ricemath_conv.h) exports one function per public Rust function for the f32 and f64 types it supports, and the error kinds RM_CONV_OK, RM_CONV_INVALID_INPUT, RM_CONV_NO_VALUE, RM_CONV_NULL_POINTER, RM_CONV_PANIC, RM_CONV_UNKNOWN_ERROR. | capi/include/ricemath_conv.h:11-20 | grep names of the header against the Rust list |
| D5.2 | C maps `Error::InvalidInput` to RM_CONV_INVALID_INPUT and `Error::NoValue` to RM_CONV_NO_VALUE; a null pointer gives RM_CONV_NULL_POINTER; a panic does not cross the boundary (RM_CONV_PANIC). | capi/include/ricemath_conv.h:11 | call with NULL and with bad length |
| D5.3 | wasm (wasm/src/lib.rs, functions.rs, extra.rs) exposes every public function of the families in the base and maps both error variants to a distinct JS error. | wasm/src; wasm/js/conv_bindings.mjs | `grep -n 'pub fn' wasm/src/*.rs` against the Rust list; node probe |
| D5.4 | Go pure (go/*.go) exposes the 26 families named by `grep -n '^func [A-Z]' go/*.go` (ConvolveAuto, Convolve, Fftconvolve, Oaconvolve, CircularConvolve, MethodCost, ChooseMethod, OutputLen, FftLen, WienerDeconvolve*, and the extras) for Float32 and Float64 through generics. | go/*.go | `grep` against the Rust list |
| D5.5 | Go maps errors to `*InvalidInputError` (Is ErrInvalidInput) and `*NoValueError` (Is ErrNoValue). | go/errors.go:11-29 | `errors.Is` probe |
| D5.6 | Python ctypes (python/pyrmathconv/_functions.py, _signal.py, _transforms.py, _baseline.py) exposes every public function and the classes `InvalidInputError`, `NoValueError`, `NullPointerError`, `PanicError`, `UnknownConvError` under `ConvError`. | python/pyrmathconv/_errors.py:18-51 | `__all__` against the Rust list |
| D5.7 | pyo3 (python/pyo3/src/lib.rs, extra.rs, peaks.rs, smooth.rs) exposes the same function names as ctypes and maps errors to the same exception classes. | python/pyo3/src; _native_pyo3.pyi | name list comparison; this check covers only functions present on the base |
| D5.8 | Each binding replays tests/fixtures/values.tsv and values_f32.tsv within the route tolerances of the spec (no wider). | tests/fixtures/MANIFEST; spec tolerance | run the binding replay with fresh points added |
| D5.9 | The results of the bindings equal the Rust result bit for bit for the same inputs (C, wasm, Go, Python, pyo3), or within the stated difference where Go uses a different math library. | PLAN.md:G1 | cross-binding diff on fresh points |
| D5.10 | An outdated PLAN.md line (C ABI, WASM and others listed as later, PLAN.md:204) is reported as a doc finding, not a code finding. | owner decisions plans 13 and 41 | read |
| D6.1 | Every `pub` item in src/ has a `///` doc. | AGENTS.md lint standard; PLAN.md:G3 | `cargo doc` with `missing_docs` lint; read |
| D6.2 | Each public function doc states units, valid range, citation and the f32 rule (f64 compute and one rounding for published f64 coefficients; the caller's number type for general algorithms). | owner decision D45 | read each doc; script greps `f32` |
| D6.3 | Each public function doc has one example that compiles and runs. | tests/doc_examples.rs; cargo doc tests | `cargo test --doc` |
| D6.4 | Each spec has citations with source, locator and Read value; no locator is written for a source with `read: none` except `missing`. | PROVENANCE.md; PLAN.md:207 | script over spec `citations` |
| D6.5 | The README and the Go and Python READMEs list the same function names as the Rust crate. | README.md; go/README.md; python/README.md | name diff |
| D6.6 | The docs say that the FFT methods set outputs to NaN for a non-finite input and that stream and Wiener do not check. | PLAN.md:D-4 | grep docs |
| D7.1 | Every fixture row in tests/fixtures/exact.tsv, values.tsv and values_f32.tsv comes from tools/oracle generators, listed in MANIFEST, not from crate output. | AGENTS.md fixture rule; tests/fixtures/MANIFEST | regenerate to a temporary folder and diff |
| D7.2 | No test tolerance is wider than the spec tolerance field. | spec/*.yaml tolerance | grep tolerances in tests/ and compare |
| D7.3 | No test has `#[ignore]` without a reason string, and no `#[allow]` exists in the crate. | CLAUDE.md lint standard v1 | `grep -rn 'ignore\\|allow(' src tests` |
| D7.4 | Tests do not compare a crate result with a crate result as the only check (self-comparison): each family has at least one test against an oracle or upstream value. | spec/*.yaml fixture field | read of the test list per family |
| D7.5 | A broken value fails: the replay guard rejects a changed fixture value. | PLAN.md:208 | a mutated copy in a temp folder |
| D7.6 | The tests named in each spec `validation` field exist. | spec/*.yaml validation | `grep -rn` for each name |
