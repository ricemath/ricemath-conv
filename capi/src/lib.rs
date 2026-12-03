#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};

    macro_rules! boundary_test {
        ($test:ident, $function:ident) => {
            #[test]
            fn $test() {
                for line in include_str!("../../tests/fixtures/exact.tsv").lines() {
                    let columns: std::vec::Vec<_> = line.split('\t').collect();
                    if columns.first() != Some(&"output_len") { continue; }
                    let args: std::vec::Vec<_> = columns[1].split(',').collect();
                    let nx = args[0].parse::<usize>().unwrap();
                    let nk = args[1].parse::<usize>().unwrap();
                    let (mode, core_mode) = match args[2] {
                        "full" => (0, Mode::Full), "same" => (1, Mode::Same),
                        "valid" => (2, Mode::Valid), _ => panic!("fixture mode"),
                    };
                    let mut out = 73;
                    let mut detail = Fault { code: 99, field: "", reason: "" }.detail();
                    // SAFETY: both pointers refer to live, distinct writable objects.
                    let code = unsafe { $function(nx, nk, mode, &mut out, &mut detail) };
                    match ricemath_conv::output_len(nx, nk, core_mode) {
                        Ok(value) => {
                            assert_eq!(code, 0); assert_eq!(out.to_ne_bytes(), value.to_ne_bytes());
                            assert_eq!(detail, RmConvErrorDetail::default());
                        }
                        Err(error) => {
                            assert_eq!(out, 73);
                            assert_eq!(code, error_code(&error, &[&["nx"], &["nk"], &["mode"], &["out"]]));
                            assert_eq!(detail, fault_of(&error, &[&["nx"], &["nk"], &["mode"], &["out"]]).detail());
                        }
                    }
                }
                let mut out = 73;
                let mut detail = RmConvErrorDetail::default();
                // SAFETY: both pointers refer to live, distinct writable objects.
                assert_eq!(unsafe { $function(0, 1, 0, &mut out, &mut detail) }, 257);
                assert_eq!(detail.field, text("nx")); assert_eq!(detail.reason, text("must not be 0"));
                assert_eq!(out, 73);
                // SAFETY: out is writable and detail may be null.
                assert_eq!(unsafe { $function(0, 1, 0, &mut out, ptr::null_mut()) }, 257);
                // SAFETY: null output is rejected before use; detail is writable.
                assert_eq!(unsafe { $function(0, 0, 99, ptr::null_mut(), &mut detail) }, 1027);
                assert_eq!(detail.field, text("out")); assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: out is writable and detail may be null.
                assert_eq!(unsafe { $function(1, 1, 99, &mut out, ptr::null_mut()) }, 769);
                assert_eq!(out, 73);
            }
        };
    }
    boundary_test!(boundary_f64, rm_conv_output_len);
    boundary_test!(boundary_f32, rm_conv_output_len_f32);

    #[test]
    fn detail_layout_and_text() {
        assert_eq!(size_of::<RmConvErrorDetail>(), 208);
        assert_eq!([offset_of!(RmConvErrorDetail, code), offset_of!(RmConvErrorDetail, set),
            offset_of!(RmConvErrorDetail, expected), offset_of!(RmConvErrorDetail, found),
            offset_of!(RmConvErrorDetail, index), offset_of!(RmConvErrorDetail, expected_value),
            offset_of!(RmConvErrorDetail, found_value), offset_of!(RmConvErrorDetail, field),
            offset_of!(RmConvErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        let value: [c_char; 4] = text("ééé");
        assert_eq!(value, [c_char::from_ne_bytes([0xc3]), c_char::from_ne_bytes([0xa9]), 0, 0]);
        let error = Error::InvalidInput { name: "k", reason: "bad" };
        assert_eq!(error_code(&error, &[&[], &["nk", "k"]]), 513);
        assert_eq!(error_code(&error, &[]), 1);
        assert_eq!(error_code(&Error::NoValue { reason: "large" }, &[]), 2);
    }

    #[test]
    fn fixed_functions() {
        for (code, name) in [(0, "ok"), (257, "invalid_input"), (2, "no_value"),
            (3, "null_pointer"), (4, "panic"), (5, "unknown_error"), (255, "unknown")] {
            assert_eq!(rm_conv_error_kind(code), code & 255);
            // SAFETY: the fixed function returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_conv_error_kind_name(code)) }.to_str(), Ok(name));
        }
        // SAFETY: version is a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_conv_version()) }.to_str(), Ok(ricemath_conv::VERSION));
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_is_a_fault() {
        let result = run(&[], || -> Result<(), Fault> { panic!("test panic") });
        let fault = result.unwrap_err();
        assert_eq!(fault.code, RM_CONV_PANIC);
        assert_eq!(fault.reason, "the library had an internal error");
    }
}
