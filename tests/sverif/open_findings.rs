//! Regression evidence for the remaining independent-verification findings.
use super::*;

// Given the remaining families, when the fresh oracle is read, then none can pass vacuously.
#[test]
fn remaining_fresh_families_are_present() {
    for name in [
        "baseline_two_ranges", "baseline_polynomial", "baseline_asls",
        "resample_fourier_u", "resample_poly_kaiser",
        "gaussian_filter_2d", "gaussian_filter_3d", "circular_convolve_3d",
        "correlate_batch", "correlate_axis", "wiener_deconvolve_u",
        "wiener_deconvolve_nsr_u", "tikhonov_gcv_u",
        "peak_area_baseline_u", "peak_resolution_u", "peak_snr_u",
    ] {
        assert!(families(name).len() >= 3, "missing fresh rows for {name}");
    }
}
