// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidChannel

/// Manning discharge in volume/time units.
public func manningDischarge(_ section: Section, depth: Double, n: Double, slope: Double, k: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_discharge(&c_section, depth, n, slope, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_manning_discharge_f32.
public func manningDischarge(_ section: SectionF32, depth: Float, n: Float, slope: Float, k: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_discharge_f32(&c_section, depth, n, slope, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Chezy discharge in volume/time units.
public func chezyDischarge(_ section: Section, depth: Double, c: Double, slope: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_discharge(&c_section, depth, c, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_chezy_discharge_f32.
public func chezyDischarge(_ section: SectionF32, depth: Float, c: Float, slope: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_discharge_f32(&c_section, depth, c, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Dimensionless critical bed slope.
public func criticalSlope(_ section: Section, discharge: Double, n: Double, k: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_slope(&c_section, discharge, n, k, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_critical_slope_f32.
public func criticalSlope(_ section: SectionF32, discharge: Float, n: Float, k: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_slope_f32(&c_section, discharge, n, k, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Manning normal depth in length units.
public func normalDepth(_ section: Section, discharge: Double, n: Double, slope: Double, k: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_normal_depth(&c_section, discharge, n, slope, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_normal_depth_f32.
public func normalDepth(_ section: SectionF32, discharge: Float, n: Float, slope: Float, k: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_normal_depth_f32(&c_section, discharge, n, slope, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Chezy normal depth in length units.
public func chezyNormalDepth(_ section: Section, discharge: Double, c: Double, slope: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_normal_depth(&c_section, discharge, c, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_chezy_normal_depth_f32.
public func chezyNormalDepth(_ section: SectionF32, discharge: Float, c: Float, slope: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_normal_depth_f32(&c_section, discharge, c, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Dimensionless Manning friction slope.
public func frictionSlope(_ section: Section, depth: Double, discharge: Double, n: Double, k: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_friction_slope(&c_section, depth, discharge, n, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_friction_slope_f32.
public func frictionSlope(_ section: SectionF32, depth: Float, discharge: Float, n: Float, k: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_friction_slope_f32(&c_section, depth, discharge, n, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Dimensionless depth gradient along the flow.
public func gvfSlope(_ section: Section, depth: Double, discharge: Double, n: Double, slope: Double, k: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_gvf_slope(&c_section, depth, discharge, n, slope, k, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_gvf_slope_f32.
public func gvfSlope(_ section: SectionF32, depth: Float, discharge: Float, n: Float, slope: Float, k: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_gvf_slope_f32(&c_section, depth, discharge, n, slope, k, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Standard-step depth in length units.
public func standardStepDepth(_ section: Section, _ reach: Reach, depth: Double, dx: Double) throws -> Double {
    var c_section = section.c
    var c_reach = reach.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_standard_step_depth(&c_section, &c_reach, depth, dx, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_standard_step_depth_f32.
public func standardStepDepth(_ section: SectionF32, _ reach: ReachF32, depth: Float, dx: Float) throws -> Float {
    var c_section = section.c
    var c_reach = reach.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_standard_step_depth_f32(&c_section, &c_reach, depth, dx, &out, &detail)
    try check(code, detail)
    return out
}

/// Direct-step profile length in length units; a circular profile above the diameter returns code 1 alone with detail field depth.
public func directStepLength(_ section: Section, _ reach: Reach, depthStart: Double, depthEnd: Double, steps: UInt32) throws -> Double {
    var c_section = section.c
    var c_reach = reach.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_direct_step_length(&c_section, &c_reach, depthStart, depthEnd, steps, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_direct_step_length_f32.
public func directStepLength(_ section: SectionF32, _ reach: ReachF32, depthStart: Float, depthEnd: Float, steps: UInt32) throws -> Float {
    var c_section = section.c
    var c_reach = reach.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_direct_step_length_f32(&c_section, &c_reach, depthStart, depthEnd, steps, &out, &detail)
    try check(code, detail)
    return out
}

/// Full-barrel culvert head loss in length units.
public func culvertFullFlowLoss(_ culvert: Culvert, discharge: Double, k: Double, g: Double) throws -> Double {
    var c_culvert = culvert.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_loss(&c_culvert, discharge, k, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_culvert_full_flow_loss_f32.
public func culvertFullFlowLoss(_ culvert: CulvertF32, discharge: Float, k: Float, g: Float) throws -> Float {
    var c_culvert = culvert.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_loss_f32(&c_culvert, discharge, k, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Full-barrel outlet-control headwater in length units above the inlet invert.
public func culvertOutletControlHeadwater(_ culvert: Culvert, discharge: Double, k: Double, g: Double, outletDepth: Double, slope: Double) throws -> Double {
    var c_culvert = culvert.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_headwater(&c_culvert, discharge, k, g, outletDepth, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_culvert_outlet_control_headwater_f32.
public func culvertOutletControlHeadwater(_ culvert: CulvertF32, discharge: Float, k: Float, g: Float, outletDepth: Float, slope: Float) throws -> Float {
    var c_culvert = culvert.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_headwater_f32(&c_culvert, discharge, k, g, outletDepth, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Flow area in squared length units.
public func flowArea(_ section: Section, depth: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_flow_area(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_flow_area_f32.
public func flowArea(_ section: SectionF32, depth: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_flow_area_f32(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Wetted perimeter in length units.
public func wettedPerimeter(_ section: Section, depth: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_wetted_perimeter(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_wetted_perimeter_f32.
public func wettedPerimeter(_ section: SectionF32, depth: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_wetted_perimeter_f32(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Top width in length units.
public func topWidth(_ section: Section, depth: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_top_width(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_top_width_f32.
public func topWidth(_ section: SectionF32, depth: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_top_width_f32(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Hydraulic radius in length units.
public func hydraulicRadius(_ section: Section, depth: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_hydraulic_radius(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_hydraulic_radius_f32.
public func hydraulicRadius(_ section: SectionF32, depth: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_hydraulic_radius_f32(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Centroid depth in length units.
public func centroidDepth(_ section: Section, depth: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_centroid_depth(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_centroid_depth_f32.
public func centroidDepth(_ section: SectionF32, depth: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_centroid_depth_f32(&c_section, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Dimensionless Froude number.
public func froudeNumber(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_froude_number(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_froude_number_f32.
public func froudeNumber(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_froude_number_f32(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Critical depth in length units.
public func criticalDepth(_ section: Section, discharge: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_depth(&c_section, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_critical_depth_f32.
public func criticalDepth(_ section: SectionF32, discharge: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_depth_f32(&c_section, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Specific energy in length units.
public func specificEnergy(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_energy(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_specific_energy_f32.
public func specificEnergy(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_energy_f32(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Alternate depth in length units.
public func alternateDepth(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_alternate_depth(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_alternate_depth_f32.
public func alternateDepth(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_alternate_depth_f32(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Specific force in cubed length units.
public func specificForce(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_force(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_specific_force_f32.
public func specificForce(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_force_f32(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Sequent depth in length units.
public func sequentDepth(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_sequent_depth(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_sequent_depth_f32.
public func sequentDepth(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_sequent_depth_f32(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Jump head loss in length units.
public func jumpHeadLoss(_ section: Section, depth: Double, discharge: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_jump_head_loss(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_jump_head_loss_f32.
public func jumpHeadLoss(_ section: SectionF32, depth: Float, discharge: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_jump_head_loss_f32(&c_section, depth, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Rectangular weir discharge in cubed length units per time.
public func rectangularWeirDischarge(width: Double, head: Double, cd: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_discharge(width, head, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_rectangular_weir_discharge_f32.
public func rectangularWeirDischarge(width: Float, head: Float, cd: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_discharge_f32(width, head, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// V-notch weir discharge in cubed length units per time; angle in radians.
public func vNotchWeirDischarge(angle: Double, head: Double, cd: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_discharge(angle, head, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_v_notch_weir_discharge_f32.
public func vNotchWeirDischarge(angle: Float, head: Float, cd: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_discharge_f32(angle, head, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Broad-crested weir discharge in cubed length units per time.
public func broadCrestedWeirDischarge(width: Double, head: Double, cd: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_broad_crested_weir_discharge(width, head, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_broad_crested_weir_discharge_f32.
public func broadCrestedWeirDischarge(width: Float, head: Float, cd: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_broad_crested_weir_discharge_f32(width, head, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Rectangular weir head in length units.
public func rectangularWeirHead(width: Double, discharge: Double, cd: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_head(width, discharge, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_rectangular_weir_head_f32.
public func rectangularWeirHead(width: Float, discharge: Float, cd: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_head_f32(width, discharge, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Full-barrel discharge in volume/time units.
public func culvertFullFlowDischarge(_ culvert: Culvert, loss: Double, k: Double, g: Double) throws -> Double {
    var c_culvert = culvert.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_discharge(&c_culvert, loss, k, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_culvert_full_flow_discharge_f32.
public func culvertFullFlowDischarge(_ culvert: CulvertF32, loss: Float, k: Float, g: Float) throws -> Float {
    var c_culvert = culvert.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_discharge_f32(&c_culvert, loss, k, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Outlet-control discharge in volume/time units.
public func culvertOutletControlDischarge(_ culvert: Culvert, headwater: Double, k: Double, g: Double, outletDepth: Double, slope: Double) throws -> Double {
    var c_culvert = culvert.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_discharge(&c_culvert, headwater, k, g, outletDepth, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_culvert_outlet_control_discharge_f32.
public func culvertOutletControlDischarge(_ culvert: CulvertF32, headwater: Float, k: Float, g: Float, outletDepth: Float, slope: Float) throws -> Float {
    var c_culvert = culvert.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_discharge_f32(&c_culvert, headwater, k, g, outletDepth, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Minimum specific energy in length units.
public func minimumSpecificEnergy(_ section: Section, discharge: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_minimum_specific_energy(&c_section, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_minimum_specific_energy_f32.
public func minimumSpecificEnergy(_ section: SectionF32, discharge: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_minimum_specific_energy_f32(&c_section, discharge, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Discharge at a given depth and energy.
public func energyDischarge(_ section: Section, depth: Double, energy: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_energy_discharge(&c_section, depth, energy, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_energy_discharge_f32.
public func energyDischarge(_ section: SectionF32, depth: Float, energy: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_energy_discharge_f32(&c_section, depth, energy, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Maximum discharge at a given energy.
public func maxDischargeAtEnergy(_ section: Section, energy: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_max_discharge_at_energy(&c_section, energy, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_max_discharge_at_energy_f32.
public func maxDischargeAtEnergy(_ section: SectionF32, energy: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_max_discharge_at_energy_f32(&c_section, energy, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Profile codes 1 through 12: M1 M2 M3 S1 S2 S3 C1 C3 H2 H3 A2 A3.
public func profileClass(_ section: Section, depth: Double, discharge: Double, n: Double, slope: Double, k: Double, g: Double) throws -> ProfileClass {
    var c_section = section.c
    var out: Int32 = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_profile_class(&c_section, depth, discharge, n, slope, k, g, &out, &detail)
    try check(code, detail)
    return try ProfileClass.checked(out)
}

/// Call rm_fluidchannel_profile_class_f32.
public func profileClass(_ section: SectionF32, depth: Float, discharge: Float, n: Float, slope: Float, k: Float, g: Float) throws -> ProfileClass {
    var c_section = section.c
    var out: Int32 = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_profile_class_f32(&c_section, depth, discharge, n, slope, k, g, &out, &detail)
    try check(code, detail)
    return try ProfileClass.checked(out)
}

/// Depths at caller stations; partial outputs remain on a step error.
public func standardStepProfile(_ section: Section, _ reach: Reach, depth: Double, stations: [Double]) throws -> [Double] {
    var c_section = section.c
    var c_reach = reach.c
    var out = [Double](repeating: 0, count: stations.count)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_standard_step_profile(&c_section, &c_reach, depth, stations, stations.count, stations.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_standard_step_profile_f32.
public func standardStepProfile(_ section: SectionF32, _ reach: ReachF32, depth: Float, stations: [Float]) throws -> [Float] {
    var c_section = section.c
    var c_reach = reach.c
    var out = [Float](repeating: 0, count: stations.count)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_standard_step_profile_f32(&c_section, &c_reach, depth, stations, stations.count, stations.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Manning roughness.
public func manningRoughness(_ section: Section, depth: Double, discharge: Double, slope: Double, k: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_roughness(&c_section, depth, discharge, slope, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_manning_roughness_f32.
public func manningRoughness(_ section: SectionF32, depth: Float, discharge: Float, slope: Float, k: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_roughness_f32(&c_section, depth, discharge, slope, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Chezy coefficient.
public func chezyCoefficient(_ section: Section, depth: Double, discharge: Double, slope: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_coefficient(&c_section, depth, discharge, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_chezy_coefficient_f32.
public func chezyCoefficient(_ section: SectionF32, depth: Float, discharge: Float, slope: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_coefficient_f32(&c_section, depth, discharge, slope, &out, &detail)
    try check(code, detail)
    return out
}

/// Mean boundary shear stress.
public func meanBoundaryShearStress(_ section: Section, depth: Double, slope: Double, density: Double, g: Double) throws -> Double {
    var c_section = section.c
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_mean_boundary_shear_stress(&c_section, depth, slope, density, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_mean_boundary_shear_stress_f32.
public func meanBoundaryShearStress(_ section: SectionF32, depth: Float, slope: Float, density: Float, g: Float) throws -> Float {
    var c_section = section.c
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_mean_boundary_shear_stress_f32(&c_section, depth, slope, density, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Trapezoidal weir discharge.
public func trapezoidalWeirDischarge(width: Double, sideSlope: Double, head: Double, cd: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_discharge(width, sideSlope, head, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_trapezoidal_weir_discharge_f32.
public func trapezoidalWeirDischarge(width: Float, sideSlope: Float, head: Float, cd: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_discharge_f32(width, sideSlope, head, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Trapezoidal weir head.
public func trapezoidalWeirHead(width: Double, sideSlope: Double, discharge: Double, cd: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_head(width, sideSlope, discharge, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_trapezoidal_weir_head_f32.
public func trapezoidalWeirHead(width: Float, sideSlope: Float, discharge: Float, cd: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_head_f32(width, sideSlope, discharge, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// V-notch weir head.
public func vNotchWeirHead(angle: Double, discharge: Double, cd: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_head(angle, discharge, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_v_notch_weir_head_f32.
public func vNotchWeirHead(angle: Float, discharge: Float, cd: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_head_f32(angle, discharge, cd, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_parabola_area.
public func parabolaArea(c: Double, depth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_area(c, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_parabola_area_f32.
public func parabolaArea(c: Float, depth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_area_f32(c, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_parabola_wetted_perimeter.
public func parabolaWettedPerimeter(c: Double, depth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_wetted_perimeter(c, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_parabola_wetted_perimeter_f32.
public func parabolaWettedPerimeter(c: Float, depth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_wetted_perimeter_f32(c, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_parabola_top_width.
public func parabolaTopWidth(c: Double, depth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_top_width(c, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_parabola_top_width_f32.
public func parabolaTopWidth(c: Float, depth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_top_width_f32(c, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_parabola_hydraulic_radius.
public func parabolaHydraulicRadius(c: Double, depth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_hydraulic_radius(c, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_parabola_hydraulic_radius_f32.
public func parabolaHydraulicRadius(c: Float, depth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_hydraulic_radius_f32(c, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_flow_area.
public func compoundFlowArea(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_flow_area(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_flow_area_f32.
public func compoundFlowArea(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_flow_area_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_wetted_perimeter.
public func compoundWettedPerimeter(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_wetted_perimeter(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_wetted_perimeter_f32.
public func compoundWettedPerimeter(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_wetted_perimeter_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_top_width.
public func compoundTopWidth(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_top_width(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_top_width_f32.
public func compoundTopWidth(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_top_width_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_hydraulic_radius.
public func compoundHydraulicRadius(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_hydraulic_radius(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_hydraulic_radius_f32.
public func compoundHydraulicRadius(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_hydraulic_radius_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_conveyance_dcm.
public func compoundConveyanceDcm(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double, nMain: Double, nPlain: Double, k: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_dcm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_conveyance_dcm_f32.
public func compoundConveyanceDcm(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float, nMain: Float, nPlain: Float, k: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_dcm_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_conveyance_scm.
public func compoundConveyanceScm(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double, nMain: Double, nPlain: Double, k: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_scm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_compound_conveyance_scm_f32.
public func compoundConveyanceScm(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float, nMain: Float, nPlain: Float, k: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_scm_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_shields_parameter.
public func shieldsParameter(shearStress: Double, sedimentDensity: Double, waterDensity: Double, grainDiameter: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_shields_parameter(shearStress, sedimentDensity, waterDensity, grainDiameter, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_shields_parameter_f32.
public func shieldsParameter(shearStress: Float, sedimentDensity: Float, waterDensity: Float, grainDiameter: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_shields_parameter_f32(shearStress, sedimentDensity, waterDensity, grainDiameter, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_critical_shear_stress.
public func criticalShearStress(criticalShields: Double, sedimentDensity: Double, waterDensity: Double, grainDiameter: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_shear_stress(criticalShields, sedimentDensity, waterDensity, grainDiameter, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_critical_shear_stress_f32.
public func criticalShearStress(criticalShields: Float, sedimentDensity: Float, waterDensity: Float, grainDiameter: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_shear_stress_f32(criticalShields, sedimentDensity, waterDensity, grainDiameter, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_bedload_mpm.
public func bedloadMpm(shearStress: Double, criticalShields: Double, sedimentDensity: Double, waterDensity: Double, grainDiameter: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_mpm(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_bedload_mpm_f32.
public func bedloadMpm(shearStress: Float, criticalShields: Float, sedimentDensity: Float, waterDensity: Float, grainDiameter: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_mpm_f32(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_bedload_eb.
public func bedloadEb(shearStress: Double, criticalShields: Double, sedimentDensity: Double, waterDensity: Double, grainDiameter: Double, g: Double, viscosity: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_eb(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity, &out, &detail)
    try check(code, detail)
    return out
}

/// Call rm_fluidchannel_bedload_eb_f32.
public func bedloadEb(shearStress: Float, criticalShields: Float, sedimentDensity: Float, waterDensity: Float, grainDiameter: Float, g: Float, viscosity: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_eb_f32(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity, &out, &detail)
    try check(code, detail)
    return out
}
