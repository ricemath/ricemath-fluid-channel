//! Stateless C boundary for section geometry, critical flow, energy, jumps and weirs.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_fluid_channel::{Error, Float, Section, critical, energy, jump, section, weir};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    // The core functions return errors and do not panic; a static library is the last Rust
    // artifact of a firmware image, so it must hold the handler; firmware links one Rust
    // static library only.
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_FLUIDCHANNEL_OK: i32 = 0;
/// Invalid input (`Error::InvalidInput`).
pub const RM_FLUIDCHANNEL_INVALID_INPUT: i32 = 1;
/// Input outside the method's range (`Error::OutOfRange`).
pub const RM_FLUIDCHANNEL_OUT_OF_RANGE: i32 = 2;
/// No finite value (`Error::NoValue`).
pub const RM_FLUIDCHANNEL_NO_VALUE: i32 = 3;
/// Solver did not converge (`Error::NoConvergence`).
pub const RM_FLUIDCHANNEL_NO_CONVERGENCE: i32 = 4;
/// Null caller pointer.
pub const RM_FLUIDCHANNEL_NULL_POINTER: i32 = 5;
/// A caught Rust panic.
pub const RM_FLUIDCHANNEL_PANIC: i32 = 6;
/// An error variant unknown to this version.
pub const RM_FLUIDCHANNEL_UNKNOWN_ERROR: i32 = 7;
/// Rectangular section.
pub const RM_FLUIDCHANNEL_SECTION_RECTANGULAR: i32 = 0;
/// Symmetric trapezoidal section.
pub const RM_FLUIDCHANNEL_SECTION_TRAPEZOIDAL: i32 = 1;
/// Triangular section.
pub const RM_FLUIDCHANNEL_SECTION_TRIANGULAR: i32 = 2;
/// Circular section.
pub const RM_FLUIDCHANNEL_SECTION_CIRCULAR: i32 = 3;
/// Circular depth/diameter ratio at maximum Manning discharge.
pub const RM_FLUIDCHANNEL_MANNING_MAX_DISCHARGE_DEPTH_RATIO: f64 = 0.938_181_216_160_607_1;
/// Circular depth/diameter ratio at maximum Chezy discharge.
pub const RM_FLUIDCHANNEL_CHEZY_MAX_DISCHARGE_DEPTH_RATIO: f64 = 0.949_713_845_237_237_9;

/// Plain section; only the fields selected by `kind` are used.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidchannelSection<T> {
    /// Rectangular width, in length units.
    pub width: T,
    /// Trapezoidal bottom width, in length units.
    pub bottom_width: T,
    /// Trapezoidal or triangular side slope, horizontal/vertical.
    pub side_slope: T,
    /// Circular diameter, in length units.
    pub diameter: T,
    /// One of the `RM_FLUIDCHANNEL_SECTION_*` codes.
    pub kind: i32,
}

/// Convert a plain section without validating its dimensions.
/// # Errors
/// Returns `Error::InvalidInput` for an unknown section kind.
pub fn section_of<T: Float>(s: &RmFluidchannelSection<T>) -> Result<Section<T>, Error> {
    match s.kind {
        RM_FLUIDCHANNEL_SECTION_RECTANGULAR => Ok(Section::Rectangular { width: s.width }),
        RM_FLUIDCHANNEL_SECTION_TRAPEZOIDAL => Ok(Section::Trapezoidal {
            bottom_width: s.bottom_width,
            side_slope: s.side_slope,
        }),
        RM_FLUIDCHANNEL_SECTION_TRIANGULAR => Ok(Section::Triangular {
            side_slope: s.side_slope,
        }),
        RM_FLUIDCHANNEL_SECTION_CIRCULAR => Ok(Section::Circular {
            diameter: s.diameter,
        }),
        _ => Err(Error::InvalidInput {
            name: "kind",
            reason: "must be 0 to 3 (an RM_FLUIDCHANNEL_SECTION_* code)",
        }),
    }
}
fn fields(parameter: &str) -> &'static [&'static str] {
    match parameter {
        "section" => &["width", "bottom_width", "side_slope", "diameter", "kind"],
        _ => &[],
    }
}
fn code(kind: i32, name: &str, params: &[&str]) -> i32 {
    (1..)
        .zip(params)
        .find(|(_, p)| **p == name || fields(p).contains(&name))
        .map_or(kind, |(position, _)| kind + 256 * position)
}
/// Encode an error kind and, when applicable, its first matching C parameter position.
#[must_use]
pub fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => code(RM_FLUIDCHANNEL_INVALID_INPUT, name, params),
        Error::OutOfRange { name, .. } => code(RM_FLUIDCHANNEL_OUT_OF_RANGE, name, params),
        Error::NoValue { .. } => RM_FLUIDCHANNEL_NO_VALUE,
        Error::NoConvergence { .. } => RM_FLUIDCHANNEL_NO_CONVERGENCE,
        _ => RM_FLUIDCHANNEL_UNKNOWN_ERROR,
    }
}
enum Fail {
    Null(&'static str),
    Core(Error),
}
impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
fn not_null<T>(name: &'static str, pointer: *const T) -> Result<(), Fail> {
    if pointer.is_null() {
        Err(Fail::Null(name))
    } else {
        Ok(())
    }
}
fn finish(params: &[&str], body: impl FnOnce() -> Result<(), Fail>) -> i32 {
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(body)) {
        Ok(result) => result,
        Err(_) => return RM_FLUIDCHANNEL_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = body();
    match result {
        Ok(()) => RM_FLUIDCHANNEL_OK,
        Err(Fail::Null(name)) => code(RM_FLUIDCHANNEL_NULL_POINTER, name, params),
        Err(Fail::Core(e)) => error_code(&e, params),
    }
}
macro_rules! section {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        section! { @one $doc, $f, f64, $module::$core, $($arg),+ }
        section! { @one $doc, $f32, f32, $module::$core, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for one value, with writable `out`.
        /// Input and output storage must not be concurrently mutated during this call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(section: *const RmFluidchannelSection<$t>, $($arg: $t,)+ out: *mut $t) -> i32 {
            finish(&["section", $(stringify!($arg),)+ "out"], || {
                not_null("section", section)?;
                not_null("out", out)?;
                // SAFETY: caller guarantees readable aligned storage; null was checked first.
                let s = unsafe { section.read() };
                let value = $module::$core(section_of(&s)?, $($arg),+)?;
                // SAFETY: caller guarantees writable aligned storage; null was checked first.
                unsafe { out.write(value) };
                Ok(())
            })
        }
    };
}
macro_rules! numbers {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        numbers! { @one $doc, $f, f64, $module::$core, $($arg),+ }
        numbers! { @one $doc, $f32, f32, $module::$core, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull `out` must be aligned, writable for one value and exclusively accessible.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $t,)+ out: *mut $t) -> i32 {
            finish(&[$(stringify!($arg),)+ "out"], || {
                not_null("out", out)?;
                let value = $module::$core($($arg),+)?;
                // SAFETY: caller guarantees writable aligned storage; null was checked first.
                unsafe { out.write(value) };
                Ok(())
            })
        }
    };
}
section! { "Flow area in squared length units.", rm_fluidchannel_flow_area, rm_fluidchannel_flow_area_f32, section::flow_area, depth }
section! { "Wetted perimeter in length units.", rm_fluidchannel_wetted_perimeter, rm_fluidchannel_wetted_perimeter_f32, section::wetted_perimeter, depth }
section! { "Top width in length units.", rm_fluidchannel_top_width, rm_fluidchannel_top_width_f32, section::top_width, depth }
section! { "Hydraulic radius in length units.", rm_fluidchannel_hydraulic_radius, rm_fluidchannel_hydraulic_radius_f32, section::hydraulic_radius, depth }
section! { "Centroid depth in length units.", rm_fluidchannel_centroid_depth, rm_fluidchannel_centroid_depth_f32, section::centroid_depth, depth }
section! { "Dimensionless Froude number.", rm_fluidchannel_froude_number, rm_fluidchannel_froude_number_f32, critical::froude_number, depth, discharge, g }
section! { "Critical depth in length units.", rm_fluidchannel_critical_depth, rm_fluidchannel_critical_depth_f32, critical::critical_depth, discharge, g }
section! { "Specific energy in length units.", rm_fluidchannel_specific_energy, rm_fluidchannel_specific_energy_f32, energy::specific_energy, depth, discharge, g }
section! { "Alternate depth in length units.", rm_fluidchannel_alternate_depth, rm_fluidchannel_alternate_depth_f32, energy::alternate_depth, depth, discharge, g }
section! { "Specific force in cubed length units.", rm_fluidchannel_specific_force, rm_fluidchannel_specific_force_f32, jump::specific_force, depth, discharge, g }
section! { "Sequent depth in length units.", rm_fluidchannel_sequent_depth, rm_fluidchannel_sequent_depth_f32, jump::sequent_depth, depth, discharge, g }
section! { "Jump head loss in length units.", rm_fluidchannel_jump_head_loss, rm_fluidchannel_jump_head_loss_f32, jump::jump_head_loss, depth, discharge, g }
numbers! { "Rectangular weir discharge in cubed length units per time.", rm_fluidchannel_rectangular_weir_discharge, rm_fluidchannel_rectangular_weir_discharge_f32, weir::rectangular_weir_discharge, width, head, cd, g }
numbers! { "V-notch weir discharge in cubed length units per time; angle in radians.", rm_fluidchannel_v_notch_weir_discharge, rm_fluidchannel_v_notch_weir_discharge_f32, weir::v_notch_weir_discharge, angle, head, cd, g }
numbers! { "Broad-crested weir discharge in cubed length units per time.", rm_fluidchannel_broad_crested_weir_discharge, rm_fluidchannel_broad_crested_weir_discharge_f32, weir::broad_crested_weir_discharge, width, head, cd, g }
numbers! { "Rectangular weir head in length units.", rm_fluidchannel_rectangular_weir_head, rm_fluidchannel_rectangular_weir_head_f32, weir::rectangular_weir_head, width, discharge, cd, g }

/// Return the low-byte error kind from a full result code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidchannel_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static NUL-terminated name of the kind of a full result code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidchannel_error_kind_name(code: i32) -> *const c_char {
    match rm_fluidchannel_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"out_of_range",
        3 => c"no_value",
        4 => c"no_convergence",
        5 => c"null_pointer",
        6 => c"panic",
        7 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the core library's static NUL-terminated version string.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidchannel_version() -> *const c_char {
    static VERSION: [u8; ricemath_fluid_channel::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_fluid_channel::VERSION.len() + 1];
        let mut input = ricemath_fluid_channel::VERSION.as_bytes();
        let mut output = bytes.as_mut_slice();
        while let (Some((v, rest)), Some((slot, remaining))) =
            (input.split_first(), output.split_first_mut())
        {
            *slot = *v;
            input = rest;
            output = remaining;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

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
            let result: Result<F, Error> = $expected;
            let expected = match result {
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
                        assert_eq!(call!($area, &s, 1.0), (257, F::from_f64(77.0).to_bits()));
                    }
                    assert_eq!(call!($area, &c, 1.5), (513, F::from_f64(77.0).to_bits()));
                    assert_eq!(call!($area, &r, -1.0), (513, F::from_f64(77.0).to_bits()));
                    assert_eq!(call!($fr, &r, 1.0, -1.0, 9.81), (769, F::from_f64(77.0).to_bits()));
                    assert_eq!(call!($fr, &r, 1.0, 1.0, 0.0), (1025, F::from_f64(77.0).to_bits()));
                    assert_eq!(call!($notch, 4.0, 0.3, 0.6, 9.81), (257, F::from_f64(77.0).to_bits()));
                    assert_eq!(call!($notch, 1.5, 0.3, 0.0, 9.81), (769, F::from_f64(77.0).to_bits()));
                    assert_eq!(call!($area, core::ptr::null(), 1.0), (261, F::from_f64(77.0).to_bits()));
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
        assert_eq!(
            error_code(
                &Error::OutOfRange {
                    name: "dx",
                    reason: "r"
                },
                &["section", "dx"]
            ),
            514
        );
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &[]), 4);
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 3);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "none",
                    reason: "r"
                },
                &[]
            ),
            1
        );
        assert_eq!(rm_fluidchannel_error_kind(773), 5);
        for (code, name) in (0..)
            .zip([
                "ok",
                "invalid_input",
                "out_of_range",
                "no_value",
                "no_convergence",
                "null_pointer",
                "panic",
                "unknown_error",
            ])
            .chain([(773, "null_pointer"), (99, "unknown")])
        {
            // SAFETY: each name is a static NUL-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_fluidchannel_error_kind_name(code)) }.to_bytes(),
                name.as_bytes()
            );
        }
        // SAFETY: version is a static NUL-terminated array.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_fluidchannel_version()) }.to_bytes(),
            ricemath_fluid_channel::VERSION.as_bytes()
        );
        assert_eq!(
            RM_FLUIDCHANNEL_MANNING_MAX_DISCHARGE_DEPTH_RATIO.to_bits(),
            ricemath_fluid_channel::MANNING_MAX_DISCHARGE_DEPTH_RATIO.to_bits()
        );
        assert_eq!(
            RM_FLUIDCHANNEL_CHEZY_MAX_DISCHARGE_DEPTH_RATIO.to_bits(),
            ricemath_fluid_channel::CHEZY_MAX_DISCHARGE_DEPTH_RATIO.to_bits()
        );
        macro_rules! layout {
            ($t:ty, $size:expr, $b:expr, $s:expr, $d:expr, $k:expr) => {
                assert_eq!(core::mem::size_of::<RmFluidchannelSection<$t>>(), $size);
                assert_eq!(
                    core::mem::offset_of!(RmFluidchannelSection<$t>, bottom_width),
                    $b
                );
                assert_eq!(
                    core::mem::offset_of!(RmFluidchannelSection<$t>, side_slope),
                    $s
                );
                assert_eq!(
                    core::mem::offset_of!(RmFluidchannelSection<$t>, diameter),
                    $d
                );
                assert_eq!(core::mem::offset_of!(RmFluidchannelSection<$t>, kind), $k);
            };
        }
        layout! { f64, 40, 8, 16, 24, 32 }
        layout! { f32, 20, 4, 8, 12, 16 }
        let s = RmFluidchannelSection {
            width: 2.0,
            bottom_width: 2.0,
            side_slope: 1.5,
            diameter: 0.0,
            kind: 1,
        };
        type F = f64;
        assert_eq!(
            call!(rm_fluidchannel_flow_area, &s, 1.0),
            (0, 3.5_f64.to_bits())
        );
        let s = RmFluidchannelSection { kind: 0, ..s };
        let (code, bits) = call!(rm_fluidchannel_critical_depth, &s, 8.0, 8.0);
        assert_eq!(code, 0);
        assert!(Float::abs(f64::from_bits(bits) - 1.259_921_049_894_873) < 1e-14);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_is_a_code() {
        assert_eq!(
            finish(&[], || {
                let _ = 1 / core::hint::black_box(0);
                Ok(())
            }),
            6
        );
    }
}
