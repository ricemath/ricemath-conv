Mutants not caught before this row: 6; killed by this row: 0; listed as equivalent: 6.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/auto.rs line 250 (axis_run) | `\|\|` to `&&` (first operator, col 18) | `not_empty("x", ...)` runs before this line, so when `rows == 0` or `cols == 0` the product is `Some(0)`, which differs from `Some(x.len())`, and the third operand returns the same error. |
| src/fft.rs line 58 (fft) | `<` to `<=` (col 14) | The only extra case is `i == r`, and `data.swap(i, i)` changes nothing. |
| src/fft.rs line 58 (fft) | `<` to `>` (col 14) | Bit reversal is an involution and the swapped pairs are disjoint, so each pair `(i, r)` is swapped once, at its larger index instead of its smaller one, with the same result. |
| src/overlap_add.rs line 78 (run) | `-` to `+` (col 59) | Every block but the last has `p = block_len - k.len() + 1` values, so `block.len() + k.len() - 1` equals the length of `a` and `take` stops there; for the last block `s + block.len() + k.len() - 1` is the full output length, so each extra index `t` gives `t - start >= n` and `out.get_mut` returns `None`. |
| src/overlap_add.rs line 78 (run) | `-` to `/` (col 59) | The count becomes `block.len() + k.len()`, one value fewer than the `+` mutant, so the same argument holds. |
| src/wiener.rs line 202 (tikhonov_gcv) | `+` to `-` in `tr = tr + r` (col 17) | `tr` is used only as `tr * tr` in the return value, and IEEE round-to-nearest is symmetric in sign, so the running sum of `-r` is the exact negation of the sum of `r` and its square has the same bits. |

The tool `cargo mutants` (27.1.0) was run with the command of the row plus `--timeout 120 --re 'fft.rs:58:|overlap_add.rs:78:|auto.rs:250:|wiener.rs:202:'`: it tested the 14 mutants on these four lines, caught 8 and reported these 6 as MISSED. No mutant showed a fault in the real code.
