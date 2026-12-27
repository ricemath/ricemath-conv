//! The cost model of the linear methods and the deterministic method choice.
//!
//! Status: implemented. Row `CHOOSE-METHOD` supplies this module and its test file
//! `tests/method.rs`, with `status: implemented` in `spec/method.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn method_cost(method: Method, nx: usize, nk: usize, complex: bool) -> Result<usize, Error> {
    let cost = cost_u64(method, nx, nk, complex)?;
    // On a system with a 32-bit usize the cost is limited to usize::MAX (4294967295).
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
