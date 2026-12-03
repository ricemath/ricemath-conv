Mutants not caught before this row: 5; killed by this row: 1; listed as equivalent: 4.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/fft.rs line 58 (fft) | `<` to `<=` | The only extra case is `i == r`, and `data.swap(i, i)` changes nothing. |
| src/fft.rs line 58 (fft) | `<` to `>` | Bit reversal is an involution, so each pair `(i, r)` is swapped once, at its larger index instead of its smaller one. |
| src/fftconv.rs line 89 (run) | `&&` to `\|\|` | A sample that is not finite spreads NaN into every bin of the FFT, so every output is NaN also when the early NaN fill is skipped. |
| src/overlap_add.rs line 78 (run) | `-` to `+` | `a` has `N = P + k.len() - 1` values, so `take` stops there for a full block, and for the last block the extra values lie at or after the full output length and are dropped by `out.get_mut`. |

Killed: src/overlap_add.rs line 78 `-` to `/`, by `overlap_add_keeps_the_tail_of_every_block` in `tests/mutants_1_fft_overlap_add.rs`.
