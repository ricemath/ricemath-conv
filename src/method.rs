//! The cost model of the linear methods and the deterministic method choice.
//!
//! Status: implemented. Row `CHOOSE-METHOD` supplies this module and its test file
//! `tests/method.rs`, with `status: implemented` in `spec/method.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn method_cost(method: Method, nx: usize, nk: usize, complex: bool)
//!     -> Result<usize, Error>
//! pub fn choose_method(nx: usize, nk: usize, complex: bool, finite: bool)
//!     -> Result<Method, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/method.yaml` | `method_cost`, `choose_method` | `exact.tsv method_cost`, `exact.tsv choose_method` |
//!
//! Cost model (real operations; a stated model, not a measurement; all arithmetic in `usize`
//! with `saturating_mul` and `saturating_add`, so a cost that does not fit is `usize::MAX`):
//!
//! ```text
//! Direct:     d nx nk, d = 2 (real samples) or 8 (complex samples)
//! Fft:        L = fft_len(nx, nk); 3 * 10 * (L / 2) * log2(L) + 6 L
//! OverlapAdd: N = oa_block_len(nx, nk); blocks = ceil(nx / (N - nk + 1));
//!             (1 + 2 blocks) * 10 * (N / 2) * log2(N) + blocks * 6 N
//! ```
//!
//! (10 real operations per butterfly, 6 per complex product, 3 transforms for one FFT
//! convolution; overlap-add transforms the kernel once and each block twice.) `log2` of a power
//! of two is `trailing_zeros`.
//!
//! Input rules: `nx >= 1` (name `nx`), `nk >= 1` (name `nk`). `method_cost` of `Fft` or
//! `OverlapAdd` returns the `Error::NoValue` of `crate::mode::fft_len` when `L` does not fit.
//!
//! `choose_method`: `Method::Direct` when `finite` is false (a non-finite input must stay
//! local, see `crate::direct`); else the method of the least cost among `Direct`, `Fft`,
//! `OverlapAdd` in this order, a later method only when its cost is strictly less, and a method
//! whose cost is an error is skipped. The choice is deterministic: it depends only on the
//! arguments, never on a time measurement. `Method` is `crate::mode::Method`.

use crate::error::{Error, invalid};
use crate::mode::{Method, fft_len, oa_block_len};

/// Estimates how much arithmetic a filter method will need. Use it to compare methods before you
/// reserve work space.
///
/// **How it fits:** Use [`choose_method`] to select the smallest count.
/// [`convolve_auto`](crate::auto::convolve_auto) makes that choice during filtering. Read about
/// [algorithm analysis](https://en.wikipedia.org/wiki/Analysis_of_algorithms) on English Wikipedia.
///
/// The stated real-operation cost of `method` for `nx >= 1` and `nk >= 1`.
///
/// Direct costs `d * nx * nk`, with `d = 2` for real samples and `8` when `complex`.
/// FFT costs `30 * (L / 2) * log2(L) + 6 * L`, with `L = fft_len(nx, nk)`.
/// Overlap-add costs `(1 + 2 * b) * 10 * (N / 2) * log2(N) + b * 6 * N`,
/// with `N = oa_block_len(nx, nk)` and `b = ceil(nx / (N - nk + 1))`.
/// Operations saturate at `usize::MAX`; these costs are a model, not measured timings.
/// In WebAssembly (32-bit usize) the largest cost that `method_cost` can show is 4294967295.
/// [`choose_method`] compares the same costs in `u64` on every system.
///
/// Direct and FFT costs do not decrease as either length increases. Overlap-add has
/// this property only while `N` stays the same; its cost can decrease when `N` changes.
/// For example, with `nx = 59`, increasing `nk` from 4 to 5 changes `N` from 32 to 64
/// and the block count from 3 to 1, reducing the cost from 6176 to 6144.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `nx` or `nk` is zero, checked in that order.
/// [`Error::NoValue`] for FFT or overlap-add when its length helper fails.
/// An overflowing cost is `Ok(usize::MAX)`.
///
/// # Examples
///
/// ```
/// use ricemath_conv::method::method_cost;
/// use ricemath_conv::mode::Method;
/// assert_eq!(method_cost(Method::Direct, 3, 5, false), Ok(30));
/// assert_eq!(method_cost(Method::Direct, 3, 5, true), Ok(120));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/method.md#method_cost`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: see-also; locator: missing; no source text was read.
pub fn method_cost(method: Method, nx: usize, nk: usize, complex: bool) -> Result<usize, Error> {
    let cost = cost_u64(method, nx, nk, complex)?;
    // A usize that is 32 bits wide stops at usize::MAX (4294967295).
    Ok(usize::try_from(cost).unwrap_or(usize::MAX))
}

/// The cost of `method` in `u64`, the same on every system. The steps saturate at `u64::MAX`.
/// [`method_cost`] and [`choose_method`] both use it, so the choice does not depend on `usize`.
fn cost_u64(method: Method, nx: usize, nk: usize, complex: bool) -> Result<u64, Error> {
    if nx == 0 {
        return Err(invalid("nx", "must not be 0"));
    }
    if nk == 0 {
        return Err(invalid("nk", "must not be 0"));
    }
    match method {
        Method::Direct => {
            let d: u64 = if complex { 8 } else { 2 };
            Ok(d.saturating_mul(nx as u64).saturating_mul(nk as u64))
        }
        Method::Fft => {
            let l = fft_len(nx, nk)? as u64;
            Ok(30_u64
                .saturating_mul(l / 2)
                .saturating_mul(u64::from(l.trailing_zeros()))
                .saturating_add(6_u64.saturating_mul(l)))
        }
        Method::OverlapAdd => {
            let n = oa_block_len(nx, nk)? as u64;
            let nk = nk as u64;
            // n >= nk, so the capacity is positive; div_ceil avoids nx + capacity overflow.
            let blocks = (nx as u64).div_ceil(n - nk + 1);
            Ok(1_u64
                .saturating_add(2_u64.saturating_mul(blocks))
                .saturating_mul(10)
                .saturating_mul(n / 2)
                .saturating_mul(u64::from(n.trailing_zeros()))
                .saturating_add(blocks.saturating_mul(6).saturating_mul(n)))
        }
    }
}

/// Suggests a filter method from the record and filter sizes. Use it when you want a repeatable
/// choice without timing runs.
///
/// **How it fits:** Use [`method_cost`] to inspect individual estimates.
/// [`convolve_auto`](crate::auto::convolve_auto) and [`correlate_auto`](crate::auto::correlate_auto)
/// check sample finiteness and run the choice. Read about [cost
/// model](https://en.wikipedia.org/wiki/Analysis_of_algorithms) on English Wikipedia.
///
/// Chooses the least [`method_cost`] for `nx >= 1` and `nk >= 1`.
///
/// Direct costs `d * nx * nk` (`d = 2` real, `8` complex); the FFT and overlap-add
/// formulas are stated in [`method_cost`]. Ties prefer `Direct`, then `Fft`, then
/// `OverlapAdd`. A method with an unavailable length is skipped. If `finite` is false,
/// returns `Direct` after checking the lengths, keeping non-finite samples local.
/// The choice depends only on the arguments and uses no timing measurements. Costs are compared
/// as `u64` on every system, so the choice does not change with the size of `usize`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `nx` or `nk` is zero, checked in that order.
/// Saturated costs and unavailable FFT lengths still permit the direct method.
///
/// # Examples
///
/// ```
/// use ricemath_conv::method::choose_method;
/// use ricemath_conv::mode::Method;
/// assert_eq!(choose_method(3, 5, false, true), Ok(Method::Direct));
/// assert_eq!(choose_method(1024, 256, true, false), Ok(Method::Direct));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/method.md#choose_method`.
pub fn choose_method(nx: usize, nk: usize, complex: bool, finite: bool) -> Result<Method, Error> {
    let mut best_cost = cost_u64(Method::Direct, nx, nk, complex)?;
    let mut best = Method::Direct;
    if finite {
        for method in [Method::Fft, Method::OverlapAdd] {
            match cost_u64(method, nx, nk, complex) {
                Ok(cost) if cost < best_cost => {
                    best = method;
                    best_cost = cost;
                }
                _ => {}
            }
        }
    }
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Index of the least cost; ties keep the earlier method, as `choose_method` does.
    fn least(costs: [u64; 3]) -> usize {
        let mut best = 0;
        for (i, c) in costs.iter().enumerate() {
            if *c < costs[best] {
                best = i;
            }
        }
        best
    }

    #[test]
    fn thirty_two_bit_arithmetic_would_choose_another_method() {
        // Lengths below 2^32 for which every 32-bit cost saturates but the 64-bit costs differ.
        let (nx, nk) = (5_000_000_usize, 5_000_000_usize);
        let methods = [Method::Direct, Method::Fft, Method::OverlapAdd];
        let costs = methods.map(|m| cost_u64(m, nx, nk, false).unwrap_or(u64::MAX));
        let limit = u64::from(u32::MAX);
        let narrow = costs.map(|c| c.min(limit));
        assert_eq!(narrow, [limit, limit, limit]);
        assert_eq!(methods[least(narrow)], Method::Direct);
        assert_ne!(least(costs), least(narrow));
        assert_eq!(methods[least(costs)], Method::Fft);
    }
}
