//! Exact replay and route P checks for the stated cost model and method choice.
mod common;

use ricemath_conv::Error;
use ricemath_conv::method::{choose_method, method_cost};
use ricemath_conv::mode::{Method, oa_block_len};

const METHODS: [Method; 3] = [Method::Direct, Method::Fft, Method::OverlapAdd];

struct Cost;
impl common::Run for Cost {
    fn exact(&self, args: &[&str]) -> Result<String, Error> {
        method_cost(
            common::method_of(args[0]),
            common::usize_of(args[1]),
            common::usize_of(args[2]),
            common::usize_of(args[3]) != 0,
        )
        .map(|v| v.to_string())
    }
}

struct Choice;
impl common::Run for Choice {
    fn exact(&self, args: &[&str]) -> Result<String, Error> {
        choose_method(
            common::usize_of(args[0]),
            common::usize_of(args[1]),
            common::usize_of(args[2]) != 0,
            common::usize_of(args[3]) != 0,
        )
        .map(|m| common::method_name(m).to_string())
    }
}

#[test]
fn method_cost_replays_all_rows() {
    // No independent package gives this stated model, so there are no route X rows.
    assert_eq!(
        common::replay::<f64, _>("method_cost", &Cost).counts(),
        (660, 30, 0)
    );
}

#[test]
fn choose_method_replays_all_rows() {
    assert_eq!(
        common::replay::<f64, _>("choose_method", &Choice).counts(),
        (440, 12, 0)
    );
}

#[test]
fn costs_do_not_fall_as_either_length_rises_with_fixed_oa_length() {
    for complex in [false, true] {
        for method in METHODS {
            for nx in 1..=300 {
                for nk in 1..=300 {
                    let cost = method_cost(method, nx, nk, complex).unwrap();
                    for (next_nx, next_nk) in [(nx + 1, nk), (nx, nk + 1)] {
                        // Overlap-add can become cheaper when its FFT block length changes.
                        if method != Method::OverlapAdd
                            || oa_block_len(nx, nk) == oa_block_len(next_nx, next_nk)
                        {
                            assert!(
                                cost <= method_cost(method, next_nx, next_nk, complex).unwrap(),
                                "{method:?}, ({nx}, {nk}) -> ({next_nx}, {next_nk}), complex={complex}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn overlap_add_cost_can_fall_when_the_fft_block_length_changes() {
    // Given nx = 59, increasing nk from 4 to 5 doubles N and reduces three blocks to one.
    for complex in [false, true] {
        let nx: usize = 59;
        for (nk, n, blocks, cost) in [(4, 32, 3, 6176), (5, 64, 1, 6144)] {
            assert_eq!(oa_block_len(nx, nk), Ok(n));
            assert_eq!(nx.div_ceil(n - nk + 1), blocks);
            assert_eq!(method_cost(Method::OverlapAdd, nx, nk, complex), Ok(cost));
        }
        assert!(
            method_cost(Method::OverlapAdd, nx, 5, complex).unwrap()
                < method_cost(Method::OverlapAdd, nx, 4, complex).unwrap()
        );
    }
}

#[test]
fn non_finite_inputs_always_choose_direct() {
    for complex in [false, true] {
        for nx in 1..=300 {
            for nk in 1..=300 {
                assert_eq!(choose_method(nx, nk, complex, false), Ok(Method::Direct));
            }
        }
        assert_eq!(
            choose_method(usize::MAX, usize::MAX, complex, false),
            Ok(Method::Direct)
        );
    }
}

#[test]
fn choice_has_least_cost_and_is_deterministic() {
    for complex in [false, true] {
        for nx in 1..=300 {
            for nk in 1..=300 {
                let chosen = choose_method(nx, nk, complex, true).unwrap();
                assert_eq!(choose_method(nx, nk, complex, true), Ok(chosen));
                let cost = method_cost(chosen, nx, nk, complex).unwrap();
                for method in METHODS {
                    assert!(cost <= method_cost(method, nx, nk, complex).unwrap());
                }
            }
        }
    }
}

#[test]
fn saturated_ties_keep_direct_and_unavailable_lengths_are_skipped() {
    for complex in [false, true] {
        for nk in [1, 2, usize::MAX] {
            assert_eq!(
                method_cost(Method::Direct, usize::MAX, nk, complex),
                Ok(usize::MAX)
            );
            for method in [Method::Fft, Method::OverlapAdd] {
                assert!(matches!(
                    method_cost(method, usize::MAX, nk, complex),
                    Err(Error::NoValue { .. })
                ));
            }
            assert_eq!(
                choose_method(usize::MAX, nk, complex, true),
                Ok(Method::Direct)
            );
        }
        let half_range = 1_usize << (usize::BITS - 2);
        for method in METHODS {
            assert_eq!(
                method_cost(method, half_range, half_range, complex),
                Ok(usize::MAX)
            );
        }
        assert_eq!(
            choose_method(half_range, half_range, complex, true),
            Ok(Method::Direct)
        );
    }
}

#[test]
fn empty_lengths_are_rejected_in_order_even_for_non_finite_inputs() {
    for complex in [false, true] {
        for (nx, nk, name) in [(0, 0, "nx"), (0, 1, "nx"), (1, 0, "nk")] {
            for method in METHODS {
                assert!(matches!(method_cost(method, nx, nk, complex),
                    Err(Error::InvalidInput { name: actual, .. }) if actual == name));
            }
            for finite in [false, true] {
                assert!(matches!(choose_method(nx, nk, complex, finite),
                    Err(Error::InvalidInput { name: actual, .. }) if actual == name));
            }
        }
    }
}

/// The choice of the earlier rule, from the public `method_cost` values: the least cost, with
/// ties to the earlier method, and only the direct method when `finite` is false.
fn choice_from_public_costs(nx: usize, nk: usize, complex: bool, finite: bool) -> Method {
    let direct = method_cost(Method::Direct, nx, nk, complex).expect("direct cost");
    let mut best = (direct, Method::Direct);
    if finite {
        for method in [Method::Fft, Method::OverlapAdd] {
            if let Ok(cost) = method_cost(method, nx, nk, complex) {
                if cost < best.0 {
                    best = (cost, method);
                }
            }
        }
    }
    best.1
}

#[test]
fn choice_matches_the_earlier_rule_on_1000_pairs_of_lengths() {
    let mut pairs = 0_usize;
    for nx in 1..=40_usize {
        for nk in 1..=25_usize {
            for complex in [false, true] {
                assert_eq!(
                    choose_method(nx, nk, complex, true),
                    Ok(choice_from_public_costs(nx, nk, complex, true)),
                    "nx {nx} nk {nk} complex {complex}"
                );
                pairs += 1;
            }
        }
    }
    // A wider grid: long lengths where the costs are large.
    for nx in (1..=300_000_usize).step_by(9_973) {
        for nk in (1..=300_000_usize).step_by(7_919) {
            assert_eq!(
                choose_method(nx, nk, false, true),
                Ok(choice_from_public_costs(nx, nk, false, true)),
                "nx {nx} nk {nk}"
            );
            pairs += 1;
        }
    }
    assert!(pairs >= 1000, "only {pairs} pairs");
}

#[test]
#[cfg(target_pointer_width = "64")]
fn direct_cost_of_65537_squared_is_exact_on_64_bit_systems() {
    assert_eq!(
        method_cost(Method::Direct, 65537, 65537, false),
        Ok(8_590_196_738)
    );
}
