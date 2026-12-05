//! Stateless C boundary for open-channel hydraulics.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, Float, Section, critical, culvert, energy, gvf, jump, normal, section,
    step, uniform, weir,
};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    // The core functions return errors and do not panic; a static library is the last Rust
    // artifact of a firmware image, so it must hold the handler; firmware links one Rust static library only.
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
/// Circular culvert barrel; reads `diameter`.
pub const RM_FLUIDCHANNEL_BARREL_CIRCULAR: i32 = 0;
/// Box culvert barrel; reads `span` and `rise`.
pub const RM_FLUIDCHANNEL_BARREL_BOX: i32 = 1;
/// Common inputs of the step methods, in core argument order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidchannelReach<T> {
    /// Discharge, in volume/time units.
    pub discharge: T,
    /// Manning roughness coefficient.
    pub n: T,
    /// Dimensionless bed slope.
    pub slope: T,
    /// Manning unit factor (1 SI, 1.486 US customary).
    pub k: T,
    /// Gravitational acceleration, in length/time squared.
    pub g: T,
}
/// Plain full-barrel culvert; only dimensions selected by `barrel` are used.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidchannelCulvert<T> {
    /// Circular diameter, in length units.
    pub diameter: T,
    /// Box span, in length units.
    pub span: T,
    /// Box rise, in length units.
    pub rise: T,
    /// Barrel length, in length units.
    pub length: T,
    /// Manning roughness coefficient.
    pub n: T,
    /// Dimensionless entrance loss coefficient.
    pub entrance_loss: T,
    /// One of the `RM_FLUIDCHANNEL_BARREL_*` codes.
    pub barrel: i32,
}
/// Convert a plain culvert without validating its dimensions.
/// # Errors
/// Returns `Error::InvalidInput` for an unknown barrel code.
pub fn culvert_of<T: Float>(c: &RmFluidchannelCulvert<T>) -> Result<Culvert<T>, Error> {
    let barrel = match c.barrel {
        RM_FLUIDCHANNEL_BARREL_CIRCULAR => Barrel::Circular {
            diameter: c.diameter,
        },
        RM_FLUIDCHANNEL_BARREL_BOX => Barrel::Box {
            span: c.span,
            rise: c.rise,
        },
        _ => {
            return Err(Error::InvalidInput {
                name: "barrel",
                reason: "must be 0 (circular) or 1 (box)",
            });
        }
    };
    Ok(Culvert {
        barrel,
        length: c.length,
        n: c.n,
        entrance_loss: c.entrance_loss,
    })
}
/// Convert a plain section without validating its dimensions.
/// # Errors
/// Returns `Error::InvalidInput` for an unknown section kind.
pub fn section_of<T: Float>(s: &RmFluidchannelSection<T>) -> Result<Section<T>, Error> {
    match s.kind {
        0 => Ok(Section::Rectangular { width: s.width }),
        1 => Ok(Section::Trapezoidal {
            bottom_width: s.bottom_width,
            side_slope: s.side_slope,
        }),
        2 => Ok(Section::Triangular {
            side_slope: s.side_slope,
        }),
        3 => Ok(Section::Circular {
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
        "depths_len" => &["depths"],
        "reach" => &["discharge", "n", "slope", "k", "g"],
        "culvert" => &[
            "diameter",
            "span",
            "rise",
            "length",
            "n",
            "entrance_loss",
            "barrel",
        ],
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
    (!pointer.is_null()).then_some(()).ok_or(Fail::Null(name))
}
/// Bit of `set`: `expected` is valid.
pub const RM_FLUIDCHANNEL_DETAIL_EXPECTED: u32 = 1;
/// Bit of `set`: `found` is valid.
pub const RM_FLUIDCHANNEL_DETAIL_FOUND: u32 = 2;
/// Bit of `set`: `index` is valid.
pub const RM_FLUIDCHANNEL_DETAIL_INDEX: u32 = 4;
/// Bit of `set`: `expected_value` is valid.
pub const RM_FLUIDCHANNEL_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit of `set`: `found_value` is valid.
pub const RM_FLUIDCHANNEL_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error detail; the layout is shared by all ricemath libraries.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidchannelErrorDetail {
    /// The full result code, as returned by the function.
    pub code: i32,
    /// Bits `RM_FLUIDCHANNEL_DETAIL_*`; a number is valid only if its bit is set, else it is 0.
    pub set: u32,
    /// Expected count or size (valid with the `EXPECTED` bit).
    pub expected: u64,
    /// Found count or size (valid with the `FOUND` bit).
    pub found: u64,
    /// Index of the bad element (valid with the `INDEX` bit).
    pub index: u64,
    /// Expected value (valid with the `EXPECTED_VALUE` bit).
    pub expected_value: f64,
    /// Found value (valid with the `FOUND_VALUE` bit).
    pub found_value: f64,
    /// Core name of the bad field, UTF-8, ended and filled with 0.
    pub field: [c_char; 32],
    /// Reason, UTF-8, ended and filled with 0.
    pub reason: [c_char; 128],
}
/// A failure: code, core field name and reason. Small, so it can be a `Result` error.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
/// Build the fault of a core error; the code is `error_code(e, inputs)`.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } | Error::OutOfRange { name, reason } => {
            (*name, *reason)
        }
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
fn copy_text<const N: usize>(text: &str, dest: &mut [c_char; N]) {
    let mut end = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    for (slot, byte) in dest.iter_mut().zip(text.as_bytes().iter().take(end)) {
        *slot = c_char::from_ne_bytes([*byte]);
    }
}
impl Fault {
    /// Make the detail struct: numbers 0, texts cut at a character boundary.
    #[must_use]
    pub fn detail(&self) -> RmFluidchannelErrorDetail {
        let mut d = RmFluidchannelErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn run(params: &[&str], body: impl FnOnce() -> Result<(), Fail>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(body)) else {
        return Err(Fault {
            code: RM_FLUIDCHANNEL_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = body();
    result.map_err(|fail| match fail {
        Fail::Null(name) => Fault {
            code: code(RM_FLUIDCHANNEL_NULL_POINTER, name, params),
            field: name,
            reason: "the pointer is null",
        },
        Fail::Core(e) => fault_of(&e, params),
    })
}
fn finish(result: Result<(), Fault>, detail: *mut RmFluidchannelErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: RM_FLUIDCHANNEL_OK,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: caller guarantees `detail` is null or aligned and valid for one write; it is never read.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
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
        /// `detail` is null, or aligned and valid for a write of one struct, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(section: *const RmFluidchannelSection<$t>, $($arg: $t,)+ out: *mut $t, detail: *mut RmFluidchannelErrorDetail) -> i32 {
            finish(run(&["section", $(stringify!($arg),)+ "out"], || {
                not_null("section", section)?;
                not_null("out", out)?;
                // SAFETY: caller guarantees readable aligned storage; null was checked first.
                let s = unsafe { &*section };
                let value = $module::$core(section_of(s)?, $($arg),+)?;
                // SAFETY: caller guarantees writable aligned storage; null was checked first.
                unsafe { out.write(value) };
                Ok(())
            }), detail)
        }
    };
}
macro_rules! classification {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        classification! { @one $doc, $f, f64, $module::$core, $($arg),+ }
        classification! { @one $doc, $f32, f32, $module::$core, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for one value, with writable `out`.
        /// Input and output storage must not be concurrently mutated during this call.
        /// `detail` is null, or aligned and valid for a write of one struct, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(section: *const RmFluidchannelSection<$t>, $($arg: $t,)+ out: *mut i32, detail: *mut RmFluidchannelErrorDetail) -> i32 {
            finish(run(&["section", $(stringify!($arg),)+ "out"], || {
                not_null("section", section)?;
                not_null("out", out)?;
                // SAFETY: caller guarantees readable aligned storage; null was checked first.
                let s = unsafe { &*section };
                let value = $module::$core(section_of(s)?, $($arg),+)?;
                // SAFETY: caller guarantees writable aligned storage; null was checked first.
                unsafe { out.write(profile_code(value)?) };
                Ok(())
            }), detail)
        }
    };
}
// Stable C profile codes; zero is never returned on success.
fn profile_code(profile: gvf::Profile) -> Result<i32, Error> {
    use gvf::Profile::{A2, A3, C1, C3, H2, H3, M1, M2, M3, S1, S2, S3};
    [M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3]
        .into_iter()
        .zip(1..)
        .find(|(p, _)| *p == profile)
        .map(|(_, code)| code)
        .ok_or(Error::NoValue {
            reason: "profile class has no C code",
        })
}
macro_rules! profile {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $depth:ident) => {
        profile! { @one $doc, $f, f64, $module::$core, $depth }
        profile! { @one $doc, $f32, f32, $module::$core, $depth }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $depth:ident) => {
        #[doc = $doc]
        /// # Safety
        /// Struct pointers are aligned and readable for one value; stations and out are
        /// aligned, disjoint buffers valid for their lengths, with exclusive writable out.
        /// All pointers are required even for zero lengths. Inputs cannot be mutated during the call.
        /// detail is null or valid for one disjoint write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            section: *const RmFluidchannelSection<$t>,
            reach: *const RmFluidchannelReach<$t>,
            $depth: $t,
            stations: *const $t,
            stations_len: usize,
            depths_len: usize,
            out: *mut $t,
            detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            finish(
                run(
                    &[
                        "section",
                        "reach",
                        stringify!($depth),
                        "stations",
                        "stations_len",
                        "depths_len",
                        "out",
                    ],
                    || {
                        not_null("section", section)?;
                        not_null("reach", reach)?;
                        not_null("stations", stations)?;
                        not_null("out", out)?;
                        for (name, len) in
                            [("stations_len", stations_len), ("depths_len", depths_len)]
                        {
                            if isize::try_from(len.saturating_mul(core::mem::size_of::<$t>()))
                                .is_err()
                            {
                                return Err(Error::InvalidInput {
                                    name,
                                    reason: "slice byte length exceeds isize::MAX",
                                }
                                .into());
                            }
                        }
                        // SAFETY: caller supplies readable aligned storage; null was checked.
                        let s = unsafe { &*section };
                        // SAFETY: caller supplies readable aligned storage; null was checked.
                        let r = unsafe { &*reach };
                        let section = section_of(s)?;
                        // SAFETY: caller guarantees a valid input buffer; null and byte length were checked.
                        let xs = unsafe { core::slice::from_raw_parts(stations, stations_len) };
                        // SAFETY: caller guarantees a disjoint writable buffer; null and byte length were checked.
                        let depths = unsafe { core::slice::from_raw_parts_mut(out, depths_len) };
                        let reach = step::Reach {
                            discharge: r.discharge,
                            n: r.n,
                            slope: r.slope,
                            k: r.k,
                            g: r.g,
                        };
                        $module::$core(section, reach, $depth, xs, depths)?;
                        Ok(())
                    },
                ),
                detail,
            )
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
        /// `detail` is null, or aligned and valid for a write of one struct, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $t,)+ out: *mut $t, detail: *mut RmFluidchannelErrorDetail) -> i32 {
            finish(run(&[$(stringify!($arg),)+ "out"], || {
                not_null("out", out)?;
                let value = $module::$core($($arg),+)?;
                // SAFETY: caller guarantees writable aligned storage; null was checked first.
                unsafe { out.write(value) };
                Ok(())
            }), detail)
        }
    };
}
macro_rules! culvert {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        culvert! { @one $doc, $f, f64, $module::$core, $($arg),+ }
        culvert! { @one $doc, $f32, f32, $module::$core, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for one value, with writable `out`.
        /// Input and output storage must not be concurrently mutated during this call.
        /// `detail` is null, or aligned and valid for one write, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(culvert: *const RmFluidchannelCulvert<$t>, $($arg: $t,)+ out: *mut $t, detail: *mut RmFluidchannelErrorDetail) -> i32 {
            finish(run(&["culvert", $(stringify!($arg),)+ "out"], || {
                not_null("culvert", culvert)?;
                not_null("out", out)?;
                // SAFETY: caller guarantees readable aligned storage; null was checked first.
                let c = unsafe { &*culvert };
                let value = $module::$core(culvert_of(c)?, $($arg),+)?;
                // SAFETY: caller guarantees writable aligned storage; null was checked first.
                unsafe { out.write(value) };
                Ok(())
            }), detail)
        }
    };
}
macro_rules! reach {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $a:ident, $b:ident) => {
        reach! { @one $doc, $f, f64, $module::$core, $a, $b }
        reach! { @one $doc, $f32, f32, $module::$core, $a, $b }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $a:ident, $b:ident) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for one value, with writable `out`.
        /// Input and output storage must not be concurrently mutated during this call.
        /// `detail` is null, or aligned and valid for one write, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            section: *const RmFluidchannelSection<$t>,
            reach: *const RmFluidchannelReach<$t>,
            $a: $t,
            $b: $t,
            out: *mut $t,
            detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            finish(
                run(
                    &["section", "reach", stringify!($a), stringify!($b), "out"],
                    || {
                        not_null("section", section)?;
                        not_null("reach", reach)?;
                        not_null("out", out)?;
                        // SAFETY: caller guarantees readable aligned storage; null was checked first.
                        let s = unsafe { &*section };
                        // SAFETY: caller guarantees readable aligned storage; null was checked first.
                        let r = unsafe { &*reach };
                        let value = $module::$core(
                            section_of(s)?,
                            r.discharge,
                            r.n,
                            r.slope,
                            r.k,
                            r.g,
                            $a,
                            $b,
                        )?;
                        // SAFETY: caller guarantees writable aligned storage; null was checked first.
                        unsafe { out.write(value) };
                        Ok(())
                    },
                ),
                detail,
            )
        }
    };
}
macro_rules! reach_steps {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $a:ident, $b:ident, $steps:ident) => {
        reach_steps! { @one $doc, $f, f64, $module::$core, $a, $b, $steps }
        reach_steps! { @one $doc, $f32, f32, $module::$core, $a, $b, $steps }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $a:ident, $b:ident, $steps:ident) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for one value, with writable `out`.
        /// Input and output storage must not be concurrently mutated during this call.
        /// `detail` is null, or aligned and valid for one write, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            section: *const RmFluidchannelSection<$t>,
            reach: *const RmFluidchannelReach<$t>,
            $a: $t,
            $b: $t,
            $steps: u32,
            out: *mut $t,
            detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            finish(
                run(
                    &[
                        "section",
                        "reach",
                        stringify!($a),
                        stringify!($b),
                        stringify!($steps),
                        "out",
                    ],
                    || {
                        not_null("section", section)?;
                        not_null("reach", reach)?;
                        not_null("out", out)?;
                        // SAFETY: caller guarantees readable aligned storage; null was checked first.
                        let s = unsafe { &*section };
                        // SAFETY: caller guarantees readable aligned storage; null was checked first.
                        let r = unsafe { &*reach };
                        let value = $module::$core(
                            section_of(s)?,
                            r.discharge,
                            r.n,
                            r.slope,
                            r.k,
                            r.g,
                            [$a, $b],
                            $steps,
                        )?;
                        // SAFETY: caller guarantees writable aligned storage; null was checked first.
                        unsafe { out.write(value) };
                        Ok(())
                    },
                ),
                detail,
            )
        }
    };
}
<<<<<<< HEAD
section! { "C export of `manning_roughness`.", rm_fluidchannel_manning_roughness, rm_fluidchannel_manning_roughness_f32, uniform::manning_roughness, depth, discharge, slope, k }
section! { "C export of `chezy_coefficient`.", rm_fluidchannel_chezy_coefficient, rm_fluidchannel_chezy_coefficient_f32, uniform::chezy_coefficient, depth, discharge, slope }
section! { "C export of `mean_boundary_shear_stress`.", rm_fluidchannel_mean_boundary_shear_stress, rm_fluidchannel_mean_boundary_shear_stress_f32, uniform::mean_boundary_shear_stress, depth, slope, density, g }
numbers! { "C export of `trapezoidal_weir_discharge`.", rm_fluidchannel_trapezoidal_weir_discharge, rm_fluidchannel_trapezoidal_weir_discharge_f32, weir::trapezoidal_weir_discharge, width, side_slope, head, cd, g }
numbers! { "C export of `trapezoidal_weir_head`.", rm_fluidchannel_trapezoidal_weir_head, rm_fluidchannel_trapezoidal_weir_head_f32, weir::trapezoidal_weir_head, width, side_slope, discharge, cd, g }
numbers! { "C export of `v_notch_weir_head`.", rm_fluidchannel_v_notch_weir_head, rm_fluidchannel_v_notch_weir_head_f32, weir::v_notch_weir_head, angle, discharge, cd, g }
classification! { "C export of `profile_class`.", rm_fluidchannel_profile_class, rm_fluidchannel_profile_class_f32, gvf::profile_class, depth, discharge, n, slope, k, g }
profile! { "C export of `standard_step_profile`.", rm_fluidchannel_standard_step_profile, rm_fluidchannel_standard_step_profile_f32, step::standard_step_profile, depth }
=======
macro_rules! reach_profile {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $depth:ident) => {
        reach_profile! { @one $doc, $f, f64, $module::$core, $depth }
        reach_profile! { @one $doc, $f32, f32, $module::$core, $depth }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $depth:ident) => {
        #[doc = $doc]
        /// # Safety
        /// All pointers are aligned and valid for their lengths; outputs are exclusive.
        /// Storage must not overlap or be concurrently mutated. Detail may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            section: *const RmFluidchannelSection<$t>,
            reach: *const RmFluidchannelReach<$t>,
            $depth: $t,
            stations: *const $t,
            station_count: u32,
            depths: *mut $t,
            depth_count: u32,
            detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            finish(
                run(
                    &[
                        "section",
                        "reach",
                        stringify!($depth),
                        "stations",
                        "station_count",
                        "depths",
                        "depth_count",
                    ],
                    || {
                        not_null("section", section)?;
                        not_null("reach", reach)?;
                        not_null("stations", stations)?;
                        not_null("depths", depths)?;
                        let count = |n, name| {
                            let n = usize::try_from(n).unwrap_or(usize::MAX);
                            if n > (isize::MAX as usize) / core::mem::size_of::<$t>() {
                                return Err(Error::InvalidInput {
                                    name,
                                    reason: "array is too long",
                                });
                            }
                            Ok(n)
                        };
                        let ns = count(station_count, "stations")?;
                        let nd = count(depth_count, "depths")?;
                        // SAFETY: caller supplies valid aligned storage; nulls and slice sizes were checked.
                        let s = unsafe { &*section };
                        // SAFETY: caller supplies valid aligned storage; null was checked.
                        let r = unsafe { &*reach };
                        // SAFETY: caller supplies readable nonoverlapping storage for ns values.
                        let stations = unsafe { core::slice::from_raw_parts(stations, ns) };
                        // SAFETY: caller supplies exclusive writable storage for nd values.
                        let depths = unsafe { core::slice::from_raw_parts_mut(depths, nd) };
                        $module::$core(
                            section_of(s)?,
                            step::Reach {
                                discharge: r.discharge,
                                n: r.n,
                                slope: r.slope,
                                k: r.k,
                                g: r.g,
                            },
                            $depth,
                            stations,
                            depths,
                        )?;
                        Ok(())
                    },
                ),
                detail,
            )
        }
    };
}
mod profile {
    use super::{Error, Float, Section, gvf};
    pub(super) fn profile_class<T: Float>(
        section: Section<T>,
        depth: T,
        discharge: T,
        n: T,
        slope: T,
        k: T,
        g: T,
    ) -> Result<T, Error> {
        use gvf::Profile::{A2, A3, C1, C3, H2, H3, M1, M2, M3, S1, S2, S3};
        let p = gvf::profile_class(section, depth, discharge, n, slope, k, g)?;
        [M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3]
            .into_iter()
            .zip(0_u32..)
            .find(|(v, _)| *v == p)
            .map(|(_, i)| T::from_f64(f64::from(i)))
            .ok_or(Error::NoValue {
                reason: "unknown profile class",
            })
    }
}
>>>>>>> origin/dev-001
section! { "Manning discharge in volume/time units.", rm_fluidchannel_manning_discharge, rm_fluidchannel_manning_discharge_f32, uniform::manning_discharge, depth, n, slope, k }
section! { "Chezy discharge in volume/time units.", rm_fluidchannel_chezy_discharge, rm_fluidchannel_chezy_discharge_f32, uniform::chezy_discharge, depth, c, slope }
section! { "Dimensionless critical bed slope.", rm_fluidchannel_critical_slope, rm_fluidchannel_critical_slope_f32, uniform::critical_slope, discharge, n, k, g }
section! { "Manning normal depth in length units.", rm_fluidchannel_normal_depth, rm_fluidchannel_normal_depth_f32, normal::normal_depth, discharge, n, slope, k }
section! { "Chezy normal depth in length units.", rm_fluidchannel_chezy_normal_depth, rm_fluidchannel_chezy_normal_depth_f32, normal::chezy_normal_depth, discharge, c, slope }
section! { "Dimensionless Manning friction slope.", rm_fluidchannel_friction_slope, rm_fluidchannel_friction_slope_f32, gvf::friction_slope, depth, discharge, n, k }
section! { "Dimensionless depth gradient along the flow.", rm_fluidchannel_gvf_slope, rm_fluidchannel_gvf_slope_f32, gvf::gvf_slope, depth, discharge, n, slope, k, g }
reach! { "Standard-step depth in length units.", rm_fluidchannel_standard_step_depth, rm_fluidchannel_standard_step_depth_f32, step::standard_step_depth, depth, dx }
reach_steps! { "Direct-step profile length in length units; a circular profile above the diameter returns code 1 alone with detail field depth.", rm_fluidchannel_direct_step_length, rm_fluidchannel_direct_step_length_f32, gvf::direct_step_length, depth_start, depth_end, steps }
culvert! { "Full-barrel culvert head loss in length units.", rm_fluidchannel_culvert_full_flow_loss, rm_fluidchannel_culvert_full_flow_loss_f32, culvert::culvert_full_flow_loss, discharge, k, g }
culvert! { "Full-barrel outlet-control headwater in length units above the inlet invert.", rm_fluidchannel_culvert_outlet_control_headwater, rm_fluidchannel_culvert_outlet_control_headwater_f32, culvert::culvert_outlet_control_headwater, discharge, k, g, outlet_depth, slope }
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
culvert! { "Full-barrel discharge in volume/time units.", rm_fluidchannel_culvert_full_flow_discharge, rm_fluidchannel_culvert_full_flow_discharge_f32, culvert::culvert_full_flow_discharge, loss, k, g }
culvert! { "Outlet-control discharge in volume/time units.", rm_fluidchannel_culvert_outlet_control_discharge, rm_fluidchannel_culvert_outlet_control_discharge_f32, culvert::culvert_outlet_control_discharge, headwater, k, g, outlet_depth, slope }
section! { "Minimum specific energy in length units.", rm_fluidchannel_minimum_specific_energy, rm_fluidchannel_minimum_specific_energy_f32, energy::minimum_specific_energy, discharge, g }
section! { "Discharge at a given depth and energy.", rm_fluidchannel_energy_discharge, rm_fluidchannel_energy_discharge_f32, energy::energy_discharge, depth, energy, g }
section! { "Maximum discharge at a given energy.", rm_fluidchannel_max_discharge_at_energy, rm_fluidchannel_max_discharge_at_energy_f32, energy::max_discharge_at_energy, energy, g }
section! { "Profile class numbered 0 through 11: M1 M2 M3 S1 S2 S3 C1 C3 H2 H3 A2 A3.", rm_fluidchannel_profile_class, rm_fluidchannel_profile_class_f32, profile::profile_class, depth, discharge, n, slope, k, g }
reach_profile! { "Depths at caller stations; partial outputs remain on a step error.", rm_fluidchannel_standard_step_profile, rm_fluidchannel_standard_step_profile_f32, step::standard_step_profile, depth }
section! { "Manning roughness.", rm_fluidchannel_manning_roughness, rm_fluidchannel_manning_roughness_f32, uniform::manning_roughness, depth, discharge, slope, k }
section! { "Chezy coefficient.", rm_fluidchannel_chezy_coefficient, rm_fluidchannel_chezy_coefficient_f32, uniform::chezy_coefficient, depth, discharge, slope }
section! { "Mean boundary shear stress.", rm_fluidchannel_mean_boundary_shear_stress, rm_fluidchannel_mean_boundary_shear_stress_f32, uniform::mean_boundary_shear_stress, depth, slope, density, g }
numbers! { "Trapezoidal weir discharge.", rm_fluidchannel_trapezoidal_weir_discharge, rm_fluidchannel_trapezoidal_weir_discharge_f32, weir::trapezoidal_weir_discharge, width, side_slope, head, cd, g }
numbers! { "Trapezoidal weir head.", rm_fluidchannel_trapezoidal_weir_head, rm_fluidchannel_trapezoidal_weir_head_f32, weir::trapezoidal_weir_head, width, side_slope, discharge, cd, g }
numbers! { "V-notch weir head.", rm_fluidchannel_v_notch_weir_head, rm_fluidchannel_v_notch_weir_head_f32, weir::v_notch_weir_head, angle, discharge, cd, g }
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
        let mut output: &mut [u8] = &mut bytes;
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
            let code = unsafe { $f($($arg,)* &raw mut out, core::ptr::null_mut()) };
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
    macro_rules! d {
        ($f:ident, $code:expr, $field:expr, $reason:expr, $($arg:expr),*) => {{
            let mut out = F::from_f64(77.0);
            let mut d = junk();
            // SAFETY: live locals.
            let code = unsafe { $f($($arg,)* &raw mut out, &raw mut d) };
            assert_eq!((code, out.to_bits()), ($code, F::from_f64(77.0).to_bits()));
            check(&d, $code, $field, $reason);
            assert_eq!(call!($f, $($arg),*).0, $code);
        }};
    }
    macro_rules! suite {
        ($module:ident, $t:ty, $area:ident, $perimeter:ident, $width:ident, $radius:ident, $centroid:ident, $fr:ident, $critical:ident, $energy:ident, $alternate:ident, $force:ident, $sequent:ident, $loss:ident, $rect:ident, $notch:ident, $broad:ident, $head:ident) => {
            mod $module {
                use super::*;
                type F = $t;
                fn sections() -> [RmFluidchannelSection<F>; 4] { [
                        RmFluidchannelSection { width: 3.0, bottom_width: 0.0, side_slope: 0.0, diameter: 0.0, kind: 0 },
                        RmFluidchannelSection { width: 0.0, bottom_width: 2.0, side_slope: 1.5, diameter: 0.0, kind: 1 },
                        RmFluidchannelSection { width: 0.0, bottom_width: 0.0, side_slope: 0.75, diameter: 0.0, kind: 2 },
                        RmFluidchannelSection { width: 0.0, bottom_width: 0.0, side_slope: 0.0, diameter: 1.2, kind: 3 },
                ] }
                #[test]
                fn examples() {
                    let [r, z, ..] = sections();
                    assert_eq!(call!($area, &z, 1.0), (0, F::from_f64(3.5).to_bits()));
                    let s = RmFluidchannelSection { width: 2.0, ..r };
                    let (code, bits) = call!($critical, &s, 8.0, 8.0);
                    assert_eq!(code, 0);
                    let tolerance = if F::MANTISSA_DIGITS == 53 { 1e-14 } else { 1e-6 };
                    assert!(Float::abs(F::from_bits(bits).to_f64() - 1.259_921_049_894_873) < tolerance);
                }
                #[test]
                fn layout() {
                    let unit = core::mem::size_of::<F>();
                    assert_eq!(core::mem::size_of::<RmFluidchannelReach<F>>(), 5 * unit);
                    assert_eq!([core::mem::offset_of!(RmFluidchannelReach<F>, discharge), core::mem::offset_of!(RmFluidchannelReach<F>, n), core::mem::offset_of!(RmFluidchannelReach<F>, slope), core::mem::offset_of!(RmFluidchannelReach<F>, k), core::mem::offset_of!(RmFluidchannelReach<F>, g)], [0, unit, 2 * unit, 3 * unit, 4 * unit]);
                    assert_eq!(core::mem::size_of::<RmFluidchannelCulvert<F>>(), 7 * unit);
                    assert_eq!([core::mem::offset_of!(RmFluidchannelCulvert<F>, diameter), core::mem::offset_of!(RmFluidchannelCulvert<F>, span), core::mem::offset_of!(RmFluidchannelCulvert<F>, rise), core::mem::offset_of!(RmFluidchannelCulvert<F>, length), core::mem::offset_of!(RmFluidchannelCulvert<F>, n), core::mem::offset_of!(RmFluidchannelCulvert<F>, entrance_loss), core::mem::offset_of!(RmFluidchannelCulvert<F>, barrel)], [0, unit, 2 * unit, 3 * unit, 4 * unit, 5 * unit, 6 * unit]);
                    assert_eq!((core::mem::size_of::<RmFluidchannelSection<F>>(), core::mem::offset_of!(RmFluidchannelSection<F>, bottom_width), core::mem::offset_of!(RmFluidchannelSection<F>, side_slope), core::mem::offset_of!(RmFluidchannelSection<F>, diameter), core::mem::offset_of!(RmFluidchannelSection<F>, kind)), (unit * 5, unit, unit * 2, unit * 3, unit * 4));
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
                fn details() {
                    let [r, _, _, c] = sections();
                    d! { $area, 257, "width", "must be greater than 0", &RmFluidchannelSection { width: 0.0, ..r }, 1.0 }
                    d! { $area, 513, "depth", "must be at most the diameter of a circular section", &c, 1.5 }
                    d! { $area, 257, "kind", "must be 0 to 3 (an RM_FLUIDCHANNEL_SECTION_* code)", &RmFluidchannelSection { kind: 4, ..r }, 1.0 }
                    d! { $notch, 257, "angle", "must be greater than 0 and less than pi", 4.0, 0.3, 0.6, 9.81 }
                    let mut d = junk();
                    // SAFETY: null out is rejected before use.
                    let code = unsafe { $area(&raw const r, 1.0, core::ptr::null_mut(), &raw mut d) };
                    assert_eq!(code, 773);
                    check(&d, 773, "out", "the pointer is null");
                    let mut out = F::from_f64(0.0);
                    // SAFETY: live locals.
                    let code = unsafe { $area(&raw const r, 1.0, &raw mut out, &raw mut d) };
                    assert_eq!(code, 0);
                    assert_eq!(d, RmFluidchannelErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] });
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
                        assert_eq!(unsafe { $area(s, 1.0, core::ptr::null_mut(), core::ptr::null_mut()) }, expected);
                    }
                    // SAFETY: null output must be rejected without dereferencing.
                    assert_eq!(unsafe { $rect(2.0, 0.3, 0.6, 9.81, core::ptr::null_mut(), core::ptr::null_mut()) }, 1285);
                }
            }
        };
    }
    suite! { double, f64, rm_fluidchannel_flow_area, rm_fluidchannel_wetted_perimeter, rm_fluidchannel_top_width, rm_fluidchannel_hydraulic_radius, rm_fluidchannel_centroid_depth, rm_fluidchannel_froude_number, rm_fluidchannel_critical_depth, rm_fluidchannel_specific_energy, rm_fluidchannel_alternate_depth, rm_fluidchannel_specific_force, rm_fluidchannel_sequent_depth, rm_fluidchannel_jump_head_loss, rm_fluidchannel_rectangular_weir_discharge, rm_fluidchannel_v_notch_weir_discharge, rm_fluidchannel_broad_crested_weir_discharge, rm_fluidchannel_rectangular_weir_head }
    suite! { single, f32, rm_fluidchannel_flow_area_f32, rm_fluidchannel_wetted_perimeter_f32, rm_fluidchannel_top_width_f32, rm_fluidchannel_hydraulic_radius_f32, rm_fluidchannel_centroid_depth_f32, rm_fluidchannel_froude_number_f32, rm_fluidchannel_critical_depth_f32, rm_fluidchannel_specific_energy_f32, rm_fluidchannel_alternate_depth_f32, rm_fluidchannel_specific_force_f32, rm_fluidchannel_sequent_depth_f32, rm_fluidchannel_jump_head_loss_f32, rm_fluidchannel_rectangular_weir_discharge_f32, rm_fluidchannel_v_notch_weir_discharge_f32, rm_fluidchannel_broad_crested_weir_discharge_f32, rm_fluidchannel_rectangular_weir_head_f32 }
    macro_rules! flow_suite {
        ($module:ident, $t:ty, $man:ident, $chezy:ident, $critical:ident, $normal:ident, $cnormal:ident, $friction:ident, $gvf:ident, $direct:ident, $step:ident, $loss:ident, $head:ident) => {
            mod $module {
                use super::*;
                type F = $t;
                fn sections() -> [RmFluidchannelSection<F>; 2] {
                    let r = RmFluidchannelSection { width: 3.0, bottom_width: 0.0, side_slope: 0.0, diameter: 0.0, kind: 0 };
                    [r, RmFluidchannelSection { diameter: 1.2, kind: 3, ..r }]
                }
                fn reach() -> RmFluidchannelReach<F> {
                    RmFluidchannelReach { discharge: 1.0, n: 0.013, slope: 0.001, k: 1.0, g: 9.81 }
                }
                fn culverts() -> [RmFluidchannelCulvert<F>; 2] {
                    let p = RmFluidchannelCulvert { diameter: 1.2, span: 2.0, rise: 1.5, length: 30.0, n: 0.013, entrance_loss: 0.5, barrel: RM_FLUIDCHANNEL_BARREL_CIRCULAR };
                    [p, RmFluidchannelCulvert { barrel: RM_FLUIDCHANNEL_BARREL_BOX, ..p }]
                }
                #[test]
                fn flow_core_bits_and_conversion() {
                    let q = reach();
                    for (s, core) in sections().iter().zip([Section::Rectangular { width: 3.0 }, Section::Circular { diameter: 1.2 }]) {
                        same! { $man, uniform::manning_discharge(core, 0.5, q.n, q.slope, q.k), &["section", "depth", "n", "slope", "k", "out"], s, 0.5, q.n, q.slope, q.k }
                        same! { $chezy, uniform::chezy_discharge(core, 0.5, 50.0, q.slope), &["section", "depth", "c", "slope", "out"], s, 0.5, 50.0, q.slope }
                        same! { $critical, uniform::critical_slope(core, q.discharge, q.n, q.k, q.g), &["section", "discharge", "n", "k", "g", "out"], s, q.discharge, q.n, q.k, q.g }
                        same! { $normal, normal::normal_depth(core, q.discharge, q.n, q.slope, q.k), &["section", "discharge", "n", "slope", "k", "out"], s, q.discharge, q.n, q.slope, q.k }
                        same! { $cnormal, normal::chezy_normal_depth(core, q.discharge, 50.0, q.slope), &["section", "discharge", "c", "slope", "out"], s, q.discharge, 50.0, q.slope }
                        same! { $friction, gvf::friction_slope(core, 0.5, q.discharge, q.n, q.k), &["section", "depth", "discharge", "n", "k", "out"], s, 0.5, q.discharge, q.n, q.k }
                        same! { $gvf, gvf::gvf_slope(core, 0.5, q.discharge, q.n, q.slope, q.k, q.g), &["section", "depth", "discharge", "n", "slope", "k", "g", "out"], s, 0.5, q.discharge, q.n, q.slope, q.k, q.g }
                        same! { $direct, gvf::direct_step_length(core, q.discharge, q.n, q.slope, q.k, q.g, [0.6, 0.8], 8), &["section", "reach", "depth_start", "depth_end", "steps", "out"], s, &q, 0.6, 0.8, 8 }
                        same! { $step, step::standard_step_depth(core, q.discharge, q.n, q.slope, q.k, q.g, 1.0, 10.0), &["section", "reach", "depth", "dx", "out"], s, &q, 1.0, 10.0 }
                    }
                    let expected = [Barrel::Circular { diameter: 1.2 }, Barrel::Box { span: 2.0, rise: 1.5 }];
                    for (c, barrel) in culverts().iter().zip(expected) {
                        let core = Culvert { barrel, length: 30.0, n: 0.013, entrance_loss: 0.5 };
                        assert_eq!(culvert_of(c), Ok(core));
                        same! { $loss, culvert::culvert_full_flow_loss(core, 2.0, 1.0, 9.81), &["culvert", "discharge", "k", "g", "out"], c, 2.0, 1.0, 9.81 }
                        same! { $head, culvert::culvert_outlet_control_headwater(core, 2.0, 1.0, 9.81, 1.0, 0.01), &["culvert", "discharge", "k", "g", "outlet_depth", "slope", "out"], c, 2.0, 1.0, 9.81, 1.0, 0.01 }
                    }
                }
                #[test]
                fn flow_errors_preserve_output() {
                    let [r, c] = sections();
                    let q = reach();
                    let [p, b] = culverts();
                    let marker = F::from_f64(77.0).to_bits();
                    for (actual, expected) in [
                        (call!($step, &r, &q, 1.0, -10.0), 1026),
                        (call!($step, &r, &q, 1.0, 0.0), 1025),
                        (call!($direct, &r, &RmFluidchannelReach { n: 0.0, ..q }, 0.6, 0.8, 8), 513),
                        (call!($direct, &r, &q, 0.0, 0.8, 8), 769),
                        (call!($direct, &r, &q, 0.6, 0.0, 8), 1025),
                        (call!($direct, &r, &q, 0.6, 0.8, 0), 1281),
                        (call!($direct, &c, &q, 1.5, 1.0, 8), 1),
                        (call!($loss, &RmFluidchannelCulvert { barrel: 2, ..p }, 2.0, 1.0, 9.81), 257),
                        (call!($loss, &RmFluidchannelCulvert { barrel: -1, ..p }, 2.0, 1.0, 9.81), 257),
                        (call!($loss, &RmFluidchannelCulvert { span: 0.0, ..b }, 2.0, 1.0, 9.81), 257),
                        (call!($loss, &RmFluidchannelCulvert { length: -1.0, ..p }, 2.0, 1.0, 9.81), 257),
                        (call!($loss, &RmFluidchannelCulvert { n: 0.0, ..p }, 2.0, 1.0, 9.81), 257),
                        (call!($head, &p, 2.0, 1.0, 9.81, 1.0, F::NAN), 1537),
                        (call!($normal, &r, 1.0, 0.013, 0.0, 1.0), 1025),
                        (call!($man, &r, 0.5, 0.0, 0.001, 1.0), 769),
                        (call!($man, &r, 0.5, 0.013, 0.001, 0.0), 1281),
                        (call!($step, core::ptr::null(), &q, 1.0, 10.0), 261),
                        (call!($step, &r, core::ptr::null(), 1.0, 10.0), 517),
                        (call!($loss, core::ptr::null(), 2.0, 1.0, 9.81), 261),
                    ] { assert_eq!(actual, (expected, marker)); }
                    // SAFETY: valid inputs; null output is rejected before use.
                    assert_eq!(unsafe { $step(&r, &q, 1.0, 10.0, core::ptr::null_mut(), core::ptr::null_mut()) }, 1285);
                    // SAFETY: valid inputs; null output is rejected before use.
                    assert_eq!(unsafe { $direct(&r, &q, 0.6, 0.8, 8, core::ptr::null_mut(), core::ptr::null_mut()) }, 1541);
                    // SAFETY: valid inputs; null output is rejected before use.
                    assert_eq!(unsafe { $loss(&p, 2.0, 1.0, 9.81, core::ptr::null_mut(), core::ptr::null_mut()) }, 1285);
                }
                #[test]
                fn flow_examples_and_details() {
                    let [r, c] = sections();
                    let q = RmFluidchannelReach { g: 9.80665, ..reach() };
                    let [p, _] = culverts();
                    let (code, bits) = call!($direct, &r, &q, 1.0, 1.0, 8);
                    assert_eq!(code, 0);
                    assert!(Float::abs(F::from_bits(bits)) < F::EPSILON);
                    let (code, bits) = call!($step, &r, &q, 1.0, 10.0);
                    assert_eq!(code, 0);
                    assert!(F::from_bits(bits) > 0.98 && F::from_bits(bits) < 1.0);
                    d! { $step, 1026, "dx", "must be positive for subcritical flow and negative for supercritical flow", &r, &q, 1.0, -10.0 }
                    d! { $direct, 1, "depth", "must be at most the diameter of a circular section", &c, &q, 1.5, 1.0, 8 }
                    d! { $direct, 513, "n", "must be greater than 0", &r, &RmFluidchannelReach { n: 0.0, ..q }, 0.6, 0.8, 8 }
                    d! { $loss, 257, "barrel", "must be 0 (circular) or 1 (box)", &RmFluidchannelCulvert { barrel: 2, ..p }, 2.0, 1.0, 9.81 }
                    d! { $step, 517, "reach", "the pointer is null", &r, core::ptr::null(), 1.0, 10.0 }
                }
            }
        };
    }
    flow_suite! { flow_double, f64, rm_fluidchannel_manning_discharge, rm_fluidchannel_chezy_discharge, rm_fluidchannel_critical_slope, rm_fluidchannel_normal_depth, rm_fluidchannel_chezy_normal_depth, rm_fluidchannel_friction_slope, rm_fluidchannel_gvf_slope, rm_fluidchannel_direct_step_length, rm_fluidchannel_standard_step_depth, rm_fluidchannel_culvert_full_flow_loss, rm_fluidchannel_culvert_outlet_control_headwater }
    flow_suite! { flow_single, f32, rm_fluidchannel_manning_discharge_f32, rm_fluidchannel_chezy_discharge_f32, rm_fluidchannel_critical_slope_f32, rm_fluidchannel_normal_depth_f32, rm_fluidchannel_chezy_normal_depth_f32, rm_fluidchannel_friction_slope_f32, rm_fluidchannel_gvf_slope_f32, rm_fluidchannel_direct_step_length_f32, rm_fluidchannel_standard_step_depth_f32, rm_fluidchannel_culvert_full_flow_loss_f32, rm_fluidchannel_culvert_outlet_control_headwater_f32 }
    macro_rules! cases {
        ($name:ident, $body:block) => { #[test] fn $name() $body };
        ($name:ident, $($actual:expr => $expected:expr);+ $(;)?) => { #[test] fn $name() { $(assert_eq!($actual, $expected);)+ } };
    }
    cases! { error_codes,
        error_code(&Error::OutOfRange { name: "dx", reason: "r" }, &["section", "dx"]) => 514;
        error_code(&Error::NoConvergence { reason: "r" }, &[]) => 4;
        error_code(&Error::NoValue { reason: "r" }, &[]) => 3;
        error_code(&Error::InvalidInput { name: "none", reason: "r" }, &[]) => 1;
        rm_fluidchannel_error_kind(773) => 5;
    }
    cases! { ratios,
        RM_FLUIDCHANNEL_MANNING_MAX_DISCHARGE_DEPTH_RATIO.to_bits() => ricemath_fluid_channel::MANNING_MAX_DISCHARGE_DEPTH_RATIO.to_bits();
        RM_FLUIDCHANNEL_CHEZY_MAX_DISCHARGE_DEPTH_RATIO.to_bits() => ricemath_fluid_channel::CHEZY_MAX_DISCHARGE_DEPTH_RATIO.to_bits();
    }
    cases! { names_and_version, {
        for (code, name) in (0..).zip(["ok", "invalid_input", "out_of_range", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"]).chain([(773, "null_pointer"), (99, "unknown")]) {
            // SAFETY: every returned name is static and NUL-terminated.
            let actual = unsafe { CStr::from_ptr(rm_fluidchannel_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
        }
        // SAFETY: version is a static NUL-terminated array.
        let version = unsafe { CStr::from_ptr(rm_fluidchannel_version()) };
        assert_eq!(version.to_bytes(), ricemath_fluid_channel::VERSION.as_bytes());
    } }
    #[cfg(feature = "std")]
    cases! { panic_is_a_code,
        finish(run(&[], || { let _ = 1 / core::hint::black_box(0); Ok(()) }), core::ptr::null_mut()) => 6;
    }
    #[cfg(feature = "std")]
    cases! { panic_fills_detail, {
        let mut d = junk();
        let code = finish(run(&[], || { let _ = 1 / core::hint::black_box(0); Ok(()) }), &raw mut d);
        assert_eq!(code, 6);
        check(&d, 6, "", "the library had an internal error");
    } }
    #[cfg(feature = "std")]
    cases! { threads_have_own_details, {
        std::thread::scope(|scope| {
            let jobs: [_; 4] = core::array::from_fn(|i| scope.spawn(move || {
                let s = RmFluidchannelSection { width: 3.0, bottom_width: 0.0, side_slope: 0.0, diameter: 0.0, kind: 0 };
                let (w, k) = (RmFluidchannelSection { width: 0.0, ..s }, RmFluidchannelSection { kind: 4, ..s });
                let mut out = 77.0;
                let mut d = junk();
                let code = match i {
                    // SAFETY: live locals.
                    0 => unsafe { rm_fluidchannel_flow_area(&raw const w, 1.0, &raw mut out, &raw mut d) },
                    // SAFETY: live locals.
                    1 => unsafe { rm_fluidchannel_flow_area(&raw const k, 1.0, &raw mut out, &raw mut d) },
                    // SAFETY: live locals.
                    2 => unsafe { rm_fluidchannel_v_notch_weir_discharge(4.0, 0.3, 0.6, 9.81, &raw mut out, &raw mut d) },
                    // SAFETY: null out is rejected before use.
                    _ => unsafe { rm_fluidchannel_flow_area(&raw const s, 1.0, core::ptr::null_mut(), &raw mut d) },
                };
                (code, d)
            }));
            let want = [(257, "width"), (257, "kind"), (257, "angle"), (773, "out")];
            for (job, (code, field)) in jobs.into_iter().zip(want) {
                let (c, d) = job.join().unwrap();
                assert_eq!(c, code);
                assert_eq!(d.code, code);
                assert_eq!(text(&d.field), field);
            }
        });
    } }
    fn junk() -> RmFluidchannelErrorDetail {
        RmFluidchannelErrorDetail {
            code: 99,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn bytes(t: &[c_char]) -> Vec<u8> {
        t.iter().map(|c| c.to_ne_bytes()[0]).collect()
    }
    fn text(t: &[c_char]) -> String {
        let b = bytes(t);
        let n = b.iter().position(|x| *x == 0).expect("ended by 0");
        assert!(b[n..].iter().all(|x| *x == 0), "bytes after the text are 0");
        String::from_utf8(b[..n].to_vec()).expect("utf8")
    }
    fn check(d: &RmFluidchannelErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(
            (d.code, d.set, d.expected, d.found, d.index),
            (code, 0, 0, 0, 0)
        );
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        assert_eq!(text(&d.field), field);
        assert_eq!(text(&d.reason), reason);
    }
    cases! { detail_layout,
        size_of::<RmFluidchannelErrorDetail>() => 208;
        [core::mem::offset_of!(RmFluidchannelErrorDetail, code), core::mem::offset_of!(RmFluidchannelErrorDetail, set), core::mem::offset_of!(RmFluidchannelErrorDetail, expected), core::mem::offset_of!(RmFluidchannelErrorDetail, found), core::mem::offset_of!(RmFluidchannelErrorDetail, index), core::mem::offset_of!(RmFluidchannelErrorDetail, expected_value), core::mem::offset_of!(RmFluidchannelErrorDetail, found_value), core::mem::offset_of!(RmFluidchannelErrorDetail, field), core::mem::offset_of!(RmFluidchannelErrorDetail, reason)] => [0, 4, 8, 16, 24, 32, 40, 48, 80];
    }
    cases! { fault_mapping, {
        let p = &["section", "dx"];
        for (e, code, field, reason) in [
            (Error::OutOfRange { name: "dx", reason: "r" }, 514, "dx", "r"),
            (Error::InvalidInput { name: "none", reason: "r" }, 1, "none", "r"),
            (Error::NoValue { reason: "r" }, 3, "", "r"),
            (Error::NoConvergence { reason: "r" }, 4, "", "r"),
        ] {
            let f = fault_of(&e, p);
            assert_eq!(f.code, code);
            check(&f.detail(), code, field, reason);
        }
    } }
    cases! { text_copy, {
        for n in [31usize, 32, 40] {
            let long = "a".repeat(n);
            let mut d = [0; 32];
            copy_text(&long, &mut d);
            assert_eq!(text(&d).len(), n.min(31));
        }
        let mut s = "a".repeat(30);
        s.push('é');
        let mut d = [0; 32];
        copy_text(&s, &mut d);
        assert_eq!(text(&d), "a".repeat(30));
        let mut s = "a".repeat(29);
        s.push('é');
        copy_text(&s, &mut d);
        assert_eq!(text(&d), s);
    } }
    macro_rules! scalar {
        ($f:ident, $core:expr, $null:expr, $error:expr, $field:literal; $($a:expr),+) => {{
            let expected: F = $core.unwrap(); assert_eq!(call!($f, $($a),+), (0, expected.to_bits()));
            let mut out = F::from_f64(77.0); let mut detail = junk();
            // SAFETY: all arguments refer to disjoint live storage.
            let code = unsafe { $error(&raw mut out, &raw mut detail) };
            assert_eq!((code, detail.code, text(&detail.field), out.to_bits()),
                (257, 257, $field.into(), F::from_f64(77.0).to_bits()));
            // SAFETY: null output is rejected before use.
            assert_eq!(unsafe { $f($($a,)+ core::ptr::null_mut(), &raw mut detail) }, $null);
        }};
    }
    macro_rules! added_suite {
        ($name:ident, $t:ty, $class:ident, $profile:ident, $man:ident, $chezy:ident, $shear:ident, $trap:ident, $head:ident, $notch:ident) => {
            mod $name {
                use super::*;
                type F = $t;
                #[test]
                fn added_scalar_bits_errors_and_nulls() {
                    let s = RmFluidchannelSection { width: 3.0, bottom_width: 0.0, side_slope: 0.0, diameter: 0.0, kind: 0 };
                    let bad = RmFluidchannelSection { width: 0.0, ..s };
                    let core = section_of(&s).unwrap();
                    scalar!($man, uniform::manning_roughness(core, 1.0, 1.0, 0.001, 1.0), 1541,
                        |o, d| $man(&bad, 1.0, 1.0, 0.001, 1.0, o, d), "width"; &s, 1.0, 1.0, 0.001, 1.0);
                    scalar!($chezy, uniform::chezy_coefficient(core, 1.0, 1.0, 0.001), 1285,
                        |o, d| $chezy(&bad, 1.0, 1.0, 0.001, o, d), "width"; &s, 1.0, 1.0, 0.001);
                    scalar!($shear, uniform::mean_boundary_shear_stress(core, 1.0, 0.001, 1000.0, 9.80665), 1541,
                        |o, d| $shear(&bad, 1.0, 0.001, 1000.0, 9.80665, o, d), "width"; &s, 1.0, 0.001, 1000.0, 9.80665);
                    scalar!($trap, weir::trapezoidal_weir_discharge(2.0, 0.25, 0.3, 0.62, 9.80665), 1541,
                        |o, d| $trap(0.0, 0.25, 0.3, 0.62, 9.80665, o, d), "width"; 2.0, 0.25, 0.3, 0.62, 9.80665);
                    scalar!($head, weir::trapezoidal_weir_head(2.0, 0.25, 0.3, 0.62, 9.80665), 1541,
                        |o, d| $head(0.0, 0.25, 0.3, 0.62, 9.80665, o, d), "width"; 2.0, 0.25, 0.3, 0.62, 9.80665);
                    scalar!($notch, weir::v_notch_weir_head(1.5, 0.3, 0.62, 9.80665), 1285,
                        |o, d| $notch(0.0, 0.3, 0.62, 9.80665, o, d), "angle"; 1.5, 0.3, 0.62, 9.80665);
                }
                #[test]
                fn added_profiles_bits_errors_and_nulls() {
                    let s = RmFluidchannelSection { width: 3.0, bottom_width: 0.0, side_slope: 0.0, diameter: 0.0, kind: 0 };
                    let r = RmFluidchannelReach { discharge: 1.0, n: 0.013, slope: 0.001, k: 1.0, g: 9.80665 };
                    let mut detail = junk(); let mut class = 77;
                    for (depth, expected) in [(1.0, gvf::Profile::H2), (0.1, gvf::Profile::H3)] {
                        assert_eq!(gvf::profile_class(section_of(&s).unwrap(), depth, r.discharge, r.n, 0.0, r.k, r.g).unwrap(), expected);
                        // SAFETY: disjoint live locals.
                        assert_eq!(unsafe { $class(&s, depth, r.discharge, r.n, 0.0, r.k, r.g, &raw mut class, &raw mut detail) }, 0);
                        assert_eq!(class, if expected == gvf::Profile::H2 { 9 } else { 10 });
                    }
                    class = 77;
                    // SAFETY: disjoint live locals; bad depth is validated by core.
                    assert_eq!(unsafe { $class(&s, 0.0, r.discharge, r.n, r.slope, r.k, r.g, &raw mut class, &raw mut detail) }, 513);
                    assert_eq!((class, detail.code, text(&detail.field)), (77, 513, "depth".into()));
                    // SAFETY: null output is rejected before use.
                    assert_eq!(unsafe { $class(&s, 1.0, r.discharge, r.n, r.slope, r.k, r.g, core::ptr::null_mut(), &raw mut detail) }, 2053);
                    let stations: [F; 2] = [10.0, 20.0];
                    let mut depths = [77.0; 2]; let mut expected = depths;
                    let reach = step::Reach { discharge: r.discharge, n: r.n, slope: r.slope, k: r.k, g: r.g };
                    step::standard_step_profile(section_of(&s).unwrap(), reach, 1.0, &stations, &mut expected).unwrap();
                    // SAFETY: disjoint live buffers of the stated lengths.
                    assert_eq!(unsafe { $profile(&s, &r, 1.0, stations.as_ptr(), 2, 2, depths.as_mut_ptr(), &raw mut detail) }, 0);
                    assert_eq!(depths.map(F::to_bits), expected.map(F::to_bits));
                    depths = [77.0; 2];
                    // SAFETY: live buffers; an empty input is rejected by core.
                    assert_eq!(unsafe { $profile(&s, &r, 1.0, stations.as_ptr(), 0, 2, depths.as_mut_ptr(), &raw mut detail) }, 1025);
                    assert_eq!((depths, detail.code, text(&detail.field)), ([77.0; 2], 1025, "stations".into()));
                    // SAFETY: null output is rejected before use.
                    assert_eq!(unsafe { $profile(&s, &r, 1.0, stations.as_ptr(), 2, 2, core::ptr::null_mut(), &raw mut detail) }, 1797);
                }
            }
        };
    }
    added_suite! { added_double, f64, rm_fluidchannel_profile_class, rm_fluidchannel_standard_step_profile, rm_fluidchannel_manning_roughness, rm_fluidchannel_chezy_coefficient, rm_fluidchannel_mean_boundary_shear_stress, rm_fluidchannel_trapezoidal_weir_discharge, rm_fluidchannel_trapezoidal_weir_head, rm_fluidchannel_v_notch_weir_head }
    added_suite! { added_single, f32, rm_fluidchannel_profile_class_f32, rm_fluidchannel_standard_step_profile_f32, rm_fluidchannel_manning_roughness_f32, rm_fluidchannel_chezy_coefficient_f32, rm_fluidchannel_mean_boundary_shear_stress_f32, rm_fluidchannel_trapezoidal_weir_discharge_f32, rm_fluidchannel_trapezoidal_weir_head_f32, rm_fluidchannel_v_notch_weir_head_f32 }
}
