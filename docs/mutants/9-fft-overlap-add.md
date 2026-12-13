Previously uncaught: 6; killed by this row: 0; equivalent: 6.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/auto.rs:250`, `axis_run` | First `||` to `&&` | `not_empty("x", x.len())` has already succeeded, so either zero dimension forces the checked product to differ from the positive input length and the final disjunct rejects the shape anyway. |
| `src/fft.rs:58`, `fft` | `<` to `<=` | The only extra swaps have `i == r`, and swapping an element with itself leaves its bits unchanged. |
| `src/fft.rs:58`, `fft` | `<` to `>` | Bit reversal is an involution, so the loop still swaps each distinct reversal pair exactly once, at its larger index instead of its smaller index, before any butterfly runs. |
| `src/overlap_add.rs:78`, `run` | `-` to `+` | Every nonfinal block already takes the entire FFT buffer, while extra final-block indices lie beyond the full convolution length and therefore outside every mode's trimmed output slice. |
| `src/overlap_add.rs:78`, `run` | `-` to `/` | Replacing subtraction of `1` with division by `1` extends the take limit by one, which is clipped by the FFT buffer for nonfinal blocks and by the trimmed output window for the final block. |
| `src/wiener.rs:202`, `tikhonov_gcv` | `+` to `-` | Subtracting each residual weight accumulates the negative of the original trace in the same order, and the trace is used only as `tr * tr`, which removes its sign. |

The overlap-add argument uses `P = N - nk + 1`: a full block has
`P + nk - 1 = N` retained samples, and a partial block can only be the final
block; its first discarded full-output index is `nx + nk - 1`.
The output slice is trimmed to the mode length before accumulation, so output
tails are protected by the same bound.

For GCV, positive finite lambda makes each defined residual weight nonnegative;
IEEE rounding is symmetric under sign reversal, including overflow to opposite
infinities, and either sign of a zero trace squares to positive zero.
Non-finite inputs are unchecked by the API and can produce NaN under either
expression; NaN payload bits are not specified.

Boundary tests in `tests/mutants_9_fft_overlap_add.rs` exercise zero shape
dimensions, exact and partial overlap-add blocks in all three modes, and an
identity smoother with an exact GCV score. The test
`fft::tests::four_point_impulse_has_exact_spectrum_in_both_directions` exercises
both fixed points and a distinct bit-reversal pair. These tests support the
invariants above; they do not distinguish equivalent implementations.

Validation uses cargo-mutants 27.1.0 with two workers, following the repository
CPU limit. The initial unrestricted scan was interrupted after temporary-storage
build failures; a retry also encountered a transient index-file copy failure.
The six listed mutations are checked from an index-free copy under `target/`
with the library tests and this row's integration test selected.

The workspace Rust tests and doctests, Clippy with warnings denied, fixture and
spec checks, formatting, and validation-report comparison passed. The no_std
library suite also passed separately. The full gate was interrupted during the
full no_std test build because the session time limit approached; no
`GATE GREEN` result is claimed. The complete unrestricted mutation scan remains
unverified; its incomplete runs must not be treated as a full mutation report.

Before the session limit, the clean selected-test scan reported `MISSED` for
both FFT comparisons, the axis disjunction, and overlap-add subtraction changed
to addition, consistent with the proofs. The overlap-add division and GCV
subtraction checks did not finish; their classification here rests on the code
proofs, not a claimed completed mutation run.
