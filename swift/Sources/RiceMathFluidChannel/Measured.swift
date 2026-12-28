// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidChannel

/// BEGIN MEASURED CALLS (tools/gen_capi_measured.py)
public func flowArea(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_flow_area_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_flow_area_f32_u.
public func flowArea(_ section: MeasuredSectionF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_flow_area_f32_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_wetted_perimeter_u.
public func wettedPerimeter(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_wetted_perimeter_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_wetted_perimeter_f32_u.
public func wettedPerimeter(_ section: MeasuredSectionF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_wetted_perimeter_f32_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_top_width_u.
public func topWidth(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_top_width_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_top_width_f32_u.
public func topWidth(_ section: MeasuredSectionF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_top_width_f32_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_hydraulic_radius_u.
public func hydraulicRadius(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_hydraulic_radius_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_hydraulic_radius_f32_u.
public func hydraulicRadius(_ section: MeasuredSectionF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_hydraulic_radius_f32_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_centroid_depth_u.
public func centroidDepth(_ section: MeasuredSection, depth: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_centroid_depth_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_centroid_depth_f32_u.
public func centroidDepth(_ section: MeasuredSectionF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_centroid_depth_f32_u(&c_section, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_specific_energy_u.
public func specificEnergy(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_energy_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_specific_energy_f32_u.
public func specificEnergy(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_energy_f32_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_specific_force_u.
public func specificForce(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_force_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_specific_force_f32_u.
public func specificForce(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_force_f32_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_sequent_depth_u.
public func sequentDepth(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_sequent_depth_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_sequent_depth_f32_u.
public func sequentDepth(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_sequent_depth_f32_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_froude_number_u.
public func froudeNumber(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_froude_number_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_froude_number_f32_u.
public func froudeNumber(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_froude_number_f32_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_energy_discharge_u.
public func energyDischarge(_ section: MeasuredSection, depth: Measured, energy: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_energy_discharge_u(&c_section, depth.c, energy.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_energy_discharge_f32_u.
public func energyDischarge(_ section: MeasuredSectionF32, depth: MeasuredF32, energy: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_energy_discharge_f32_u(&c_section, depth.c, energy.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_alternate_depth_u.
public func alternateDepth(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_alternate_depth_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_alternate_depth_f32_u.
public func alternateDepth(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_alternate_depth_f32_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_jump_head_loss_u.
public func jumpHeadLoss(_ section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_jump_head_loss_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_jump_head_loss_f32_u.
public func jumpHeadLoss(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_jump_head_loss_f32_u(&c_section, depth.c, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_critical_depth_u.
public func criticalDepth(_ section: MeasuredSection, discharge: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_depth_u(&c_section, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_critical_depth_f32_u.
public func criticalDepth(_ section: MeasuredSectionF32, discharge: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_depth_f32_u(&c_section, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_minimum_specific_energy_u.
public func minimumSpecificEnergy(_ section: MeasuredSection, discharge: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_minimum_specific_energy_u(&c_section, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_minimum_specific_energy_f32_u.
public func minimumSpecificEnergy(_ section: MeasuredSectionF32, discharge: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_minimum_specific_energy_f32_u(&c_section, discharge.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_max_discharge_at_energy_u.
public func maxDischargeAtEnergy(_ section: MeasuredSection, energy: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_max_discharge_at_energy_u(&c_section, energy.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_max_discharge_at_energy_f32_u.
public func maxDischargeAtEnergy(_ section: MeasuredSectionF32, energy: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_max_discharge_at_energy_f32_u(&c_section, energy.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_manning_discharge_u.
public func manningDischarge(_ section: MeasuredSection, depth: Measured, n: Measured, slope: Measured, k: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_discharge_u(&c_section, depth.c, n.c, slope.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_manning_discharge_f32_u.
public func manningDischarge(_ section: MeasuredSectionF32, depth: MeasuredF32, n: MeasuredF32, slope: MeasuredF32, k: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_discharge_f32_u(&c_section, depth.c, n.c, slope.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_chezy_discharge_u.
public func chezyDischarge(_ section: MeasuredSection, depth: Measured, c: Measured, slope: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_discharge_u(&c_section, depth.c, c.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_chezy_discharge_f32_u.
public func chezyDischarge(_ section: MeasuredSectionF32, depth: MeasuredF32, c: MeasuredF32, slope: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_discharge_f32_u(&c_section, depth.c, c.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_critical_slope_u.
public func criticalSlope(_ section: MeasuredSection, discharge: Measured, n: Measured, k: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_slope_u(&c_section, discharge.c, n.c, k.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_critical_slope_f32_u.
public func criticalSlope(_ section: MeasuredSectionF32, discharge: MeasuredF32, n: MeasuredF32, k: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_slope_f32_u(&c_section, discharge.c, n.c, k.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_manning_roughness_u.
public func manningRoughness(_ section: MeasuredSection, depth: Measured, discharge: Measured, slope: Measured, k: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_roughness_u(&c_section, depth.c, discharge.c, slope.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_manning_roughness_f32_u.
public func manningRoughness(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, slope: MeasuredF32, k: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_roughness_f32_u(&c_section, depth.c, discharge.c, slope.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_chezy_coefficient_u.
public func chezyCoefficient(_ section: MeasuredSection, depth: Measured, discharge: Measured, slope: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_coefficient_u(&c_section, depth.c, discharge.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_chezy_coefficient_f32_u.
public func chezyCoefficient(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, slope: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_coefficient_f32_u(&c_section, depth.c, discharge.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_mean_boundary_shear_stress_u.
public func meanBoundaryShearStress(_ section: MeasuredSection, depth: Measured, slope: Measured, density: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_mean_boundary_shear_stress_u(&c_section, depth.c, slope.c, density.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_mean_boundary_shear_stress_f32_u.
public func meanBoundaryShearStress(_ section: MeasuredSectionF32, depth: MeasuredF32, slope: MeasuredF32, density: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_mean_boundary_shear_stress_f32_u(&c_section, depth.c, slope.c, density.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_friction_slope_u.
public func frictionSlope(_ section: MeasuredSection, depth: Measured, discharge: Measured, n: Measured, k: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_friction_slope_u(&c_section, depth.c, discharge.c, n.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_friction_slope_f32_u.
public func frictionSlope(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, n: MeasuredF32, k: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_friction_slope_f32_u(&c_section, depth.c, discharge.c, n.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_gvf_slope_u.
public func gvfSlope(_ section: MeasuredSection, depth: Measured, discharge: Measured, n: Measured, slope: Measured, k: Measured, g: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_gvf_slope_u(&c_section, depth.c, discharge.c, n.c, slope.c, k.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_gvf_slope_f32_u.
public func gvfSlope(_ section: MeasuredSectionF32, depth: MeasuredF32, discharge: MeasuredF32, n: MeasuredF32, slope: MeasuredF32, k: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_gvf_slope_f32_u(&c_section, depth.c, discharge.c, n.c, slope.c, k.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_normal_depth_u.
public func normalDepth(_ section: MeasuredSection, discharge: Measured, n: Measured, slope: Measured, k: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_normal_depth_u(&c_section, discharge.c, n.c, slope.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_normal_depth_f32_u.
public func normalDepth(_ section: MeasuredSectionF32, discharge: MeasuredF32, n: MeasuredF32, slope: MeasuredF32, k: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_normal_depth_f32_u(&c_section, discharge.c, n.c, slope.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_chezy_normal_depth_u.
public func chezyNormalDepth(_ section: MeasuredSection, discharge: Measured, c: Measured, slope: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_normal_depth_u(&c_section, discharge.c, c.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_chezy_normal_depth_f32_u.
public func chezyNormalDepth(_ section: MeasuredSectionF32, discharge: MeasuredF32, c: MeasuredF32, slope: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_normal_depth_f32_u(&c_section, discharge.c, c.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_standard_step_depth_u.
public func standardStepDepth(_ section: MeasuredSection, _ reach: MeasuredReach, depth: Measured, dx: Measured) throws -> MeasuredResult {
    var c_section = section.c
    var c_reach = reach.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_standard_step_depth_u(&c_section, &c_reach, depth.c, dx.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_standard_step_depth_f32_u.
public func standardStepDepth(_ section: MeasuredSectionF32, _ reach: MeasuredReachF32, depth: MeasuredF32, dx: MeasuredF32) throws -> MeasuredResultF32 {
    var c_section = section.c
    var c_reach = reach.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_standard_step_depth_f32_u(&c_section, &c_reach, depth.c, dx.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_culvert_full_flow_loss_u.
public func culvertFullFlowLoss(_ culvert: MeasuredCulvert, discharge: Measured, k: Measured, g: Measured) throws -> MeasuredResult {
    var c_culvert = culvert.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_loss_u(&c_culvert, discharge.c, k.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_culvert_full_flow_loss_f32_u.
public func culvertFullFlowLoss(_ culvert: MeasuredCulvertF32, discharge: MeasuredF32, k: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_culvert = culvert.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_loss_f32_u(&c_culvert, discharge.c, k.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_culvert_full_flow_discharge_u.
public func culvertFullFlowDischarge(_ culvert: MeasuredCulvert, loss: Measured, k: Measured, g: Measured) throws -> MeasuredResult {
    var c_culvert = culvert.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_discharge_u(&c_culvert, loss.c, k.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_culvert_full_flow_discharge_f32_u.
public func culvertFullFlowDischarge(_ culvert: MeasuredCulvertF32, loss: MeasuredF32, k: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var c_culvert = culvert.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_discharge_f32_u(&c_culvert, loss.c, k.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_culvert_outlet_control_headwater_u.
public func culvertOutletControlHeadwater(_ culvert: MeasuredCulvert, discharge: Measured, k: Measured, g: Measured, outletDepth: Measured, slope: Measured) throws -> MeasuredResult {
    var c_culvert = culvert.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_headwater_u(&c_culvert, discharge.c, k.c, g.c, outletDepth.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_culvert_outlet_control_headwater_f32_u.
public func culvertOutletControlHeadwater(_ culvert: MeasuredCulvertF32, discharge: MeasuredF32, k: MeasuredF32, g: MeasuredF32, outletDepth: MeasuredF32, slope: MeasuredF32) throws -> MeasuredResultF32 {
    var c_culvert = culvert.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_headwater_f32_u(&c_culvert, discharge.c, k.c, g.c, outletDepth.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_culvert_outlet_control_discharge_u.
public func culvertOutletControlDischarge(_ culvert: MeasuredCulvert, headwater: Measured, k: Measured, g: Measured, outletDepth: Measured, slope: Measured) throws -> MeasuredResult {
    var c_culvert = culvert.c
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_discharge_u(&c_culvert, headwater.c, k.c, g.c, outletDepth.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_culvert_outlet_control_discharge_f32_u.
public func culvertOutletControlDischarge(_ culvert: MeasuredCulvertF32, headwater: MeasuredF32, k: MeasuredF32, g: MeasuredF32, outletDepth: MeasuredF32, slope: MeasuredF32) throws -> MeasuredResultF32 {
    var c_culvert = culvert.c
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_discharge_f32_u(&c_culvert, headwater.c, k.c, g.c, outletDepth.c, slope.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_rectangular_weir_discharge_u.
public func rectangularWeirDischarge(width: Measured, head: Measured, cd: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_discharge_u(width.c, head.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_rectangular_weir_discharge_f32_u.
public func rectangularWeirDischarge(width: MeasuredF32, head: MeasuredF32, cd: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_discharge_f32_u(width.c, head.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_v_notch_weir_discharge_u.
public func vNotchWeirDischarge(angle: Measured, head: Measured, cd: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_discharge_u(angle.c, head.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_v_notch_weir_discharge_f32_u.
public func vNotchWeirDischarge(angle: MeasuredF32, head: MeasuredF32, cd: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_discharge_f32_u(angle.c, head.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_broad_crested_weir_discharge_u.
public func broadCrestedWeirDischarge(width: Measured, head: Measured, cd: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_broad_crested_weir_discharge_u(width.c, head.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_broad_crested_weir_discharge_f32_u.
public func broadCrestedWeirDischarge(width: MeasuredF32, head: MeasuredF32, cd: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_broad_crested_weir_discharge_f32_u(width.c, head.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_rectangular_weir_head_u.
public func rectangularWeirHead(width: Measured, discharge: Measured, cd: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_head_u(width.c, discharge.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_rectangular_weir_head_f32_u.
public func rectangularWeirHead(width: MeasuredF32, discharge: MeasuredF32, cd: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_head_f32_u(width.c, discharge.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_trapezoidal_weir_discharge_u.
public func trapezoidalWeirDischarge(width: Measured, sideSlope: Measured, head: Measured, cd: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_discharge_u(width.c, sideSlope.c, head.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_trapezoidal_weir_discharge_f32_u.
public func trapezoidalWeirDischarge(width: MeasuredF32, sideSlope: MeasuredF32, head: MeasuredF32, cd: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_discharge_f32_u(width.c, sideSlope.c, head.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_trapezoidal_weir_head_u.
public func trapezoidalWeirHead(width: Measured, sideSlope: Measured, discharge: Measured, cd: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_head_u(width.c, sideSlope.c, discharge.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_trapezoidal_weir_head_f32_u.
public func trapezoidalWeirHead(width: MeasuredF32, sideSlope: MeasuredF32, discharge: MeasuredF32, cd: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_head_f32_u(width.c, sideSlope.c, discharge.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_v_notch_weir_head_u.
public func vNotchWeirHead(angle: Measured, discharge: Measured, cd: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_head_u(angle.c, discharge.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_v_notch_weir_head_f32_u.
public func vNotchWeirHead(angle: MeasuredF32, discharge: MeasuredF32, cd: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_head_f32_u(angle.c, discharge.c, cd.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_parabola_area_u.
public func parabolaArea(c: Measured, depth: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_area_u(c.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_parabola_area_f32_u.
public func parabolaArea(c: MeasuredF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_area_f32_u(c.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_parabola_wetted_perimeter_u.
public func parabolaWettedPerimeter(c: Measured, depth: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_wetted_perimeter_u(c.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_parabola_wetted_perimeter_f32_u.
public func parabolaWettedPerimeter(c: MeasuredF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_wetted_perimeter_f32_u(c.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_parabola_top_width_u.
public func parabolaTopWidth(c: Measured, depth: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_top_width_u(c.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_parabola_top_width_f32_u.
public func parabolaTopWidth(c: MeasuredF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_top_width_f32_u(c.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_parabola_hydraulic_radius_u.
public func parabolaHydraulicRadius(c: Measured, depth: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_hydraulic_radius_u(c.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_parabola_hydraulic_radius_f32_u.
public func parabolaHydraulicRadius(c: MeasuredF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_hydraulic_radius_f32_u(c.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_compound_flow_area_u.
public func compoundFlowArea(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_flow_area_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_compound_flow_area_f32_u.
public func compoundFlowArea(bottomWidth: MeasuredF32, sideSlope: MeasuredF32, bankHeight: MeasuredF32, leftWidth: MeasuredF32, rightWidth: MeasuredF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_flow_area_f32_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_compound_wetted_perimeter_u.
public func compoundWettedPerimeter(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_wetted_perimeter_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_compound_wetted_perimeter_f32_u.
public func compoundWettedPerimeter(bottomWidth: MeasuredF32, sideSlope: MeasuredF32, bankHeight: MeasuredF32, leftWidth: MeasuredF32, rightWidth: MeasuredF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_wetted_perimeter_f32_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_compound_top_width_u.
public func compoundTopWidth(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_top_width_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_compound_top_width_f32_u.
public func compoundTopWidth(bottomWidth: MeasuredF32, sideSlope: MeasuredF32, bankHeight: MeasuredF32, leftWidth: MeasuredF32, rightWidth: MeasuredF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_top_width_f32_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_compound_hydraulic_radius_u.
public func compoundHydraulicRadius(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_hydraulic_radius_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_compound_hydraulic_radius_f32_u.
public func compoundHydraulicRadius(bottomWidth: MeasuredF32, sideSlope: MeasuredF32, bankHeight: MeasuredF32, leftWidth: MeasuredF32, rightWidth: MeasuredF32, depth: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_hydraulic_radius_f32_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_compound_conveyance_dcm_u.
public func compoundConveyanceDcm(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured, nMain: Measured, nPlain: Measured, k: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_dcm_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, nMain.c, nPlain.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_compound_conveyance_dcm_f32_u.
public func compoundConveyanceDcm(bottomWidth: MeasuredF32, sideSlope: MeasuredF32, bankHeight: MeasuredF32, leftWidth: MeasuredF32, rightWidth: MeasuredF32, depth: MeasuredF32, nMain: MeasuredF32, nPlain: MeasuredF32, k: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_dcm_f32_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, nMain.c, nPlain.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_compound_conveyance_scm_u.
public func compoundConveyanceScm(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured, nMain: Measured, nPlain: Measured, k: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_scm_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, nMain.c, nPlain.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_compound_conveyance_scm_f32_u.
public func compoundConveyanceScm(bottomWidth: MeasuredF32, sideSlope: MeasuredF32, bankHeight: MeasuredF32, leftWidth: MeasuredF32, rightWidth: MeasuredF32, depth: MeasuredF32, nMain: MeasuredF32, nPlain: MeasuredF32, k: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_scm_f32_u(bottomWidth.c, sideSlope.c, bankHeight.c, leftWidth.c, rightWidth.c, depth.c, nMain.c, nPlain.c, k.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_shields_parameter_u.
public func shieldsParameter(shearStress: Measured, sedimentDensity: Measured, waterDensity: Measured, grainDiameter: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_shields_parameter_u(shearStress.c, sedimentDensity.c, waterDensity.c, grainDiameter.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_shields_parameter_f32_u.
public func shieldsParameter(shearStress: MeasuredF32, sedimentDensity: MeasuredF32, waterDensity: MeasuredF32, grainDiameter: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_shields_parameter_f32_u(shearStress.c, sedimentDensity.c, waterDensity.c, grainDiameter.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_critical_shear_stress_u.
public func criticalShearStress(criticalShields: Measured, sedimentDensity: Measured, waterDensity: Measured, grainDiameter: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_shear_stress_u(criticalShields.c, sedimentDensity.c, waterDensity.c, grainDiameter.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_critical_shear_stress_f32_u.
public func criticalShearStress(criticalShields: MeasuredF32, sedimentDensity: MeasuredF32, waterDensity: MeasuredF32, grainDiameter: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_shear_stress_f32_u(criticalShields.c, sedimentDensity.c, waterDensity.c, grainDiameter.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_bedload_mpm_u.
public func bedloadMpm(shearStress: Measured, criticalShields: Measured, sedimentDensity: Measured, waterDensity: Measured, grainDiameter: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_mpm_u(shearStress.c, criticalShields.c, sedimentDensity.c, waterDensity.c, grainDiameter.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_bedload_mpm_f32_u.
public func bedloadMpm(shearStress: MeasuredF32, criticalShields: MeasuredF32, sedimentDensity: MeasuredF32, waterDensity: MeasuredF32, grainDiameter: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_mpm_f32_u(shearStress.c, criticalShields.c, sedimentDensity.c, waterDensity.c, grainDiameter.c, g.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call rm_fluidchannel_bedload_eb_u.
public func bedloadEb(shearStress: Measured, criticalShields: Measured, sedimentDensity: Measured, waterDensity: Measured, grainDiameter: Measured, g: Measured, viscosity: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_eb_u(shearStress.c, criticalShields.c, sedimentDensity.c, waterDensity.c, grainDiameter.c, g.c, viscosity.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call rm_fluidchannel_bedload_eb_f32_u.
public func bedloadEb(shearStress: MeasuredF32, criticalShields: MeasuredF32, sedimentDensity: MeasuredF32, waterDensity: MeasuredF32, grainDiameter: MeasuredF32, g: MeasuredF32, viscosity: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_eb_f32_u(shearStress.c, criticalShields.c, sedimentDensity.c, waterDensity.c, grainDiameter.c, g.c, viscosity.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}
