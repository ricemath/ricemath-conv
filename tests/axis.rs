//! Axis reference replay and layout properties for all sample types.
use ricemath_conv::auto::{convolve_axis, correlate_axis, convolve_batch, correlate_batch};
use ricemath_conv::mode::{fft_scratch_len, output_len};
use ricemath_conv::{Complex, Error, Float, Mode, Sample};
