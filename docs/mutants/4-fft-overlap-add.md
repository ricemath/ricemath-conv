Mutants not caught before this row: 5; killed by this row: 0; listed as equivalent: 5.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/auto.rs line 250 (axis_run) | `\|\|` to `&&` (first operator) | `not_empty("x", ...)` runs before this line, so when `rows == 0` or `cols == 0` the product is `Some(0)`, which differs from `Some(x.len())`, and the third operand returns the same error. |
| src/fft.rs line 58 (fft) | `<` to `<=` | The only extra case is `i == r`, and `data.swap(i, i)` changes nothing. |
| src/fft.rs line 58 (fft) | `<` to `>` | Bit reversal is an involution and the swapped pairs are disjoint, so each pair `(i, r)` is swapped once, at its larger index instead of its smaller one, with the same result. |
| src/overlap_add.rs line 78 (run) | `-` to `+` | Every block but the last has `p` values, so `block.len() + k.len() - 1` equals the length of `a` and `take` stops there; for the last block `s + block.len() + k.len() - 1` is the full output length, so the extra indices `t` give `t - start >= n` and `out.get_mut` returns `None`. |
| src/overlap_add.rs line 78 (run) | `-` to `/` | The count becomes `block.len() + k.len()`, one value fewer than the `+` mutant, so the same argument holds. |

The tool `cargo mutants` (27.1.0) was run with the command of the row plus `--timeout 120 --re 'fft.rs:58:|overlap_add.rs:78:|auto.rs:250:'`: it tested the 12 mutants on these three lines, caught 7 and reported these 5 as MISSED. The full run of 102 mutants was stopped by the session after about 10 minutes, each time before it ended.
