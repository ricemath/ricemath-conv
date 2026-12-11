Mutants not caught before this row: 6; killed by this row: 0; listed as equivalent: 6.

| Location | Mutation | Why equal |
|---|---|---|
| src/auto.rs:250 `axis_run` col 18 | `rows == 0 \|\| cols == 0` to `&&` | `x` is nonempty here, so when only one of `rows`, `cols` is 0 the product check `checked_mul != Some(x.len())` returns the same `shape` error. |
| src/fft.rs:58 `fft` col 14 | `i < r` to `i <= r` | The extra case `i == r` is `data.swap(i, i)`, which changes nothing. |
| src/fft.rs:58 `fft` col 14 | `i < r` to `i > r` | Bit reversal is an involution, so each pair `{i, r}` is swapped exactly once, at its larger index, giving the same permutation. |
| src/overlap_add.rs:78 `run` col 59 | `- 1` to `+ 1` | `take` is bounded by `a.len() == block_len`, and for the last short block the extra index maps to `t = x.len() + k.len() - 1`, which is past every mode window, so `out.get_mut` returns `None`. |
| src/overlap_add.rs:78 `run` col 59 | `- 1` to `/ 1` | Same as above: `k.len() / 1` equals `k.len()`, one extra index, again capped by `a.len()` or beyond the output window. |
| src/wiener.rs:202 `tikhonov_gcv` col 17 | `tr = tr + r` to `tr - r` | `tr` only appears as `tr * tr`, and negating a sum of the same terms is exact in floating point, so the square is bit-equal. |
