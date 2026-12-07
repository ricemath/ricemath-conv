Mutants not caught before this row: 6; killed by this row: 0; listed as equivalent: 6.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/auto.rs line 250 (axis_run) | `\|\|` to `&&` (first operator) | `x` is checked nonempty before this line, so when `rows == 0` or `cols == 0` the product is 0 and differs from `x.len()`, and the third operand returns the same error. |
| src/fft.rs line 58 (fft) | `<` to `<=` | The only extra case is `i == r`, and `data.swap(i, i)` changes nothing. |
| src/fft.rs line 58 (fft) | `<` to `>` | Bit reversal is an involution, so each pair `(i, r)` is swapped once, at its larger index instead of its smaller one. |
| src/overlap_add.rs line 78 (run) | `-` to `+` | `a` has `N = P + k.len() - 1` values, so `take` stops there for a full block, and for the last block the extra value lies at or after the full output length and is dropped by `out.get_mut`. |
| src/overlap_add.rs line 78 (run) | `-` to `/` | The count becomes `block.len() + k.len() / 1`, which is the same count as the `+` mutant, so the same argument holds. |
| src/wiener.rs line 202 (tikhonov_gcv) | `+` to `-` | `tr` starts at zero, so it becomes the exact negation of the sum, and the result uses only `tr * tr`, whose bits do not depend on the sign. |

The mutation tool could not be run in this session (`cargo` is not on the path), so these entries come from reading the code. Each location was found by its function and its operator.
