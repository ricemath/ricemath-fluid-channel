//! Edge and coverage checks for the C number forms.
use ricemath_fluid_channel_capi::number_forms::{
    RmRatio, rm_fluidchannel_critical_shear_stress_i64,
    rm_fluidchannel_critical_shear_stress_ratio, rm_fluidchannel_parabola_top_width_i64,
    rm_fluidchannel_parabola_top_width_ratio,
};
use ricemath_fluid_channel_capi::{
    RmFluidchannelSection, rm_fluidchannel_error_kind, rm_fluidchannel_flow_area_f32,
};
use std::{collections::BTreeMap, fs, path::Path};

#[test]
fn rounded_forms_refuse_inexact_integers_and_zero_denominators() {
    let mut out = 71.0;
    for (n, d) in [
        (9_007_199_254_740_993, 1),
        (1, 0),
        (18_014_398_509_481_986, 2),
    ] {
        // SAFETY: output is writable local storage; detail is null.
        let code = unsafe {
            rm_fluidchannel_parabola_top_width_ratio(
                RmRatio { num: n, den: d },
                RmRatio { num: 1, den: 1 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(rm_fluidchannel_error_kind(code), 1);
        assert_eq!(out, 71.0);
    }
    // SAFETY: output is writable local storage; detail is null.
    let code = unsafe {
        rm_fluidchannel_parabola_top_width_i64(
            9_007_199_254_740_993,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_fluidchannel_error_kind(code), 1);
    assert_eq!(out, 71.0);
}

#[test]
fn exact_results_preserve_large_integers_and_refuse_overflow() {
    let mut out = RmRatio { num: 0, den: 1 };
    // SAFETY: output is writable local storage; detail is null.
    let code = unsafe {
        rm_fluidchannel_critical_shear_stress_i64(
            9_007_199_254_740_993,
            2,
            1,
            1,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        out,
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1
        }
    );
    // SAFETY: output is writable local storage; detail is null.
    let code = unsafe {
        rm_fluidchannel_critical_shear_stress_i64(
            i64::MAX,
            3,
            1,
            1,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_fluidchannel_error_kind(code), 3);
    assert_eq!(out.num, 9_007_199_254_740_993);
}

#[test]
fn an_exact_denominator_outside_int64_is_refused() {
    let one = RmRatio { num: 1, den: 1 };
    let mut out = one;
    // SAFETY: output is writable local storage; detail is null.
    let code = unsafe {
        rm_fluidchannel_critical_shear_stress_ratio(
            RmRatio {
                num: 1,
                den: i64::MAX,
            },
            RmRatio { num: 2, den: 1 },
            one,
            RmRatio { num: 1, den: 2 },
            one,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_fluidchannel_error_kind(code), 3);
    assert_eq!(out, one);
}

#[test]
fn f32_result_above_range_is_an_error_and_does_not_write() {
    let section = RmFluidchannelSection {
        width: f32::MAX,
        bottom_width: 0.0,
        side_slope: 0.0,
        diameter: 0.0,
        kind: 0,
    };
    let mut out = 71.0;
    // SAFETY: pointers refer to disjoint local values; detail is null.
    let code = unsafe {
        rm_fluidchannel_flow_area_f32(&raw const section, 2.0, &raw mut out, core::ptr::null_mut())
    };
    assert_ne!(code, 0);
    assert_eq!(out, 71.0);
}

#[test]
fn every_index_form_has_a_declaration_or_a_documented_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let coverage = fs::read_to_string(root.join("docs/c-number-forms.tsv")).unwrap();
    let rows: BTreeMap<_, _> = coverage
        .lines()
        .skip(1)
        .map(|line| {
            let cols: Vec<_> = line.split('\t').collect();
            (cols[0], cols)
        })
        .collect();
    let headers = fs::read_to_string(root.join("capi/include/ricemath_fluidchannel.h")).unwrap()
        + &fs::read_to_string(root.join("capi/include/ricemath_fluidchannel_expansion.h")).unwrap();
    for line in index.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let row = rows
            .get(fields[1])
            .expect("each index function needs a C coverage row");
        for (i, suffix) in [(1, "f32"), (2, "ratio"), (3, "i64")] {
            if row[i] == "yes" {
                assert!(headers.contains(&format!("rm_fluidchannel_{}_{suffix}(", fields[1])));
            } else {
                assert!(!row[4].is_empty(), "{}_{suffix} needs a reason", fields[1]);
            }
        }
    }
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    assert!(page.contains("## Number types"));
    assert!(
        page.contains("docs/c-number-forms.tsv") || page.contains("../docs/c-number-forms.tsv")
    );
}
