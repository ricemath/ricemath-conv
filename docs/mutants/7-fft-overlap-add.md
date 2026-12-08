Mutants not caught before this row: 6; killed by this row: 0; listed as equivalent: 6.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/auto.rs line 250 (axis_run) | `\|\|` to `&&` (col 18) | `not_empty("x", ...)` runs first, so when `rows == 0` or `cols == 0` the product `Some(0)` differs from `Some(x.len())` and the third operand returns the same `shape` error. |
| src/fft.rs line 58 (fft) | `<` to `<=` (col 14) | The only new case is `i == r`, where `data.swap(i, i)` changes nothing. |
| src/fft.rs line 58 (fft) | `<` to `>` (col 14) | Bit reversal is its own inverse, so each pair `(i, r)` is still swapped exactly once, at its larger index, and the pairs are disjoint. |
| src/overlap_add.rs line 78 (run) | `-` to `+` (col 59) | `take` stops at `a.len() == block_len` for every block of `p` values, and the extra indices of a shorter last block are at or past the full output length, where `out.get_mut` gives `None`. |
| src/overlap_add.rs line 78 (run) | `-` to `/` (col 59) | The count becomes `block.len() + k.len()`, one extra index that the same `a.len()` and `out.get_mut` limits drop. |
| src/wiener.rs line 202 (tikhonov_gcv) | `+` to `-` in `tr = tr + r` (col 17) | `tr` is used only in `tr * tr`, and IEEE rounding is symmetric in sign, so the negated sum has a square with the same bits. |

No new test file was made, because no test can tell these mutants from the real code. No mutant showed
a fault in the real code.

The command `cargo mutants` was not run for this row. The six changes were made by hand in two sets
(`<=`, `+`, `&&` and the `tr - r` change together; then `>`, `/`, `&&` and `tr - r`), and
`cargo test --offline` passed with each set.
