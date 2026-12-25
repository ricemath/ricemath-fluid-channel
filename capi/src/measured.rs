//! C exports of the measured `_u` and `_f32_u` calls (numbers with an uncertainty as structs).
//!
//! Each call takes the inputs of the plain call in the same order, a real input as a
//! `rm_measured`, and writes one `rm_measured_out`. The inputs are independent; the result comes
//! from the same core `_propagate` function as the array calls. The output is written only after
//! the whole call has succeeded, so an error leaves the caller memory unchanged.

use super::{
    Fail, Fault, RM_FLUIDCHANNEL_INVALID_INPUT, RmFluidchannelCulvert, RmFluidchannelErrorDetail,
    RmFluidchannelSection, UncertainError, barrel_names, code, culvert_of, fault_u, finish,
    not_null, note_of, run, section_names, section_of,
};
use ricemath_fluid_channel::uncertain::Propagated;
use ricemath_fluid_channel::{
    Float, section, shapes, step, uncertain_flow, uncertain_gvf, uncertain_sediment, uniform, weir,
};

/// A measured input: a nominal value and its standard deviation. Frozen layout.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation; zero for an exact input.
    pub std_dev: T,
}

/// A measured result: value, standard deviation and note. Frozen layout.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// Nominal result.
    pub value: T,
    /// Standard deviation of the result.
    pub std_dev: T,
    /// Note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Measured section; only the fields selected by `kind` are used.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidchannelSectionU<T> {
    /// Rectangular width.
    pub width: RmMeasured<T>,
    /// Trapezoidal bottom width.
    pub bottom_width: RmMeasured<T>,
    /// Trapezoidal or triangular side slope.
    pub side_slope: RmMeasured<T>,
    /// Circular diameter.
    pub diameter: RmMeasured<T>,
    /// One of the `RM_FLUIDCHANNEL_SECTION_*` codes.
    pub kind: i32,
}

/// Measured reach inputs.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidchannelReachU<T> {
    /// Discharge.
    pub discharge: RmMeasured<T>,
    /// Manning roughness coefficient.
    pub n: RmMeasured<T>,
    /// Bed slope.
    pub slope: RmMeasured<T>,
    /// Manning unit factor.
    pub k: RmMeasured<T>,
    /// Gravitational acceleration.
    pub g: RmMeasured<T>,
}

/// Measured culvert; only the dimensions selected by `barrel` are used.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidchannelCulvertU<T> {
    /// Circular diameter.
    pub diameter: RmMeasured<T>,
    /// Box span.
    pub span: RmMeasured<T>,
    /// Box rise.
    pub rise: RmMeasured<T>,
    /// Barrel length.
    pub length: RmMeasured<T>,
    /// Manning roughness coefficient.
    pub n: RmMeasured<T>,
    /// Entrance loss coefficient.
    pub entrance_loss: RmMeasured<T>,
    /// One of the `RM_FLUIDCHANNEL_BARREL_*` codes.
    pub barrel: i32,
}

impl<T: Float> RmFluidchannelSectionU<T> {
    fn plain(&self) -> RmFluidchannelSection<T> {
        RmFluidchannelSection {
            width: self.width.value,
            bottom_width: self.bottom_width.value,
            side_slope: self.side_slope.value,
            diameter: self.diameter.value,
            kind: self.kind,
        }
    }
    /// The two deviation slots of the section, in the order of the core inputs.
    fn lead_sd(&self) -> [T; 2] {
        let zero = T::from_f64(0.0);
        match self.kind {
            0 => [self.width.std_dev, zero],
            1 => [self.bottom_width.std_dev, self.side_slope.std_dev],
            2 => [self.side_slope.std_dev, zero],
            3 => [self.diameter.std_dev, zero],
            _ => [zero, zero],
        }
    }
}

impl<T: Float> RmFluidchannelCulvertU<T> {
    fn plain(&self) -> RmFluidchannelCulvert<T> {
        RmFluidchannelCulvert {
            diameter: self.diameter.value,
            span: self.span.value,
            rise: self.rise.value,
            length: self.length.value,
            n: self.n.value,
            entrance_loss: self.entrance_loss.value,
            barrel: self.barrel,
        }
    }
    /// The five deviation slots of the culvert, in the order of the core inputs.
    fn lead_sd(&self) -> [T; 5] {
        let zero = T::from_f64(0.0);
        let (a, b) = if self.barrel == 1 {
            (self.span.std_dev, self.rise.std_dev)
        } else {
            (self.diameter.std_dev, zero)
        };
        [
            a,
            b,
            self.length.std_dev,
            self.n.std_dev,
            self.entrance_loss.std_dev,
        ]
    }
}

/// Joins the leading and the remaining deviations into the core array.
fn join<T: Float, const N: usize>(lead: &[T], rest: &[T]) -> [T; N] {
    let mut all = [T::from_f64(0.0); N];
    for (slot, v) in all.iter_mut().zip(lead.iter().chain(rest)) {
        *slot = *v;
    }
    all
}

fn fault_m(e: UncertainError, params: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } if !input.is_empty() => Fault {
            code: code(RM_FLUIDCHANNEL_INVALID_INPUT, input, params),
            field: "std_dev",
            reason: "is negative, infinite or NaN",
        },
        other => fault_u(other, params),
    }
}

/// Stages the result, then writes the one output; on an error nothing is written.
fn publish_m<T: Float, const N: usize>(
    result: Result<Propagated<T, N>, UncertainError>,
    names: (&[&str], &[&str]),
    out: *mut RmMeasuredOut<T>,
    params: &[&str],
) -> Result<(), Fail> {
    let p = result.map_err(|e| Fail::Fault(fault_m(e, params)))?;
    let note = note_of(p.output.warning, names.0, names.1);
    // SAFETY: nonnull (checked before the call), aligned and writable by the caller contract.
    unsafe {
        out.write(RmMeasuredOut {
            value: p.output.value,
            std_dev: p.output.std_dev,
            note,
        });
    }
    Ok(())
}

/// A function of a section and measured numbers.
macro_rules! msec {
    ($f:ident, $f32:ident, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        msec! { @one $f, f64, $m::$c, $n, $($arg),+ }
        msec! { @one $f32, f32, $m::$c, $n, $($arg),+ }
    };
    (@one $f:ident, $t:ty, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        /// Measured form of the plain call of the same name.
        /// # Safety
        /// Nonnull pointers must be aligned and valid: `section` for one value, `out` and `detail`
        /// writable for one value. Outputs must not overlap other arguments.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            section: *const RmFluidchannelSectionU<$t>, $($arg: RmMeasured<$t>,)+
            out: *mut RmMeasuredOut<$t>, detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = ["section", $(stringify!($arg),)+ "out"];
            finish(run(&params, || {
                not_null("section", section)?;
                not_null("out", out)?;
                // SAFETY: caller guarantees readable aligned storage; null was checked first.
                let s = unsafe { &*section };
                let sec = section_of(&s.plain())?;
                let lead = section_names(&sec);
                let sd: [$t; $n] = join(&s.lead_sd(), &[$($arg.std_dev),+]);
                let result = $m::$c(sec, $($arg.value,)+ sd, None);
                publish_m(result, (&lead, &[$(stringify!($arg)),+]), out, &params)
            }), detail)
        }
    };
}

/// A function of a culvert and measured numbers.
macro_rules! mcul {
    ($f:ident, $f32:ident, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        mcul! { @one $f, f64, $m::$c, $n, $($arg),+ }
        mcul! { @one $f32, f32, $m::$c, $n, $($arg),+ }
    };
    (@one $f:ident, $t:ty, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        /// Measured form of the plain call of the same name.
        /// # Safety
        /// As the section calls, with a culvert pointer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            culvert: *const RmFluidchannelCulvertU<$t>, $($arg: RmMeasured<$t>,)+
            out: *mut RmMeasuredOut<$t>, detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = ["culvert", $(stringify!($arg),)+ "out"];
            finish(run(&params, || {
                not_null("culvert", culvert)?;
                not_null("out", out)?;
                // SAFETY: caller guarantees readable aligned storage; null was checked first.
                let c = unsafe { &*culvert };
                let cv = culvert_of(&c.plain())?;
                let lead = barrel_names(&cv);
                let sd: [$t; $n] = join(&c.lead_sd(), &[$($arg.std_dev),+]);
                let result = $m::$c(cv, $($arg.value,)+ sd, None);
                publish_m(result, (&lead, &["length", "n", "entrance_loss", $(stringify!($arg)),+]), out, &params)
            }), detail)
        }
    };
}

/// A function of measured numbers only.
macro_rules! mnum {
    ($f:ident, $f32:ident, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        mnum! { @one $f, f64, $m::$c, $n, $($arg),+ }
        mnum! { @one $f32, f32, $m::$c, $n, $($arg),+ }
    };
    (@one $f:ident, $t:ty, $m:ident::$c:ident, $n:literal, $($arg:ident),+) => {
        /// Measured form of the plain call of the same name.
        /// # Safety
        /// As the section calls, without a section pointer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            $($arg: RmMeasured<$t>,)+
            out: *mut RmMeasuredOut<$t>, detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = [$(stringify!($arg),)+ "out"];
            finish(run(&params, || {
                not_null("out", out)?;
                let sd: [$t; $n] = join(&[], &[$($arg.std_dev),+]);
                let result = $m::$c($($arg.value,)+ sd, None);
                publish_m(result, (&[], &[$(stringify!($arg)),+]), out, &params)
            }), detail)
        }
    };
}

/// A compound-section function: five section scalars, `depth`, then more numbers.
macro_rules! mcmp {
    ($f:ident, $f32:ident, $c:ident, $n:literal $(, $extra:ident)*) => {
        mcmp! { @one $f, f64, $c, $n $(, $extra)* }
        mcmp! { @one $f32, f32, $c, $n $(, $extra)* }
    };
    (@one $f:ident, $t:ty, $c:ident, $n:literal $(, $extra:ident)*) => {
        /// Measured form of the plain call of the same name.
        /// # Safety
        /// As the section calls, with five section scalars.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            bottom_width: RmMeasured<$t>, side_slope: RmMeasured<$t>, bank_height: RmMeasured<$t>,
            left_width: RmMeasured<$t>, right_width: RmMeasured<$t>, depth: RmMeasured<$t>,
            $($extra: RmMeasured<$t>,)*
            out: *mut RmMeasuredOut<$t>, detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = ["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth", $(stringify!($extra),)* "out"];
            finish(run(&params, || {
                not_null("out", out)?;
                let sd: [$t; $n] = join(&[], &[bottom_width.std_dev, side_slope.std_dev, bank_height.std_dev,
                    left_width.std_dev, right_width.std_dev, depth.std_dev, $($extra.std_dev),*]);
                let cs = shapes::Compound {
                    bottom_width: bottom_width.value, side_slope: side_slope.value,
                    bank_height: bank_height.value, left_width: left_width.value,
                    right_width: right_width.value,
                };
                let result = shapes::$c(&cs, depth.value, $($extra.value,)* sd, None);
                publish_m(result, (&[], &["bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth", $(stringify!($extra)),*]), out, &params)
            }), detail)
        }
    };
}

/// The standard-step function: section, reach, depth and dx.
macro_rules! mstp {
    ($f:ident, $f32:ident) => {
        mstp! { @one $f, f64 }
        mstp! { @one $f32, f32 }
    };
    (@one $f:ident, $t:ty) => {
        /// Measured standard-step depth.
        /// # Safety
        /// As the section calls, with a reach pointer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(
            section: *const RmFluidchannelSectionU<$t>,
            reach: *const RmFluidchannelReachU<$t>,
            depth: RmMeasured<$t>,
            dx: RmMeasured<$t>,
            out: *mut RmMeasuredOut<$t>,
            detail: *mut RmFluidchannelErrorDetail,
        ) -> i32 {
            let params = ["section", "reach", "depth", "dx", "out"];
            finish(
                run(&params, || {
                    not_null("section", section)?;
                    not_null("reach", reach)?;
                    not_null("out", out)?;
                    // SAFETY: caller guarantees readable aligned storage; null was checked first.
                    let s = unsafe { &*section };
                    // SAFETY: caller guarantees readable aligned storage; null was checked first.
                    let r = unsafe { &*reach };
                    let sec = section_of(&s.plain())?;
                    let lead = section_names(&sec);
                    let sd: [$t; 9] = join(
                        &s.lead_sd(),
                        &[
                            r.discharge.std_dev,
                            r.n.std_dev,
                            r.slope.std_dev,
                            r.k.std_dev,
                            r.g.std_dev,
                            depth.std_dev,
                            dx.std_dev,
                        ],
                    );
                    let result = step::standard_step_depth_propagate(
                        sec,
                        r.discharge.value,
                        r.n.value,
                        r.slope.value,
                        r.k.value,
                        r.g.value,
                        depth.value,
                        dx.value,
                        sd,
                        None,
                    );
                    publish_m(
                        result,
                        (&lead, &["discharge", "n", "slope", "k", "g", "depth", "dx"]),
                        out,
                        &params,
                    )
                }),
                detail,
            )
        }
    };
}

msec! { rm_fluidchannel_flow_area_u, rm_fluidchannel_flow_area_f32_u, section::flow_area_propagate, 3, depth }
msec! { rm_fluidchannel_wetted_perimeter_u, rm_fluidchannel_wetted_perimeter_f32_u, section::wetted_perimeter_propagate, 3, depth }
msec! { rm_fluidchannel_top_width_u, rm_fluidchannel_top_width_f32_u, section::top_width_propagate, 3, depth }
msec! { rm_fluidchannel_hydraulic_radius_u, rm_fluidchannel_hydraulic_radius_f32_u, section::hydraulic_radius_propagate, 3, depth }
msec! { rm_fluidchannel_centroid_depth_u, rm_fluidchannel_centroid_depth_f32_u, section::centroid_depth_propagate, 3, depth }
msec! { rm_fluidchannel_specific_energy_u, rm_fluidchannel_specific_energy_f32_u, uncertain_flow::specific_energy_propagate, 5, depth, discharge, g }
msec! { rm_fluidchannel_specific_force_u, rm_fluidchannel_specific_force_f32_u, uncertain_flow::specific_force_propagate, 5, depth, discharge, g }
msec! { rm_fluidchannel_froude_number_u, rm_fluidchannel_froude_number_f32_u, uncertain_flow::froude_number_propagate, 5, depth, discharge, g }
msec! { rm_fluidchannel_energy_discharge_u, rm_fluidchannel_energy_discharge_f32_u, uncertain_flow::energy_discharge_propagate, 5, depth, energy, g }
msec! { rm_fluidchannel_alternate_depth_u, rm_fluidchannel_alternate_depth_f32_u, uncertain_flow::alternate_depth_propagate, 5, depth, discharge, g }
msec! { rm_fluidchannel_sequent_depth_u, rm_fluidchannel_sequent_depth_f32_u, uncertain_flow::sequent_depth_propagate, 5, depth, discharge, g }
msec! { rm_fluidchannel_jump_head_loss_u, rm_fluidchannel_jump_head_loss_f32_u, uncertain_flow::jump_head_loss_propagate, 5, depth, discharge, g }
msec! { rm_fluidchannel_critical_depth_u, rm_fluidchannel_critical_depth_f32_u, uncertain_flow::critical_depth_propagate, 4, discharge, g }
msec! { rm_fluidchannel_minimum_specific_energy_u, rm_fluidchannel_minimum_specific_energy_f32_u, uncertain_flow::minimum_specific_energy_propagate, 4, discharge, g }
msec! { rm_fluidchannel_max_discharge_at_energy_u, rm_fluidchannel_max_discharge_at_energy_f32_u, uncertain_flow::max_discharge_at_energy_propagate, 4, energy, g }
msec! { rm_fluidchannel_manning_discharge_u, rm_fluidchannel_manning_discharge_f32_u, uniform::manning_discharge_propagate, 6, depth, n, slope, k }
msec! { rm_fluidchannel_chezy_discharge_u, rm_fluidchannel_chezy_discharge_f32_u, uniform::chezy_discharge_propagate, 5, depth, c, slope }
msec! { rm_fluidchannel_critical_slope_u, rm_fluidchannel_critical_slope_f32_u, uniform::critical_slope_propagate, 6, discharge, n, k, g }
msec! { rm_fluidchannel_manning_roughness_u, rm_fluidchannel_manning_roughness_f32_u, uniform::manning_roughness_propagate, 6, depth, discharge, slope, k }
msec! { rm_fluidchannel_chezy_coefficient_u, rm_fluidchannel_chezy_coefficient_f32_u, uniform::chezy_coefficient_propagate, 5, depth, discharge, slope }
msec! { rm_fluidchannel_mean_boundary_shear_stress_u, rm_fluidchannel_mean_boundary_shear_stress_f32_u, uniform::mean_boundary_shear_stress_propagate, 6, depth, slope, density, g }
msec! { rm_fluidchannel_friction_slope_u, rm_fluidchannel_friction_slope_f32_u, uncertain_gvf::friction_slope_propagate, 6, depth, discharge, n, k }
msec! { rm_fluidchannel_gvf_slope_u, rm_fluidchannel_gvf_slope_f32_u, uncertain_gvf::gvf_slope_propagate, 8, depth, discharge, n, slope, k, g }
msec! { rm_fluidchannel_normal_depth_u, rm_fluidchannel_normal_depth_f32_u, uncertain_gvf::normal_depth_propagate, 6, discharge, n, slope, k }
msec! { rm_fluidchannel_chezy_normal_depth_u, rm_fluidchannel_chezy_normal_depth_f32_u, uncertain_gvf::chezy_normal_depth_propagate, 5, discharge, c, slope }
mstp! { rm_fluidchannel_standard_step_depth_u, rm_fluidchannel_standard_step_depth_f32_u }
mcul! { rm_fluidchannel_culvert_full_flow_loss_u, rm_fluidchannel_culvert_full_flow_loss_f32_u, uncertain_flow::culvert_full_flow_loss_propagate, 8, discharge, k, g }
mcul! { rm_fluidchannel_culvert_full_flow_discharge_u, rm_fluidchannel_culvert_full_flow_discharge_f32_u, uncertain_flow::culvert_full_flow_discharge_propagate, 8, loss, k, g }
mcul! { rm_fluidchannel_culvert_outlet_control_headwater_u, rm_fluidchannel_culvert_outlet_control_headwater_f32_u, uncertain_flow::culvert_outlet_control_headwater_propagate, 10, discharge, k, g, outlet_depth, slope }
mcul! { rm_fluidchannel_culvert_outlet_control_discharge_u, rm_fluidchannel_culvert_outlet_control_discharge_f32_u, uncertain_flow::culvert_outlet_control_discharge_propagate, 10, headwater, k, g, outlet_depth, slope }
mnum! { rm_fluidchannel_rectangular_weir_discharge_u, rm_fluidchannel_rectangular_weir_discharge_f32_u, weir::rectangular_weir_discharge_propagate, 4, width, head, cd, g }
mnum! { rm_fluidchannel_v_notch_weir_discharge_u, rm_fluidchannel_v_notch_weir_discharge_f32_u, weir::v_notch_weir_discharge_propagate, 4, angle, head, cd, g }
mnum! { rm_fluidchannel_broad_crested_weir_discharge_u, rm_fluidchannel_broad_crested_weir_discharge_f32_u, weir::broad_crested_weir_discharge_propagate, 4, width, head, cd, g }
mnum! { rm_fluidchannel_rectangular_weir_head_u, rm_fluidchannel_rectangular_weir_head_f32_u, weir::rectangular_weir_head_propagate, 4, width, discharge, cd, g }
mnum! { rm_fluidchannel_trapezoidal_weir_discharge_u, rm_fluidchannel_trapezoidal_weir_discharge_f32_u, weir::trapezoidal_weir_discharge_propagate, 5, width, side_slope, head, cd, g }
mnum! { rm_fluidchannel_trapezoidal_weir_head_u, rm_fluidchannel_trapezoidal_weir_head_f32_u, weir::trapezoidal_weir_head_propagate, 5, width, side_slope, discharge, cd, g }
mnum! { rm_fluidchannel_v_notch_weir_head_u, rm_fluidchannel_v_notch_weir_head_f32_u, weir::v_notch_weir_head_propagate, 4, angle, discharge, cd, g }
mnum! { rm_fluidchannel_parabola_area_u, rm_fluidchannel_parabola_area_f32_u, shapes::parabola_area_propagate, 2, c, depth }
mnum! { rm_fluidchannel_parabola_wetted_perimeter_u, rm_fluidchannel_parabola_wetted_perimeter_f32_u, shapes::parabola_wetted_perimeter_propagate, 2, c, depth }
mnum! { rm_fluidchannel_parabola_top_width_u, rm_fluidchannel_parabola_top_width_f32_u, shapes::parabola_top_width_propagate, 2, c, depth }
mnum! { rm_fluidchannel_parabola_hydraulic_radius_u, rm_fluidchannel_parabola_hydraulic_radius_f32_u, shapes::parabola_hydraulic_radius_propagate, 2, c, depth }
mcmp! { rm_fluidchannel_compound_flow_area_u, rm_fluidchannel_compound_flow_area_f32_u, compound_flow_area_propagate, 6 }
mcmp! { rm_fluidchannel_compound_wetted_perimeter_u, rm_fluidchannel_compound_wetted_perimeter_f32_u, compound_wetted_perimeter_propagate, 6 }
mcmp! { rm_fluidchannel_compound_top_width_u, rm_fluidchannel_compound_top_width_f32_u, compound_top_width_propagate, 6 }
mcmp! { rm_fluidchannel_compound_hydraulic_radius_u, rm_fluidchannel_compound_hydraulic_radius_f32_u, compound_hydraulic_radius_propagate, 6 }
mcmp! { rm_fluidchannel_compound_conveyance_dcm_u, rm_fluidchannel_compound_conveyance_dcm_f32_u, compound_conveyance_dcm_propagate, 9, n_main, n_plain, k }
mcmp! { rm_fluidchannel_compound_conveyance_scm_u, rm_fluidchannel_compound_conveyance_scm_f32_u, compound_conveyance_scm_propagate, 9, n_main, n_plain, k }
mnum! { rm_fluidchannel_shields_parameter_u, rm_fluidchannel_shields_parameter_f32_u, uncertain_sediment::shields_parameter_propagate, 5, shear_stress, sediment_density, water_density, grain_diameter, g }
mnum! { rm_fluidchannel_critical_shear_stress_u, rm_fluidchannel_critical_shear_stress_f32_u, uncertain_sediment::critical_shear_stress_propagate, 5, critical_shields, sediment_density, water_density, grain_diameter, g }
mnum! { rm_fluidchannel_bedload_mpm_u, rm_fluidchannel_bedload_mpm_f32_u, uncertain_sediment::bedload_mpm_propagate, 6, shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g }
mnum! { rm_fluidchannel_bedload_eb_u, rm_fluidchannel_bedload_eb_f32_u, uncertain_sediment::bedload_eb_propagate, 7, shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity }
