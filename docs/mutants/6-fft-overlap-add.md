Mutants not caught before this row: 6; killed by this row: 0; listed as equivalent: 6.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/auto.rs line 250 (axis_run) | `\|\|` to `&&` (first operator, col 18) | `not_empty("x", ...)` runs first, so `x.len() >= 1`, and when `rows == 0` or `cols == 0` the product `Some(0)` is not `Some(x.len())`, so the third operand returns the same `shape` error. |
| src/fft.rs line 58 (fft) | `<` to `<=` (col 14) | The only new case is `i == r`, and `data.swap(i, i)` changes nothing. |
| src/fft.rs line 58 (fft) | `<` to `>` (col 14) | The bit reversal `i -> r` is an involution with disjoint pairs, so each pair is swapped once, at its larger index instead of its smaller one, and the permutation is the same. |
| src/overlap_add.rs line 78 (run) | `-` to `+` (col 59) | For each full block `block.len() + k.len() - 1 == block_len == a.len()`, so `take` is already limited by `a`; for the last block the two extra indices `t` are at or past the full output length `x.len() + k.len() - 1`, so `t - start >= n` and `out.get_mut` gives `None`. |
| src/overlap_add.rs line 78 (run) | `-` to `/` (col 59) | The count becomes `block.len() + k.len()`, one extra index at the full output length, which the same `a.len()` and `out.get_mut` limits drop. |
| src/wiener.rs line 202 (tikhonov_gcv) | `+` to `-` in `tr = tr + r` (col 17) | `tr` is used only as `tr * tr`, and IEEE rounding is symmetric in sign, so the sum of `-r` is the exact negation of the sum of `r` and its square has the same bits. |

No new test file was made: no test can tell these mutants from the real code, and the mutants on these
four lines that a test can see were already caught. No mutant showed a fault in the real code.

The tool `cargo mutants` (27.1.0) was run with the command of the row plus `--timeout 120 --re
'fft.rs:58:|overlap_add.rs:78:|auto.rs:250:|wiener.rs:202:'`: it tested the 14 mutants on these four
lines, caught 8 and reported these 6 as MISSED.
