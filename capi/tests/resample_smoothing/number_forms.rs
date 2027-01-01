//! Number forms keep exact integer inputs out of implicit C double conversions.
use ricemath_conv_capi::*;

macro_rules! call {
    ($call:expr) => {{
        // SAFETY: tests supply valid caller buffers, or null to test boundary validation.
        unsafe { $call }
    }};
}

#[test]
fn scalar_forms_match_plain_and_reject_invalid_numbers() {
    let mut plain = 0;
    let mut single = 0;
    let mut ratio = 0;
    let mut integer = 0;
    let detail = core::ptr::null_mut();
    assert_eq!(
        call!(rm_conv_gaussian_kernel_len(
            2.0,
            4.0,
            &raw mut plain,
            detail
        )),
        0
    );
    assert_eq!(
        call!(rm_conv_gaussian_kernel_len_f32(
            2.0,
            4.0,
            &raw mut single,
            detail
        )),
        0
    );
    assert_eq!(
        call!(rm_conv_gaussian_kernel_len_ratio(
            RmRatio { num: 2, den: 1 },
            RmRatio { num: 4, den: 1 },
            &raw mut ratio,
            detail
        )),
        0
    );
    assert_eq!(
        call!(rm_conv_gaussian_kernel_len_i64(
            2,
            4,
            &raw mut integer,
            detail
        )),
        0
    );
    assert_eq!((plain, plain, plain), (single, ratio, integer));
    assert_eq!(plain, 17);
    for num in [9_007_199_254_740_993, i64::MAX] {
        let code = call!(rm_conv_gaussian_kernel_len_i64(
            num,
            4,
            &raw mut integer,
            detail
        ));
        assert_eq!(rm_conv_error_kind(code), RM_CONV_INVALID_INPUT);
        let code = call!(rm_conv_gaussian_kernel_len_ratio(
            RmRatio { num, den: 1 },
            RmRatio { num: 4, den: 1 },
            &raw mut ratio,
            detail
        ));
        assert_eq!(rm_conv_error_kind(code), RM_CONV_INVALID_INPUT);
    }
    let code = call!(rm_conv_gaussian_kernel_len_ratio(
        RmRatio { num: 1, den: 0 },
        RmRatio { num: 4, den: 1 },
        &raw mut ratio,
        detail
    ));
    assert_eq!(rm_conv_error_kind(code), RM_CONV_INVALID_INPUT);
    assert_eq!((ratio, integer), (plain, plain));
    let code = call!(rm_conv_gaussian_kernel_len_f32(
        f32::INFINITY,
        4.0,
        &raw mut single,
        detail
    ));
    assert_eq!(rm_conv_error_kind(code), RM_CONV_INVALID_INPUT);
}

#[test]
fn required_output_precedes_input_validation_and_detail_is_cleared() {
    let mut detail = RmConvErrorDetail::default();
    let code = call!(rm_conv_gaussian_kernel_len_i64(
        i64::MAX,
        4,
        core::ptr::null_mut(),
        &raw mut detail
    ));
    assert_eq!(rm_conv_error_kind(code), RM_CONV_NULL_POINTER);
    assert_eq!(detail.code, code);
    let mut out = 0;
    assert_eq!(
        call!(rm_conv_gaussian_kernel_len_i64(
            2,
            4,
            &raw mut out,
            &raw mut detail
        )),
        0
    );
    assert_eq!(detail, RmConvErrorDetail::default());
}

#[test]
fn index_forms_have_exports_or_documented_exceptions() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("missing root")?;
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv"))?;
    let page = std::fs::read_to_string(root.join("docs/c-api.md"))?;
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_conv.h"))?;
    for line in index.lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if row[column] != "-" {
                let name = format!("rm_conv_{}_{suffix}", row[1]);
                assert!(
                    header.contains(&format!(" {name}(")) || page.contains(&format!("`{name}`:")),
                    "unaccounted form: {name}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn nonintegral_ratios_round_once_and_accept_negative_denominators() {
    let mut out = 0;
    let mut plain = 0;
    let detail = core::ptr::null_mut();
    assert_eq!(
        call!(rm_conv_gaussian_kernel_len_ratio(
            RmRatio { num: -1, den: -2 },
            RmRatio { num: 8, den: 2 },
            &raw mut out,
            detail
        )),
        0
    );
    assert_eq!(
        call!(rm_conv_gaussian_kernel_len(
            0.5,
            4.0,
            &raw mut plain,
            detail
        )),
        0
    );
    assert_eq!(out, plain);
}

#[test]
fn exported_number_forms_have_explicit_xll_exceptions() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("missing root")?;
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_conv.h"))?;
    let page = std::fs::read_to_string(root.join("docs/excel-xll.md"))?;
    let report = std::fs::read_to_string(root.join("docs/language-coverage.md"))?;
    let exclusions: Vec<_> = page
        .lines()
        .filter_map(|line| line.strip_prefix("Not in this language: "))
        .flat_map(|line| line.split(", "))
        .collect();
    for line in header.lines() {
        let Some(declaration) = line.strip_prefix("int32_t rm_conv_") else {
            continue;
        };
        let Some((name, _)) = declaration.split_once('(') else {
            continue;
        };
        let Some(plain) = name
            .strip_suffix("_ratio")
            .or_else(|| name.strip_suffix("_i64"))
        else {
            continue;
        };
        assert!(header.contains(&format!("int32_t rm_conv_{plain}(")));
        assert!(exclusions.contains(&name), "XLL page omits {name}");
        assert!(report.contains(&format!(
            "| excel-xll | {name} | the forms of this language come with its own task |"
        )));
    }
    Ok(())
}
