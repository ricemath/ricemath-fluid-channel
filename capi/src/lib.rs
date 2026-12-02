#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    macro_rules! call {
        ($f:ident, $($arg:expr),*) => {{
            let mut out = F::from_f64(77.0);
            // SAFETY: arguments are live, aligned locals or explicitly tested null pointers.
            let code = unsafe { $f($($arg,)* &raw mut out) };
            (code, out.to_bits())
        }};
    }
    macro_rules! same {
        ($f:ident, $expected:expr, $params:expr, $($arg:expr),*) => {{
            let actual = call!($f, $($arg),*);
            let expected = match $expected {
                Ok(v) => (0, v.to_bits()),
                Err(e) => (error_code(&e, $params), F::from_f64(77.0).to_bits()),
            };
            assert_eq!(actual, expected, stringify!($f));
        }};
    }
    macro_rules! suite {
        ($module:ident, $t:ty, $area:ident, $perimeter:ident, $width:ident, $radius:ident, $centroid:ident, $fr:ident, $critical:ident, $energy:ident, $alternate:ident, $force:ident, $sequent:ident, $loss:ident, $rect:ident, $notch:ident, $broad:ident, $head:ident) => {
            mod $module {
                use super::*;
                type F = $t;
                fn sections() -> [RmFluidchannelSection<F>; 4] {
                    [
                        RmFluidchannelSection { width: 3.0, bottom_width: 0.0, side_slope: 0.0, diameter: 0.0, kind: 0 },
                        RmFluidchannelSection { width: 0.0, bottom_width: 2.0, side_slope: 1.5, diameter: 0.0, kind: 1 },
                        RmFluidchannelSection { width: 0.0, bottom_width: 0.0, side_slope: 0.75, diameter: 0.0, kind: 2 },
                        RmFluidchannelSection { width: 0.0, bottom_width: 0.0, side_slope: 0.0, diameter: 1.2, kind: 3 },
                    ]
                }
                #[test]
                fn core_bits_and_conversion() {
                    let expected = [Section::Rectangular { width: 3.0 }, Section::Trapezoidal { bottom_width: 2.0, side_slope: 1.5 }, Section::Triangular { side_slope: 0.75 }, Section::Circular { diameter: 1.2 }];
                    for (s, core) in sections().iter().zip(expected) {
                        assert_eq!(section_of(s), Ok(core));
                        for depth in [0.5, 1.0] {
                            let p = &["section", "depth", "out"];
                            same! { $area, section::flow_area(core, depth), p, s, depth }
                            same! { $perimeter, section::wetted_perimeter(core, depth), p, s, depth }
                            same! { $width, section::top_width(core, depth), p, s, depth }
                            same! { $radius, section::hydraulic_radius(core, depth), p, s, depth }
                            same! { $centroid, section::centroid_depth(core, depth), p, s, depth }
                            let p = &["section", "depth", "discharge", "g", "out"];
                            same! { $fr, critical::froude_number(core, depth, 1.0, 9.81), p, s, depth, 1.0, 9.81 }
                            same! { $energy, energy::specific_energy(core, depth, 1.0, 9.81), p, s, depth, 1.0, 9.81 }
                            same! { $alternate, energy::alternate_depth(core, depth, 1.0, 9.81), p, s, depth, 1.0, 9.81 }
                            same! { $force, jump::specific_force(core, depth, 1.0, 9.81), p, s, depth, 1.0, 9.81 }
                            same! { $sequent, jump::sequent_depth(core, depth, 1.0, 9.81), p, s, depth, 1.0, 9.81 }
                            same! { $loss, jump::jump_head_loss(core, depth, 1.0, 9.81), p, s, depth, 1.0, 9.81 }
                            same! { $critical, critical::critical_depth(core, 1.0, 9.81), &["section", "discharge", "g", "out"], s, 1.0, 9.81 }
                        }
                    }
                    same! { $rect, weir::rectangular_weir_discharge(2.0, 0.3, 0.6, 9.81), &["width", "head", "cd", "g", "out"], 2.0, 0.3, 0.6, 9.81 }
                    same! { $broad, weir::broad_crested_weir_discharge(2.0, 0.3, 0.6, 9.81), &["width", "head", "cd", "g", "out"], 2.0, 0.3, 0.6, 9.81 }
                    same! { $notch, weir::v_notch_weir_discharge(1.5, 0.3, 0.6, 9.81), &["angle", "head", "cd", "g", "out"], 1.5, 0.3, 0.6, 9.81 }
                    same! { $head, weir::rectangular_weir_head(2.0, 0.5, 0.6, 9.81), &["width", "discharge", "cd", "g", "out"], 2.0, 0.5, 0.6, 9.81 }
                }
                #[test]
                fn failures_preserve_output_and_pointer_precedence() {
                    let [r, z, v, c] = sections();
                    for s in [RmFluidchannelSection { kind: 4, ..r }, RmFluidchannelSection { kind: -1, ..r }, RmFluidchannelSection { width: 0.0, ..r }, RmFluidchannelSection { bottom_width: 0.0, ..z }, RmFluidchannelSection { side_slope: -1.0, ..z }, RmFluidchannelSection { side_slope: 0.0, ..v }, RmFluidchannelSection { diameter: 0.0, ..c }] {
                        assert_eq!(call!($area, &s, 1.0), (257, 77.0.to_bits()));
                    }
                    assert_eq!(call!($area, &c, 1.5), (513, 77.0.to_bits()));
                    assert_eq!(call!($area, &r, -1.0), (513, 77.0.to_bits()));
                    assert_eq!(call!($fr, &r, 1.0, -1.0, 9.81), (769, 77.0.to_bits()));
                    assert_eq!(call!($fr, &r, 1.0, 1.0, 0.0), (1025, 77.0.to_bits()));
                    assert_eq!(call!($notch, 4.0, 0.3, 0.6, 9.81), (257, 77.0.to_bits()));
                    assert_eq!(call!($notch, 1.5, 0.3, 0.0, 9.81), (769, 77.0.to_bits()));
                    assert_eq!(call!($area, core::ptr::null(), 1.0), (261, 77.0.to_bits()));
                    for (s, expected) in [(core::ptr::from_ref(&r), 773), (core::ptr::null(), 261), (core::ptr::from_ref(&RmFluidchannelSection { kind: 4, ..r }), 773)] {
                        // SAFETY: live input or null; null output must be rejected before dereferencing.
                        assert_eq!(unsafe { $area(s, 1.0, core::ptr::null_mut()) }, expected);
                    }
                    // SAFETY: null output must be rejected without dereferencing.
                    assert_eq!(unsafe { $rect(2.0, 0.3, 0.6, 9.81, core::ptr::null_mut()) }, 1285);
                }
            }
        };
    }
    suite! { double, f64, rm_fluidchannel_flow_area, rm_fluidchannel_wetted_perimeter, rm_fluidchannel_top_width, rm_fluidchannel_hydraulic_radius, rm_fluidchannel_centroid_depth, rm_fluidchannel_froude_number, rm_fluidchannel_critical_depth, rm_fluidchannel_specific_energy, rm_fluidchannel_alternate_depth, rm_fluidchannel_specific_force, rm_fluidchannel_sequent_depth, rm_fluidchannel_jump_head_loss, rm_fluidchannel_rectangular_weir_discharge, rm_fluidchannel_v_notch_weir_discharge, rm_fluidchannel_broad_crested_weir_discharge, rm_fluidchannel_rectangular_weir_head }
    suite! { single, f32, rm_fluidchannel_flow_area_f32, rm_fluidchannel_wetted_perimeter_f32, rm_fluidchannel_top_width_f32, rm_fluidchannel_hydraulic_radius_f32, rm_fluidchannel_centroid_depth_f32, rm_fluidchannel_froude_number_f32, rm_fluidchannel_critical_depth_f32, rm_fluidchannel_specific_energy_f32, rm_fluidchannel_alternate_depth_f32, rm_fluidchannel_specific_force_f32, rm_fluidchannel_sequent_depth_f32, rm_fluidchannel_jump_head_loss_f32, rm_fluidchannel_rectangular_weir_discharge_f32, rm_fluidchannel_v_notch_weir_discharge_f32, rm_fluidchannel_broad_crested_weir_discharge_f32, rm_fluidchannel_rectangular_weir_head_f32 }
    #[test]
    fn codes_metadata_layout_and_examples() {
        assert_eq!(error_code(&Error::OutOfRange { name: "dx", reason: "r" }, &["section", "dx"]), 514);
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &[]), 4);
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 3);
        assert_eq!(error_code(&Error::InvalidInput { name: "none", reason: "r" }, &[]), 1);
        assert_eq!(rm_fluidchannel_error_kind(773), 5);
        for (code, name) in (0..).zip(["ok", "invalid_input", "out_of_range", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"]).chain([(773, "null_pointer"), (99, "unknown")]) {
            // SAFETY: each name is a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_fluidchannel_error_kind_name(code)) }.to_bytes(), name.as_bytes());
        }
        // SAFETY: version is a static NUL-terminated array.
        assert_eq!(unsafe { CStr::from_ptr(rm_fluidchannel_version()) }.to_bytes(), ricemath_fluid_channel::VERSION.as_bytes());
        assert_eq!(RM_FLUIDCHANNEL_MANNING_MAX_DISCHARGE_DEPTH_RATIO.to_bits(), ricemath_fluid_channel::MANNING_MAX_DISCHARGE_DEPTH_RATIO.to_bits());
        assert_eq!(RM_FLUIDCHANNEL_CHEZY_MAX_DISCHARGE_DEPTH_RATIO.to_bits(), ricemath_fluid_channel::CHEZY_MAX_DISCHARGE_DEPTH_RATIO.to_bits());
        macro_rules! layout {
            ($t:ty, $size:expr, $b:expr, $s:expr, $d:expr, $k:expr) => {
                assert_eq!(core::mem::size_of::<RmFluidchannelSection<$t>>(), $size);
                assert_eq!(core::mem::offset_of!(RmFluidchannelSection<$t>, bottom_width), $b);
                assert_eq!(core::mem::offset_of!(RmFluidchannelSection<$t>, side_slope), $s);
                assert_eq!(core::mem::offset_of!(RmFluidchannelSection<$t>, diameter), $d);
                assert_eq!(core::mem::offset_of!(RmFluidchannelSection<$t>, kind), $k);
            };
        }
        layout! { f64, 40, 8, 16, 24, 32 }
        layout! { f32, 20, 4, 8, 12, 16 }
        let s = RmFluidchannelSection { width: 2.0, bottom_width: 2.0, side_slope: 1.5, diameter: 0.0, kind: 1 };
        type F = f64;
        assert_eq!(call!(rm_fluidchannel_flow_area, &s, 1.0), (0, 3.5_f64.to_bits()));
        let s = RmFluidchannelSection { kind: 0, ..s };
        let (code, bits) = call!(rm_fluidchannel_critical_depth, &s, 8.0, 8.0);
        assert_eq!(code, 0);
        assert!(Float::abs(f64::from_bits(bits) - 1.259_921_049_894_873) < 1e-14);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_is_a_code() {
        assert_eq!(finish(&[], || { core::panic::panic_any(()) }), 6);
    }
}
