Previously uncaught: 8; killed by this row: 2; equivalent: 6.

The locations below use function names and the original audit line numbers.
`tests/mutants_2_auto_fft.rs` covers the two observable changes:

| Location | Mutation | Test |
|---|---|---|
| `auto::axis_run`, line 259 | `k.len() > n` → `k.len() >= n` | `valid_axis_accepts_a_kernel_exactly_as_long_as_the_axis` checks both axes and both operations, exact sums and the untouched output tail. |
| `fftconv::run`, line 89 | `all_finite(x) && all_finite(k)` → `all_finite(x) || all_finite(k)` | `singleton_fft_poisoning_checks_each_input_independently` requires NaN for either non-finite singleton input, where no FFT butterflies otherwise propagate it. |

Each test passes on the original code and fails when its mutation is applied
alone. The new tests finish in less than one second together.

Equivalent mutations:

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `auto::axis_run`, line 250 | First `||` → `&&` | `x` is already nonempty, so either zero dimension makes the checked product differ from `Some(x.len())`, and that final disjunct still rejects the shape. |
| `fft::fft`, line 58 | `i < r` → `i <= r` | Equality adds only `data.swap(i, i)`, which leaves every bit unchanged. |
| `fft::fft`, line 58 | `i < r` → `i > r` | Bit reversal is an involution, so the opposite comparison swaps the same disjoint index pairs once each. |
| `overlap_add::run`, line 78 | `block.len() + k.len() - 1` → `block.len() + k.len() + 1` | A full block already consumes the entire FFT buffer, while extra samples of the final partial block have full-output indices beyond every mode window and cannot reach `out.get_mut`. |
| `overlap_add::run`, line 78 | `block.len() + k.len() - 1` → `block.len() + k.len() / 1` | Division by one adds one iteration at most, clipped by the FFT buffer for full blocks and by the output window for the final partial block. |
| `wiener::tikhonov_gcv`, line 202 | `tr = tr + r` → `tr = tr - r` | Subtraction from zero accumulates the negated trace with identical magnitudes, and the trace is used only as `tr * tr` in the returned score. |

Validation with cargo-mutants 27.1.0:

- Initial audit: 243 mutations assessed; 213 caught, 8 missed, 21 unviable,
  and 1 timeout. All eight misses are accounted for above.
- The initial timeout was `overlap_add::run`, line 68, `-` → `/` in
  the samples-per-block calculation; it is separate from the eight reported
  misses and is checked again in the final audit.
- Final audit: 243 mutations assessed; 209 caught, 6 missed, 21 unviable, and 7 timeouts.

The final audit used its automatically selected 20-second test timeout and
reported the following timeouts; these are recorded separately and are not
classified as equivalent. The six Richardson–Lucy mutations were caught in
the initial audit, so their final timeout outcomes do not establish an
additional surviving mutation.

| Location | Mutation |
|---|---|
| `overlap_add::run`, line 68, column 23 | `-` → `/` |
| `wiener::richardson_lucy_impl`, line 266, column 21 | `||` → `&&` |
| `wiener::richardson_lucy_impl`, line 266, column 32 | `>` → `==` |
| `wiener::richardson_lucy_impl`, line 266, column 32 | `>` → `<` |
| `wiener::richardson_lucy_impl`, line 266, column 32 | `>` → `>=` |
| `wiener::richardson_lucy_impl`, line 266, column 45 | Delete `!` |
| `wiener::richardson_lucy_impl`, line 275, column 19 | `==` → `!=` |

After the final mutation audit, `tools/gate.sh` exited 0 with last line
`GATE GREEN`; cache environment variables pointed under `target/` to respect
the writable checkout. Both new tests passed in standard and no_std runs in
0.00 seconds. Production source files and fixtures are unchanged.

Retained-review verification: both regression tests pass again with the default
features and finish in 0.00 seconds. The checkout's Perl example does not pass
`perltidy --profile=perl/.perltidyrc -st perl/examples/example.pl` compared with
the committed file: `my @full` needs one extra alignment space before `=`.
That example is outside this row's permitted test and documentation paths;
correcting it requires an owner-approved scope exception.
The retained-review gate rerun exited 1; `GATE GREEN` is not established for
this checkout. The independent formatter comparison above reproduces the
reviewed failure without changing the protected example.
