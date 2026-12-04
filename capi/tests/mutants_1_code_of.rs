//! Regression tests for C method conversion, flags, codes and error text.
use core::{ffi::CStr, ptr};
use ricemath_conv::{
    Error, Method,
    method::{choose_method, method_cost},
};
use ricemath_conv_capi as c;

fn name(code: i32) -> &'static CStr {
    // SAFETY: the export returns a static NUL-terminated string for every code.
    unsafe { CStr::from_ptr(c::rm_conv_error_kind_name(code)) }
}

fn assert_failure(code: i32, expected: i32, detail: &c::RmConvErrorDetail, field: &str) {
    assert_eq!(code, expected);
    assert_eq!(detail.code, expected);
    assert_eq!(c::rm_conv_error_kind(code), expected & 255);
    assert_eq!(name(code), c"invalid_input");
    assert_eq!(detail.set, 0);
    // The conversion error has no numeric payload and a fixed validation reason.
    let reason = if field == "method" {
        "must be 0, 1 or 2"
    } else {
        "must be 0 or 1"
    };
    assert!(
        detail.reason.iter().copied().eq(reason
            .bytes()
            .map(|b| core::ffi::c_char::from_ne_bytes([b]))
            .chain(core::iter::repeat(0))
            .take(128))
    );
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
    assert!(
        detail.field.iter().copied().eq(field
            .bytes()
            .map(|b| core::ffi::c_char::from_ne_bytes([b]))
            .chain(core::iter::repeat(0))
            .take(32))
    );
}

macro_rules! method_tests {
    ($cost_test:ident, $choice_test:ident, $cost:ident, $choice:ident) => {
        #[test]
        fn $cost_test() {
            // Given each ABI method and boolean, when called, then cost matches the core.
            for (code, method) in [
                (0, Method::Direct),
                (1, Method::Fft),
                (2, Method::OverlapAdd),
            ] {
                for complex in [false, true] {
                    let mut out = usize::MAX;
                    let mut detail = c::RmConvErrorDetail::default();
                    let flag = i32::from(complex);
                    // SAFETY: output and detail are distinct live writable objects.
                    let status = unsafe { c::$cost(code, 59, 5, flag, &mut out, &mut detail) };
                    assert_eq!(status, 0);
                    assert_eq!(
                        out.to_ne_bytes(),
                        method_cost(method, 59, 5, complex).unwrap().to_ne_bytes()
                    );
                    assert_eq!(detail, c::RmConvErrorDetail::default());
                }
            }
            for invalid in [-1, 3, i32::MAX] {
                let mut out = usize::MAX;
                let mut detail = c::RmConvErrorDetail::default();
                // SAFETY: output and detail are distinct live writable objects.
                let status = unsafe { c::$cost(invalid, 1, 1, 0, &mut out, &mut detail) };
                assert_failure(status, 257, &detail, "method");
                assert_eq!(out, usize::MAX);
                // SAFETY: output and detail are distinct live writable objects.
                let status = unsafe { c::$cost(0, 1, 1, invalid, &mut out, &mut detail) };
                assert_failure(status, 1025, &detail, "complex");
                assert_eq!(out, usize::MAX);
            }
        }

        #[test]
        fn $choice_test() {
            let mut seen = [false; 3];
            // Given small, FFT and overlap-add workloads, then all method codes reach C.
            for (nx, nk) in [(1, 1), (1024, 256), (1_000_000, 64)] {
                for complex in [false, true] {
                    for finite in [false, true] {
                        let expected = choose_method(nx, nk, complex, finite).unwrap();
                        let (code, slot) = match expected {
                            Method::Direct => (0, &mut seen[0]),
                            Method::Fft => (1, &mut seen[1]),
                            Method::OverlapAdd => (2, &mut seen[2]),
                        };
                        *slot = true;
                        let mut out = -1;
                        let mut detail = c::RmConvErrorDetail::default();
                        // SAFETY: output and detail are distinct live writable objects.
                        let status = unsafe {
                            c::$choice(
                                nx,
                                nk,
                                i32::from(complex),
                                i32::from(finite),
                                &mut out,
                                &mut detail,
                            )
                        };
                        assert_eq!(status, 0);
                        assert_eq!(out, code);
                        assert_eq!(detail, c::RmConvErrorDetail::default());
                    }
                }
            }
            assert_eq!(seen, [true; 3]);
            for invalid in [-1, 2, i32::MAX] {
                let mut out = -1;
                let mut detail = c::RmConvErrorDetail::default();
                // SAFETY: output and detail are distinct live writable objects.
                let status = unsafe { c::$choice(1, 1, invalid, 1, &mut out, &mut detail) };
                assert_failure(status, 769, &detail, "complex");
                assert_eq!(out, -1);
                // SAFETY: output and detail are distinct live writable objects.
                let status = unsafe { c::$choice(1, 1, 0, invalid, &mut out, &mut detail) };
                assert_failure(status, 1025, &detail, "finite");
                assert_eq!(out, -1);
            }
            let mut out = -1;
            // SAFETY: output is live writable storage; null detail is permitted.
            let status = unsafe { c::$choice(1, 1, 0, 1, &mut out, ptr::null_mut()) };
            assert_eq!((status, out), (0, 0));
            let mut detail = c::RmConvErrorDetail::default();
            // SAFETY: null output is rejected before use; detail is writable.
            let status = unsafe { c::$choice(1, 1, 0, 1, ptr::null_mut(), &mut detail) };
            assert_eq!(status, 1283);
            assert_eq!(detail.code, status);
            assert_eq!(detail.set, 0);
            assert_eq!(c::rm_conv_error_kind(status), 3);
            assert_eq!(name(status), c"null_pointer");
        }
    };
}
method_tests!(
    method_cost_codes,
    chosen_method_codes,
    rm_conv_method_cost,
    rm_conv_choose_method
);
method_tests!(
    method_cost_codes_f32,
    chosen_method_codes_f32,
    rm_conv_method_cost_f32,
    rm_conv_choose_method_f32
);

#[test]
fn every_kind_and_position_has_exact_name() {
    // Given every documented kind, when high bytes are present, then only the low byte selects its name.
    for (kind, expected) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for position in [0, 256, 1024, 0x7fff_ff00] {
            let code = position + kind;
            assert_eq!(c::rm_conv_error_kind(code), kind);
            assert_eq!(name(code), expected);
        }
    }
}

#[test]
fn detail_text_truncates_at_utf8_boundary_and_terminates() {
    // Given full and overflowing texts, when rendered, then all bytes and the final NUL are exact.
    for (field, reason) in [
        ("a".repeat(31), "b".repeat(127)),
        ("a".repeat(32), "b".repeat(128)),
        (
            format!("{}é", "a".repeat(30)),
            format!("{}€", "b".repeat(126)),
        ),
    ] {
        // Error text is static in the core; leak only these small test strings.
        let error = Error::InvalidInput {
            name: Box::leak(field.into_boxed_str()),
            reason: Box::leak(reason.into_boxed_str()),
        };
        let detail = c::fault_of(&error, &[]).detail();
        assert_eq!(detail.code, 1);
        assert_eq!(detail.set, 0);
        let Error::InvalidInput { name, reason } = error else {
            return;
        };
        for (actual, source) in [
            (detail.field.as_slice(), name),
            (detail.reason.as_slice(), reason),
        ] {
            let mut expected = vec![0; actual.len()];
            let mut used = 0;
            for ch in source.chars() {
                let mut bytes = [0; 4];
                let encoded = ch.encode_utf8(&mut bytes);
                if used + encoded.len() >= expected.len() {
                    break;
                }
                for byte in encoded.bytes() {
                    expected[used] = core::ffi::c_char::from_ne_bytes([byte]);
                    used += 1;
                }
            }
            assert_eq!(actual, expected);
            assert_eq!(actual.last(), Some(&0));
        }
    }
}
