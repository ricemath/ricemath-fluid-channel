// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
@file:JvmName("Wrappers")

package com.ricemath.fluidchannel.kotlin

import com.ricemath.fluidchannel.Culvert
import com.ricemath.fluidchannel.FluidChannel
import com.ricemath.fluidchannel.Measured
import com.ricemath.fluidchannel.MeasuredCulvert
import com.ricemath.fluidchannel.MeasuredReach
import com.ricemath.fluidchannel.MeasuredSection
import com.ricemath.fluidchannel.ProfileClass
import com.ricemath.fluidchannel.Reach
import com.ricemath.fluidchannel.Section

// C: rm_fluidchannel_version
/**
 * Open-channel hydraulics: one method for each function of the C library. <p>Each function has a binary64 form (arguments of type `double`) and a binary32 form (arguments of type `float`). Use one consistent set of units in each call. Each method throws [FluidChannelException] when the library rejects an input.</p> / public final class FluidChannel { private FluidChannel() { } /** Returns the version of the C library.
 *
 * @return the version text
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun version(
): String =
    FluidChannel.version()

// C: rm_fluidchannel_manning_discharge
/**
 * Manning discharge in volume per unit of time.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param n Manning roughness, above 0
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun manningDischarge(
    section: Section,
    depth: Double,
    n: Double,
    slope: Double,
    k: Double = 1.0,
): Double =
    FluidChannel.manningDischarge(section, depth, n, slope, k)

// C: rm_fluidchannel_manning_discharge_f32
/**
 * Manning discharge in volume per unit of time. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param n Manning roughness, above 0
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun manningDischarge(
    section: Section,
    depth: Float,
    n: Float,
    slope: Float,
    k: Float = 1.0f,
): Float =
    FluidChannel.manningDischarge(section, depth, n, slope, k)

// C: rm_fluidchannel_chezy_discharge
/**
 * Chezy discharge in volume per unit of time.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param c Chezy coefficient
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyDischarge(
    section: Section,
    depth: Double,
    c: Double,
    slope: Double,
): Double =
    FluidChannel.chezyDischarge(section, depth, c, slope)

// C: rm_fluidchannel_chezy_discharge_f32
/**
 * Chezy discharge in volume per unit of time. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param c Chezy coefficient
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyDischarge(
    section: Section,
    depth: Float,
    c: Float,
    slope: Float,
): Float =
    FluidChannel.chezyDischarge(section, depth, c, slope)

// C: rm_fluidchannel_critical_slope
/**
 * Dimensionless critical bed slope.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalSlope(
    section: Section,
    discharge: Double,
    n: Double,
    k: Double = 1.0,
    g: Double = 9.80665,
): Double =
    FluidChannel.criticalSlope(section, discharge, n, k, g)

// C: rm_fluidchannel_critical_slope_f32
/**
 * Dimensionless critical bed slope. Binary32 form.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalSlope(
    section: Section,
    discharge: Float,
    n: Float,
    k: Float = 1.0f,
    g: Float = 9.80665f,
): Float =
    FluidChannel.criticalSlope(section, discharge, n, k, g)

// C: rm_fluidchannel_normal_depth
/**
 * Manning normal depth in length units.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun normalDepth(
    section: Section,
    discharge: Double,
    n: Double,
    slope: Double,
    k: Double = 1.0,
): Double =
    FluidChannel.normalDepth(section, discharge, n, slope, k)

// C: rm_fluidchannel_normal_depth_f32
/**
 * Manning normal depth in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun normalDepth(
    section: Section,
    discharge: Float,
    n: Float,
    slope: Float,
    k: Float = 1.0f,
): Float =
    FluidChannel.normalDepth(section, discharge, n, slope, k)

// C: rm_fluidchannel_chezy_normal_depth
/**
 * Chezy normal depth in length units.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param c Chezy coefficient
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyNormalDepth(
    section: Section,
    discharge: Double,
    c: Double,
    slope: Double,
): Double =
    FluidChannel.chezyNormalDepth(section, discharge, c, slope)

// C: rm_fluidchannel_chezy_normal_depth_f32
/**
 * Chezy normal depth in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param c Chezy coefficient
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyNormalDepth(
    section: Section,
    discharge: Float,
    c: Float,
    slope: Float,
): Float =
    FluidChannel.chezyNormalDepth(section, discharge, c, slope)

// C: rm_fluidchannel_friction_slope
/**
 * Dimensionless Manning friction slope.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun frictionSlope(
    section: Section,
    depth: Double,
    discharge: Double,
    n: Double,
    k: Double = 1.0,
): Double =
    FluidChannel.frictionSlope(section, depth, discharge, n, k)

// C: rm_fluidchannel_friction_slope_f32
/**
 * Dimensionless Manning friction slope. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun frictionSlope(
    section: Section,
    depth: Float,
    discharge: Float,
    n: Float,
    k: Float = 1.0f,
): Float =
    FluidChannel.frictionSlope(section, depth, discharge, n, k)

// C: rm_fluidchannel_gvf_slope
/**
 * Dimensionless depth gradient along the flow.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun gvfSlope(
    section: Section,
    depth: Double,
    discharge: Double,
    n: Double,
    slope: Double,
    k: Double = 1.0,
    g: Double = 9.80665,
): Double =
    FluidChannel.gvfSlope(section, depth, discharge, n, slope, k, g)

// C: rm_fluidchannel_gvf_slope_f32
/**
 * Dimensionless depth gradient along the flow. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun gvfSlope(
    section: Section,
    depth: Float,
    discharge: Float,
    n: Float,
    slope: Float,
    k: Float = 1.0f,
    g: Float = 9.80665f,
): Float =
    FluidChannel.gvfSlope(section, depth, discharge, n, slope, k, g)

// C: rm_fluidchannel_standard_step_depth
/**
 * Standard-step depth in length units.
 *
 * @param section the channel shape
 * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
 * @param depth water depth, in length units
 * @param dx distance to the next station, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun standardStepDepth(
    section: Section,
    reach: Reach,
    depth: Double,
    dx: Double,
): Double =
    FluidChannel.standardStepDepth(section, reach, depth, dx)

// C: rm_fluidchannel_standard_step_depth_f32
/**
 * Standard-step depth in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
 * @param depth water depth, in length units
 * @param dx distance to the next station, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun standardStepDepth(
    section: Section,
    reach: Reach,
    depth: Float,
    dx: Float,
): Float =
    FluidChannel.standardStepDepth(section, reach, depth, dx)

// C: rm_fluidchannel_direct_step_length
/**
 * Direct-step profile length in length units.
 *
 * @param section the channel shape
 * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
 * @param depthStart start depth, in length units
 * @param depthEnd end depth, in length units
 * @param steps number of equal depth steps, at least 1
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun directStepLength(
    section: Section,
    reach: Reach,
    depthStart: Double,
    depthEnd: Double,
    steps: Int,
): Double =
    FluidChannel.directStepLength(section, reach, depthStart, depthEnd, steps)

// C: rm_fluidchannel_direct_step_length_f32
/**
 * Direct-step profile length in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
 * @param depthStart start depth, in length units
 * @param depthEnd end depth, in length units
 * @param steps number of equal depth steps, at least 1
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun directStepLength(
    section: Section,
    reach: Reach,
    depthStart: Float,
    depthEnd: Float,
    steps: Int,
): Float =
    FluidChannel.directStepLength(section, reach, depthStart, depthEnd, steps)

// C: rm_fluidchannel_culvert_full_flow_loss
/**
 * Full-barrel culvert head loss in length units.
 *
 * @param culvert the culvert
 * @param discharge discharge, in volume per unit of time
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertFullFlowLoss(
    culvert: Culvert,
    discharge: Double,
    k: Double = 1.0,
    g: Double = 9.80665,
): Double =
    FluidChannel.culvertFullFlowLoss(culvert, discharge, k, g)

// C: rm_fluidchannel_culvert_full_flow_loss_f32
/**
 * Full-barrel culvert head loss in length units. Binary32 form.
 *
 * @param culvert the culvert
 * @param discharge discharge, in volume per unit of time
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertFullFlowLoss(
    culvert: Culvert,
    discharge: Float,
    k: Float = 1.0f,
    g: Float = 9.80665f,
): Float =
    FluidChannel.culvertFullFlowLoss(culvert, discharge, k, g)

// C: rm_fluidchannel_culvert_outlet_control_headwater
/**
 * Outlet-control headwater in length units above the inlet invert.
 *
 * @param culvert the culvert
 * @param discharge discharge, in volume per unit of time
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @param outletDepth water depth at the outlet, in length units
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertOutletControlHeadwater(
    culvert: Culvert,
    discharge: Double,
    k: Double = 1.0,
    g: Double = 9.80665,
    outletDepth: Double,
    slope: Double,
): Double =
    FluidChannel.culvertOutletControlHeadwater(culvert, discharge, k, g, outletDepth, slope)

// C: rm_fluidchannel_culvert_outlet_control_headwater_f32
/**
 * Outlet-control headwater in length units above the inlet invert. Binary32 form.
 *
 * @param culvert the culvert
 * @param discharge discharge, in volume per unit of time
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @param outletDepth water depth at the outlet, in length units
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertOutletControlHeadwater(
    culvert: Culvert,
    discharge: Float,
    k: Float = 1.0f,
    g: Float = 9.80665f,
    outletDepth: Float,
    slope: Float,
): Float =
    FluidChannel.culvertOutletControlHeadwater(culvert, discharge, k, g, outletDepth, slope)

// C: rm_fluidchannel_flow_area
/**
 * Flow area in squared length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun flowArea(
    section: Section,
    depth: Double,
): Double =
    FluidChannel.flowArea(section, depth)

// C: rm_fluidchannel_flow_area_f32
/**
 * Flow area in squared length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun flowArea(
    section: Section,
    depth: Float,
): Float =
    FluidChannel.flowArea(section, depth)

// C: rm_fluidchannel_wetted_perimeter
/**
 * Wetted perimeter in length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun wettedPerimeter(
    section: Section,
    depth: Double,
): Double =
    FluidChannel.wettedPerimeter(section, depth)

// C: rm_fluidchannel_wetted_perimeter_f32
/**
 * Wetted perimeter in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun wettedPerimeter(
    section: Section,
    depth: Float,
): Float =
    FluidChannel.wettedPerimeter(section, depth)

// C: rm_fluidchannel_top_width
/**
 * Top width in length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun topWidth(
    section: Section,
    depth: Double,
): Double =
    FluidChannel.topWidth(section, depth)

// C: rm_fluidchannel_top_width_f32
/**
 * Top width in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun topWidth(
    section: Section,
    depth: Float,
): Float =
    FluidChannel.topWidth(section, depth)

// C: rm_fluidchannel_hydraulic_radius
/**
 * Hydraulic radius in length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun hydraulicRadius(
    section: Section,
    depth: Double,
): Double =
    FluidChannel.hydraulicRadius(section, depth)

// C: rm_fluidchannel_hydraulic_radius_f32
/**
 * Hydraulic radius in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun hydraulicRadius(
    section: Section,
    depth: Float,
): Float =
    FluidChannel.hydraulicRadius(section, depth)

// C: rm_fluidchannel_centroid_depth
/**
 * Centroid depth in length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun centroidDepth(
    section: Section,
    depth: Double,
): Double =
    FluidChannel.centroidDepth(section, depth)

// C: rm_fluidchannel_centroid_depth_f32
/**
 * Centroid depth in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun centroidDepth(
    section: Section,
    depth: Float,
): Float =
    FluidChannel.centroidDepth(section, depth)

// C: rm_fluidchannel_froude_number
/**
 * Dimensionless Froude number.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun froudeNumber(
    section: Section,
    depth: Double,
    discharge: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.froudeNumber(section, depth, discharge, g)

// C: rm_fluidchannel_froude_number_f32
/**
 * Dimensionless Froude number. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun froudeNumber(
    section: Section,
    depth: Float,
    discharge: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.froudeNumber(section, depth, discharge, g)

// C: rm_fluidchannel_critical_depth
/**
 * Critical depth in length units.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalDepth(
    section: Section,
    discharge: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.criticalDepth(section, discharge, g)

// C: rm_fluidchannel_critical_depth_f32
/**
 * Critical depth in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalDepth(
    section: Section,
    discharge: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.criticalDepth(section, discharge, g)

// C: rm_fluidchannel_specific_energy
/**
 * Specific energy in length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun specificEnergy(
    section: Section,
    depth: Double,
    discharge: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.specificEnergy(section, depth, discharge, g)

// C: rm_fluidchannel_specific_energy_f32
/**
 * Specific energy in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun specificEnergy(
    section: Section,
    depth: Float,
    discharge: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.specificEnergy(section, depth, discharge, g)

// C: rm_fluidchannel_alternate_depth
/**
 * Alternate depth in length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun alternateDepth(
    section: Section,
    depth: Double,
    discharge: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.alternateDepth(section, depth, discharge, g)

// C: rm_fluidchannel_alternate_depth_f32
/**
 * Alternate depth in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun alternateDepth(
    section: Section,
    depth: Float,
    discharge: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.alternateDepth(section, depth, discharge, g)

// C: rm_fluidchannel_specific_force
/**
 * Specific force in cubed length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun specificForce(
    section: Section,
    depth: Double,
    discharge: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.specificForce(section, depth, discharge, g)

// C: rm_fluidchannel_specific_force_f32
/**
 * Specific force in cubed length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun specificForce(
    section: Section,
    depth: Float,
    discharge: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.specificForce(section, depth, discharge, g)

// C: rm_fluidchannel_sequent_depth
/**
 * Sequent depth in length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun sequentDepth(
    section: Section,
    depth: Double,
    discharge: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.sequentDepth(section, depth, discharge, g)

// C: rm_fluidchannel_sequent_depth_f32
/**
 * Sequent depth in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun sequentDepth(
    section: Section,
    depth: Float,
    discharge: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.sequentDepth(section, depth, discharge, g)

// C: rm_fluidchannel_jump_head_loss
/**
 * Jump head loss in length units.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun jumpHeadLoss(
    section: Section,
    depth: Double,
    discharge: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.jumpHeadLoss(section, depth, discharge, g)

// C: rm_fluidchannel_jump_head_loss_f32
/**
 * Jump head loss in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun jumpHeadLoss(
    section: Section,
    depth: Float,
    discharge: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.jumpHeadLoss(section, depth, discharge, g)

// C: rm_fluidchannel_rectangular_weir_discharge
/**
 * Rectangular weir discharge in cubed length units per time.
 *
 * @param width width, in length units
 * @param head head over the crest, in length units
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun rectangularWeirDischarge(
    width: Double,
    head: Double,
    cd: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.rectangularWeirDischarge(width, head, cd, g)

// C: rm_fluidchannel_rectangular_weir_discharge_f32
/**
 * Rectangular weir discharge in cubed length units per time. Binary32 form.
 *
 * @param width width, in length units
 * @param head head over the crest, in length units
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun rectangularWeirDischarge(
    width: Float,
    head: Float,
    cd: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.rectangularWeirDischarge(width, head, cd, g)

// C: rm_fluidchannel_v_notch_weir_discharge
/**
 * V-notch weir discharge in cubed length units per time.
 *
 * @param angle full notch angle, in radians
 * @param head head over the crest, in length units
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun vNotchWeirDischarge(
    angle: Double,
    head: Double,
    cd: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.vNotchWeirDischarge(angle, head, cd, g)

// C: rm_fluidchannel_v_notch_weir_discharge_f32
/**
 * V-notch weir discharge in cubed length units per time. Binary32 form.
 *
 * @param angle full notch angle, in radians
 * @param head head over the crest, in length units
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun vNotchWeirDischarge(
    angle: Float,
    head: Float,
    cd: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.vNotchWeirDischarge(angle, head, cd, g)

// C: rm_fluidchannel_broad_crested_weir_discharge
/**
 * Broad-crested weir discharge in cubed length units per time.
 *
 * @param width width, in length units
 * @param head head over the crest, in length units
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun broadCrestedWeirDischarge(
    width: Double,
    head: Double,
    cd: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.broadCrestedWeirDischarge(width, head, cd, g)

// C: rm_fluidchannel_broad_crested_weir_discharge_f32
/**
 * Broad-crested weir discharge in cubed length units per time. Binary32 form.
 *
 * @param width width, in length units
 * @param head head over the crest, in length units
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun broadCrestedWeirDischarge(
    width: Float,
    head: Float,
    cd: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.broadCrestedWeirDischarge(width, head, cd, g)

// C: rm_fluidchannel_rectangular_weir_head
/**
 * Rectangular weir head in length units.
 *
 * @param width width, in length units
 * @param discharge discharge, in volume per unit of time
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun rectangularWeirHead(
    width: Double,
    discharge: Double,
    cd: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.rectangularWeirHead(width, discharge, cd, g)

// C: rm_fluidchannel_rectangular_weir_head_f32
/**
 * Rectangular weir head in length units. Binary32 form.
 *
 * @param width width, in length units
 * @param discharge discharge, in volume per unit of time
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun rectangularWeirHead(
    width: Float,
    discharge: Float,
    cd: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.rectangularWeirHead(width, discharge, cd, g)

// C: rm_fluidchannel_culvert_full_flow_discharge
/**
 * Full-barrel discharge in volume per unit of time.
 *
 * @param culvert the culvert
 * @param loss head loss, in length units
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertFullFlowDischarge(
    culvert: Culvert,
    loss: Double,
    k: Double = 1.0,
    g: Double = 9.80665,
): Double =
    FluidChannel.culvertFullFlowDischarge(culvert, loss, k, g)

// C: rm_fluidchannel_culvert_full_flow_discharge_f32
/**
 * Full-barrel discharge in volume per unit of time. Binary32 form.
 *
 * @param culvert the culvert
 * @param loss head loss, in length units
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertFullFlowDischarge(
    culvert: Culvert,
    loss: Float,
    k: Float = 1.0f,
    g: Float = 9.80665f,
): Float =
    FluidChannel.culvertFullFlowDischarge(culvert, loss, k, g)

// C: rm_fluidchannel_culvert_outlet_control_discharge
/**
 * Outlet-control discharge in volume per unit of time.
 *
 * @param culvert the culvert
 * @param headwater headwater depth above the inlet invert, in length units
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @param outletDepth water depth at the outlet, in length units
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertOutletControlDischarge(
    culvert: Culvert,
    headwater: Double,
    k: Double = 1.0,
    g: Double = 9.80665,
    outletDepth: Double,
    slope: Double,
): Double =
    FluidChannel.culvertOutletControlDischarge(culvert, headwater, k, g, outletDepth, slope)

// C: rm_fluidchannel_culvert_outlet_control_discharge_f32
/**
 * Outlet-control discharge in volume per unit of time. Binary32 form.
 *
 * @param culvert the culvert
 * @param headwater headwater depth above the inlet invert, in length units
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @param outletDepth water depth at the outlet, in length units
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertOutletControlDischarge(
    culvert: Culvert,
    headwater: Float,
    k: Float = 1.0f,
    g: Float = 9.80665f,
    outletDepth: Float,
    slope: Float,
): Float =
    FluidChannel.culvertOutletControlDischarge(culvert, headwater, k, g, outletDepth, slope)

// C: rm_fluidchannel_minimum_specific_energy
/**
 * Minimum specific energy in length units.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun minimumSpecificEnergy(
    section: Section,
    discharge: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.minimumSpecificEnergy(section, discharge, g)

// C: rm_fluidchannel_minimum_specific_energy_f32
/**
 * Minimum specific energy in length units. Binary32 form.
 *
 * @param section the channel shape
 * @param discharge discharge, in volume per unit of time
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun minimumSpecificEnergy(
    section: Section,
    discharge: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.minimumSpecificEnergy(section, discharge, g)

// C: rm_fluidchannel_energy_discharge
/**
 * Discharge at a given depth and energy.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param energy specific energy, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun energyDischarge(
    section: Section,
    depth: Double,
    energy: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.energyDischarge(section, depth, energy, g)

// C: rm_fluidchannel_energy_discharge_f32
/**
 * Discharge at a given depth and energy. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param energy specific energy, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun energyDischarge(
    section: Section,
    depth: Float,
    energy: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.energyDischarge(section, depth, energy, g)

// C: rm_fluidchannel_max_discharge_at_energy
/**
 * Maximum discharge at a given energy.
 *
 * @param section the channel shape
 * @param energy specific energy, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun maxDischargeAtEnergy(
    section: Section,
    energy: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.maxDischargeAtEnergy(section, energy, g)

// C: rm_fluidchannel_max_discharge_at_energy_f32
/**
 * Maximum discharge at a given energy. Binary32 form.
 *
 * @param section the channel shape
 * @param energy specific energy, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun maxDischargeAtEnergy(
    section: Section,
    energy: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.maxDischargeAtEnergy(section, energy, g)

// C: rm_fluidchannel_profile_class
/**
 * Profile class of the water surface.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the profile class
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun profileClass(
    section: Section,
    depth: Double,
    discharge: Double,
    n: Double,
    slope: Double,
    k: Double = 1.0,
    g: Double = 9.80665,
): ProfileClass =
    FluidChannel.profileClass(section, depth, discharge, n, slope, k, g)

// C: rm_fluidchannel_profile_class_f32
/**
 * Profile class of the water surface. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness, above 0
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 * @return the profile class
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun profileClass(
    section: Section,
    depth: Float,
    discharge: Float,
    n: Float,
    slope: Float,
    k: Float = 1.0f,
    g: Float = 9.80665f,
): ProfileClass =
    FluidChannel.profileClass(section, depth, discharge, n, slope, k, g)

// C: rm_fluidchannel_standard_step_profile
/**
 * Depths at the caller stations.
 *
 * @param section the channel shape
 * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
 * @param depth water depth, in length units
 * @param stations stations along the channel, in length units
 * @return the depths at the stations
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun standardStepProfile(
    section: Section,
    reach: Reach,
    depth: Double,
    stations: DoubleArray,
): DoubleArray =
    FluidChannel.standardStepProfile(section, reach, depth, stations)

// C: rm_fluidchannel_standard_step_profile_f32
/**
 * Depths at the caller stations. Binary32 form.
 *
 * @param section the channel shape
 * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
 * @param depth water depth, in length units
 * @param stations stations along the channel, in length units
 * @return the depths at the stations
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun standardStepProfile(
    section: Section,
    reach: Reach,
    depth: Float,
    stations: FloatArray,
): FloatArray =
    FluidChannel.standardStepProfile(section, reach, depth, stations)

// C: rm_fluidchannel_manning_roughness
/**
 * Manning roughness.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun manningRoughness(
    section: Section,
    depth: Double,
    discharge: Double,
    slope: Double,
    k: Double = 1.0,
): Double =
    FluidChannel.manningRoughness(section, depth, discharge, slope, k)

// C: rm_fluidchannel_manning_roughness_f32
/**
 * Manning roughness. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun manningRoughness(
    section: Section,
    depth: Float,
    discharge: Float,
    slope: Float,
    k: Float = 1.0f,
): Float =
    FluidChannel.manningRoughness(section, depth, discharge, slope, k)

// C: rm_fluidchannel_chezy_coefficient
/**
 * Chezy coefficient.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyCoefficient(
    section: Section,
    depth: Double,
    discharge: Double,
    slope: Double,
): Double =
    FluidChannel.chezyCoefficient(section, depth, discharge, slope)

// C: rm_fluidchannel_chezy_coefficient_f32
/**
 * Chezy coefficient. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param discharge discharge, in volume per unit of time
 * @param slope bed slope, no unit
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyCoefficient(
    section: Section,
    depth: Float,
    discharge: Float,
    slope: Float,
): Float =
    FluidChannel.chezyCoefficient(section, depth, discharge, slope)

// C: rm_fluidchannel_mean_boundary_shear_stress
/**
 * Mean boundary shear stress.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param slope bed slope, no unit
 * @param density fluid density, in mass per volume
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun meanBoundaryShearStress(
    section: Section,
    depth: Double,
    slope: Double,
    density: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.meanBoundaryShearStress(section, depth, slope, density, g)

// C: rm_fluidchannel_mean_boundary_shear_stress_f32
/**
 * Mean boundary shear stress. Binary32 form.
 *
 * @param section the channel shape
 * @param depth water depth, in length units
 * @param slope bed slope, no unit
 * @param density fluid density, in mass per volume
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun meanBoundaryShearStress(
    section: Section,
    depth: Float,
    slope: Float,
    density: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.meanBoundaryShearStress(section, depth, slope, density, g)

// C: rm_fluidchannel_trapezoidal_weir_discharge
/**
 * Trapezoidal weir discharge.
 *
 * @param width width, in length units
 * @param sideSlope side slope, horizontal per vertical
 * @param head head over the crest, in length units
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun trapezoidalWeirDischarge(
    width: Double,
    sideSlope: Double,
    head: Double,
    cd: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.trapezoidalWeirDischarge(width, sideSlope, head, cd, g)

// C: rm_fluidchannel_trapezoidal_weir_discharge_f32
/**
 * Trapezoidal weir discharge. Binary32 form.
 *
 * @param width width, in length units
 * @param sideSlope side slope, horizontal per vertical
 * @param head head over the crest, in length units
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun trapezoidalWeirDischarge(
    width: Float,
    sideSlope: Float,
    head: Float,
    cd: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.trapezoidalWeirDischarge(width, sideSlope, head, cd, g)

// C: rm_fluidchannel_trapezoidal_weir_head
/**
 * Trapezoidal weir head.
 *
 * @param width width, in length units
 * @param sideSlope side slope, horizontal per vertical
 * @param discharge discharge, in volume per unit of time
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun trapezoidalWeirHead(
    width: Double,
    sideSlope: Double,
    discharge: Double,
    cd: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.trapezoidalWeirHead(width, sideSlope, discharge, cd, g)

// C: rm_fluidchannel_trapezoidal_weir_head_f32
/**
 * Trapezoidal weir head. Binary32 form.
 *
 * @param width width, in length units
 * @param sideSlope side slope, horizontal per vertical
 * @param discharge discharge, in volume per unit of time
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun trapezoidalWeirHead(
    width: Float,
    sideSlope: Float,
    discharge: Float,
    cd: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.trapezoidalWeirHead(width, sideSlope, discharge, cd, g)

// C: rm_fluidchannel_v_notch_weir_head
/**
 * V-notch weir head.
 *
 * @param angle full notch angle, in radians
 * @param discharge discharge, in volume per unit of time
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun vNotchWeirHead(
    angle: Double,
    discharge: Double,
    cd: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.vNotchWeirHead(angle, discharge, cd, g)

// C: rm_fluidchannel_v_notch_weir_head_f32
/**
 * V-notch weir head. Binary32 form.
 *
 * @param angle full notch angle, in radians
 * @param discharge discharge, in volume per unit of time
 * @param cd discharge coefficient, above 0
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun vNotchWeirHead(
    angle: Float,
    discharge: Float,
    cd: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.vNotchWeirHead(angle, discharge, cd, g)

// C: rm_fluidchannel_shields_parameter
/**
 * Shields parameter, no unit.
 *
 * @param shearStress bed shear stress, in force per area
 * @param sedimentDensity sediment grain density, in mass per volume
 * @param waterDensity water density, in mass per volume
 * @param grainDiameter grain diameter, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun shieldsParameter(
    shearStress: Double,
    sedimentDensity: Double,
    waterDensity: Double,
    grainDiameter: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.shieldsParameter(shearStress, sedimentDensity, waterDensity, grainDiameter, g)

// C: rm_fluidchannel_shields_parameter_f32
/**
 * Shields parameter, no unit. Binary32 form.
 *
 * @param shearStress bed shear stress, in force per area
 * @param sedimentDensity sediment grain density, in mass per volume
 * @param waterDensity water density, in mass per volume
 * @param grainDiameter grain diameter, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun shieldsParameter(
    shearStress: Float,
    sedimentDensity: Float,
    waterDensity: Float,
    grainDiameter: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.shieldsParameter(shearStress, sedimentDensity, waterDensity, grainDiameter, g)

// C: rm_fluidchannel_critical_shear_stress
/**
 * Critical bed shear stress in force per area.
 *
 * @param criticalShields critical Shields parameter, no unit
 * @param sedimentDensity sediment grain density, in mass per volume
 * @param waterDensity water density, in mass per volume
 * @param grainDiameter grain diameter, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalShearStress(
    criticalShields: Double,
    sedimentDensity: Double,
    waterDensity: Double,
    grainDiameter: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.criticalShearStress(criticalShields, sedimentDensity, waterDensity, grainDiameter, g)

// C: rm_fluidchannel_critical_shear_stress_f32
/**
 * Critical bed shear stress in force per area. Binary32 form.
 *
 * @param criticalShields critical Shields parameter, no unit
 * @param sedimentDensity sediment grain density, in mass per volume
 * @param waterDensity water density, in mass per volume
 * @param grainDiameter grain diameter, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalShearStress(
    criticalShields: Float,
    sedimentDensity: Float,
    waterDensity: Float,
    grainDiameter: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.criticalShearStress(criticalShields, sedimentDensity, waterDensity, grainDiameter, g)

// C: rm_fluidchannel_bedload_mpm
/**
 * Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width.
 *
 * @param shearStress bed shear stress, in force per area
 * @param criticalShields critical Shields parameter, no unit
 * @param sedimentDensity sediment grain density, in mass per volume
 * @param waterDensity water density, in mass per volume
 * @param grainDiameter grain diameter, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun bedloadMpm(
    shearStress: Double,
    criticalShields: Double,
    sedimentDensity: Double,
    waterDensity: Double,
    grainDiameter: Double,
    g: Double = 9.80665,
): Double =
    FluidChannel.bedloadMpm(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g)

// C: rm_fluidchannel_bedload_mpm_f32
/**
 * Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width. Binary32 form.
 *
 * @param shearStress bed shear stress, in force per area
 * @param criticalShields critical Shields parameter, no unit
 * @param sedimentDensity sediment grain density, in mass per volume
 * @param waterDensity water density, in mass per volume
 * @param grainDiameter grain diameter, in length units
 * @param g gravity, in length per time squared
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun bedloadMpm(
    shearStress: Float,
    criticalShields: Float,
    sedimentDensity: Float,
    waterDensity: Float,
    grainDiameter: Float,
    g: Float = 9.80665f,
): Float =
    FluidChannel.bedloadMpm(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g)

// C: rm_fluidchannel_bedload_eb
/**
 * Engelund and Hansen bed-load rate, in volume per unit of time and width.
 *
 * @param shearStress bed shear stress, in force per area
 * @param criticalShields critical Shields parameter, no unit
 * @param sedimentDensity sediment grain density, in mass per volume
 * @param waterDensity water density, in mass per volume
 * @param grainDiameter grain diameter, in length units
 * @param g gravity, in length per time squared
 * @param viscosity kinematic viscosity, in length squared per time
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun bedloadEb(
    shearStress: Double,
    criticalShields: Double,
    sedimentDensity: Double,
    waterDensity: Double,
    grainDiameter: Double,
    g: Double = 9.80665,
    viscosity: Double,
): Double =
    FluidChannel.bedloadEb(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity)

// C: rm_fluidchannel_bedload_eb_f32
/**
 * Engelund and Hansen bed-load rate, in volume per unit of time and width. Binary32 form.
 *
 * @param shearStress bed shear stress, in force per area
 * @param criticalShields critical Shields parameter, no unit
 * @param sedimentDensity sediment grain density, in mass per volume
 * @param waterDensity water density, in mass per volume
 * @param grainDiameter grain diameter, in length units
 * @param g gravity, in length per time squared
 * @param viscosity kinematic viscosity, in length squared per time
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun bedloadEb(
    shearStress: Float,
    criticalShields: Float,
    sedimentDensity: Float,
    waterDensity: Float,
    grainDiameter: Float,
    g: Float = 9.80665f,
    viscosity: Float,
): Float =
    FluidChannel.bedloadEb(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity)

// C: rm_fluidchannel_compound_conveyance_dcm
/**
 * Divided-channel conveyance of a compound section.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @param nMain Manning roughness of the main channel, above 0
 * @param nPlain Manning roughness of the plains, above 0
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundConveyanceDcm(
    bottomWidth: Double,
    sideSlope: Double,
    bankHeight: Double,
    leftWidth: Double,
    rightWidth: Double,
    depth: Double,
    nMain: Double,
    nPlain: Double,
    k: Double = 1.0,
): Double =
    FluidChannel.compoundConveyanceDcm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k)

// C: rm_fluidchannel_compound_conveyance_dcm_f32
/**
 * Divided-channel conveyance of a compound section. Binary32 form.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @param nMain Manning roughness of the main channel, above 0
 * @param nPlain Manning roughness of the plains, above 0
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundConveyanceDcm(
    bottomWidth: Float,
    sideSlope: Float,
    bankHeight: Float,
    leftWidth: Float,
    rightWidth: Float,
    depth: Float,
    nMain: Float,
    nPlain: Float,
    k: Float = 1.0f,
): Float =
    FluidChannel.compoundConveyanceDcm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k)

// C: rm_fluidchannel_compound_conveyance_scm
/**
 * Single-channel conveyance of a compound section.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @param nMain Manning roughness of the main channel, above 0
 * @param nPlain Manning roughness of the plains, above 0
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundConveyanceScm(
    bottomWidth: Double,
    sideSlope: Double,
    bankHeight: Double,
    leftWidth: Double,
    rightWidth: Double,
    depth: Double,
    nMain: Double,
    nPlain: Double,
    k: Double = 1.0,
): Double =
    FluidChannel.compoundConveyanceScm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k)

// C: rm_fluidchannel_compound_conveyance_scm_f32
/**
 * Single-channel conveyance of a compound section. Binary32 form.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @param nMain Manning roughness of the main channel, above 0
 * @param nPlain Manning roughness of the plains, above 0
 * @param k unit factor of the Manning equation (1 for SI)
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundConveyanceScm(
    bottomWidth: Float,
    sideSlope: Float,
    bankHeight: Float,
    leftWidth: Float,
    rightWidth: Float,
    depth: Float,
    nMain: Float,
    nPlain: Float,
    k: Float = 1.0f,
): Float =
    FluidChannel.compoundConveyanceScm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k)

// C: rm_fluidchannel_compound_flow_area
/**
 * Flow area of a compound section.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundFlowArea(
    bottomWidth: Double,
    sideSlope: Double,
    bankHeight: Double,
    leftWidth: Double,
    rightWidth: Double,
    depth: Double,
): Double =
    FluidChannel.compoundFlowArea(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth)

// C: rm_fluidchannel_compound_flow_area_f32
/**
 * Flow area of a compound section. Binary32 form.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundFlowArea(
    bottomWidth: Float,
    sideSlope: Float,
    bankHeight: Float,
    leftWidth: Float,
    rightWidth: Float,
    depth: Float,
): Float =
    FluidChannel.compoundFlowArea(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth)

// C: rm_fluidchannel_compound_wetted_perimeter
/**
 * Wetted perimeter of a compound section.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundWettedPerimeter(
    bottomWidth: Double,
    sideSlope: Double,
    bankHeight: Double,
    leftWidth: Double,
    rightWidth: Double,
    depth: Double,
): Double =
    FluidChannel.compoundWettedPerimeter(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth)

// C: rm_fluidchannel_compound_wetted_perimeter_f32
/**
 * Wetted perimeter of a compound section. Binary32 form.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundWettedPerimeter(
    bottomWidth: Float,
    sideSlope: Float,
    bankHeight: Float,
    leftWidth: Float,
    rightWidth: Float,
    depth: Float,
): Float =
    FluidChannel.compoundWettedPerimeter(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth)

// C: rm_fluidchannel_compound_top_width
/**
 * Top width of a compound section.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundTopWidth(
    bottomWidth: Double,
    sideSlope: Double,
    bankHeight: Double,
    leftWidth: Double,
    rightWidth: Double,
    depth: Double,
): Double =
    FluidChannel.compoundTopWidth(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth)

// C: rm_fluidchannel_compound_top_width_f32
/**
 * Top width of a compound section. Binary32 form.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundTopWidth(
    bottomWidth: Float,
    sideSlope: Float,
    bankHeight: Float,
    leftWidth: Float,
    rightWidth: Float,
    depth: Float,
): Float =
    FluidChannel.compoundTopWidth(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth)

// C: rm_fluidchannel_compound_hydraulic_radius
/**
 * Hydraulic radius of a compound section.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundHydraulicRadius(
    bottomWidth: Double,
    sideSlope: Double,
    bankHeight: Double,
    leftWidth: Double,
    rightWidth: Double,
    depth: Double,
): Double =
    FluidChannel.compoundHydraulicRadius(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth)

// C: rm_fluidchannel_compound_hydraulic_radius_f32
/**
 * Hydraulic radius of a compound section. Binary32 form.
 *
 * @param bottomWidth bottom width of the main channel, in length units
 * @param sideSlope side slope of the main channel, no unit
 * @param bankHeight bank height, in length units
 * @param leftWidth width of the left plain, in length units
 * @param rightWidth width of the right plain, in length units
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundHydraulicRadius(
    bottomWidth: Float,
    sideSlope: Float,
    bankHeight: Float,
    leftWidth: Float,
    rightWidth: Float,
    depth: Float,
): Float =
    FluidChannel.compoundHydraulicRadius(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth)

// C: rm_fluidchannel_parabola_area
/**
 * Flow area of a parabolic section.
 *
 * @param c shape coefficient of the parabola, above 0
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaArea(
    c: Double,
    depth: Double,
): Double =
    FluidChannel.parabolaArea(c, depth)

// C: rm_fluidchannel_parabola_area_f32
/**
 * Flow area of a parabolic section. Binary32 form.
 *
 * @param c shape coefficient of the parabola, above 0
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaArea(
    c: Float,
    depth: Float,
): Float =
    FluidChannel.parabolaArea(c, depth)

// C: rm_fluidchannel_parabola_wetted_perimeter
/**
 * Wetted perimeter of a parabolic section.
 *
 * @param c shape coefficient of the parabola, above 0
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaWettedPerimeter(
    c: Double,
    depth: Double,
): Double =
    FluidChannel.parabolaWettedPerimeter(c, depth)

// C: rm_fluidchannel_parabola_wetted_perimeter_f32
/**
 * Wetted perimeter of a parabolic section. Binary32 form.
 *
 * @param c shape coefficient of the parabola, above 0
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaWettedPerimeter(
    c: Float,
    depth: Float,
): Float =
    FluidChannel.parabolaWettedPerimeter(c, depth)

// C: rm_fluidchannel_parabola_top_width
/**
 * Top width of a parabolic section.
 *
 * @param c shape coefficient of the parabola, above 0
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaTopWidth(
    c: Double,
    depth: Double,
): Double =
    FluidChannel.parabolaTopWidth(c, depth)

// C: rm_fluidchannel_parabola_top_width_f32
/**
 * Top width of a parabolic section. Binary32 form.
 *
 * @param c shape coefficient of the parabola, above 0
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaTopWidth(
    c: Float,
    depth: Float,
): Float =
    FluidChannel.parabolaTopWidth(c, depth)

// C: rm_fluidchannel_parabola_hydraulic_radius
/**
 * Hydraulic radius of a parabolic section.
 *
 * @param c shape coefficient of the parabola, above 0
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaHydraulicRadius(
    c: Double,
    depth: Double,
): Double =
    FluidChannel.parabolaHydraulicRadius(c, depth)

// C: rm_fluidchannel_parabola_hydraulic_radius_f32
/**
 * Hydraulic radius of a parabolic section. Binary32 form.
 *
 * @param c shape coefficient of the parabola, above 0
 * @param depth water depth, in length units
 * @return the result
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaHydraulicRadius(
    c: Float,
    depth: Float,
): Float =
    FluidChannel.parabolaHydraulicRadius(c, depth)

// C: rm_fluidchannel_rectangular_weir_discharge_u
/**
 * Rectangular weir discharge in cubed length units per time. Measured form: the result carries the propagated standard deviation.
 *
 * @param width width, in length units as a measured number
 * @param head head over the crest, in length units as a measured number
 * @param cd discharge coefficient, above 0 as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun rectangularWeirDischarge(
    width: Measured,
    head: Measured,
    cd: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.rectangularWeirDischarge(width, head, cd, g).reading()

// C: rm_fluidchannel_rectangular_weir_discharge_propagate
/**
 * Rectangular weir discharge in cubed length units per time. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun rectangularWeirDischargePropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.rectangularWeirDischargePropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_v_notch_weir_discharge_u
/**
 * V-notch weir discharge in cubed length units per time. Measured form: the result carries the propagated standard deviation.
 *
 * @param angle full notch angle, in radians as a measured number
 * @param head head over the crest, in length units as a measured number
 * @param cd discharge coefficient, above 0 as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun vNotchWeirDischarge(
    angle: Measured,
    head: Measured,
    cd: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.vNotchWeirDischarge(angle, head, cd, g).reading()

// C: rm_fluidchannel_v_notch_weir_discharge_propagate
/**
 * V-notch weir discharge in cubed length units per time. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun vNotchWeirDischargePropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.vNotchWeirDischargePropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_broad_crested_weir_discharge_u
/**
 * Broad-crested weir discharge in cubed length units per time. Measured form: the result carries the propagated standard deviation.
 *
 * @param width width, in length units as a measured number
 * @param head head over the crest, in length units as a measured number
 * @param cd discharge coefficient, above 0 as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun broadCrestedWeirDischarge(
    width: Measured,
    head: Measured,
    cd: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.broadCrestedWeirDischarge(width, head, cd, g).reading()

// C: rm_fluidchannel_broad_crested_weir_discharge_propagate
/**
 * Broad-crested weir discharge in cubed length units per time. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun broadCrestedWeirDischargePropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.broadCrestedWeirDischargePropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_rectangular_weir_head_u
/**
 * Rectangular weir head in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param width width, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param cd discharge coefficient, above 0 as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun rectangularWeirHead(
    width: Measured,
    discharge: Measured,
    cd: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.rectangularWeirHead(width, discharge, cd, g).reading()

// C: rm_fluidchannel_rectangular_weir_head_propagate
/**
 * Rectangular weir head in length units. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun rectangularWeirHeadPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.rectangularWeirHeadPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_trapezoidal_weir_discharge_u
/**
 * Trapezoidal weir discharge. Measured form: the result carries the propagated standard deviation.
 *
 * @param width width, in length units as a measured number
 * @param sideSlope side slope, horizontal per vertical as a measured number
 * @param head head over the crest, in length units as a measured number
 * @param cd discharge coefficient, above 0 as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun trapezoidalWeirDischarge(
    width: Measured,
    sideSlope: Measured,
    head: Measured,
    cd: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.trapezoidalWeirDischarge(width, sideSlope, head, cd, g).reading()

// C: rm_fluidchannel_trapezoidal_weir_discharge_propagate
/**
 * Trapezoidal weir discharge. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun trapezoidalWeirDischargePropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.trapezoidalWeirDischargePropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_trapezoidal_weir_head_u
/**
 * Trapezoidal weir head. Measured form: the result carries the propagated standard deviation.
 *
 * @param width width, in length units as a measured number
 * @param sideSlope side slope, horizontal per vertical as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param cd discharge coefficient, above 0 as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun trapezoidalWeirHead(
    width: Measured,
    sideSlope: Measured,
    discharge: Measured,
    cd: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.trapezoidalWeirHead(width, sideSlope, discharge, cd, g).reading()

// C: rm_fluidchannel_trapezoidal_weir_head_propagate
/**
 * Trapezoidal weir head. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun trapezoidalWeirHeadPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.trapezoidalWeirHeadPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_v_notch_weir_head_u
/**
 * V-notch weir head. Measured form: the result carries the propagated standard deviation.
 *
 * @param angle full notch angle, in radians as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param cd discharge coefficient, above 0 as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun vNotchWeirHead(
    angle: Measured,
    discharge: Measured,
    cd: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.vNotchWeirHead(angle, discharge, cd, g).reading()

// C: rm_fluidchannel_v_notch_weir_head_propagate
/**
 * V-notch weir head. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun vNotchWeirHeadPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.vNotchWeirHeadPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_flow_area_u
/**
 * Flow area in squared length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun flowArea(
    section: MeasuredSection,
    depth: Measured,
): Reading =
    FluidChannel.flowArea(section, depth).reading()

// C: rm_fluidchannel_flow_area_propagate
/**
 * Flow area in squared length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun flowAreaPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.flowAreaPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_wetted_perimeter_u
/**
 * Wetted perimeter in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun wettedPerimeter(
    section: MeasuredSection,
    depth: Measured,
): Reading =
    FluidChannel.wettedPerimeter(section, depth).reading()

// C: rm_fluidchannel_wetted_perimeter_propagate
/**
 * Wetted perimeter in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun wettedPerimeterPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.wettedPerimeterPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_top_width_u
/**
 * Top width in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun topWidth(
    section: MeasuredSection,
    depth: Measured,
): Reading =
    FluidChannel.topWidth(section, depth).reading()

// C: rm_fluidchannel_top_width_propagate
/**
 * Top width in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun topWidthPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.topWidthPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_hydraulic_radius_u
/**
 * Hydraulic radius in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun hydraulicRadius(
    section: MeasuredSection,
    depth: Measured,
): Reading =
    FluidChannel.hydraulicRadius(section, depth).reading()

// C: rm_fluidchannel_hydraulic_radius_propagate
/**
 * Hydraulic radius in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun hydraulicRadiusPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.hydraulicRadiusPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_centroid_depth_u
/**
 * Centroid depth in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun centroidDepth(
    section: MeasuredSection,
    depth: Measured,
): Reading =
    FluidChannel.centroidDepth(section, depth).reading()

// C: rm_fluidchannel_centroid_depth_propagate
/**
 * Centroid depth in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun centroidDepthPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.centroidDepthPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_froude_number_u
/**
 * Dimensionless Froude number. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun froudeNumber(
    section: MeasuredSection,
    depth: Measured,
    discharge: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.froudeNumber(section, depth, discharge, g).reading()

// C: rm_fluidchannel_froude_number_propagate
/**
 * Dimensionless Froude number. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun froudeNumberPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.froudeNumberPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_critical_depth_u
/**
 * Critical depth in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalDepth(
    section: MeasuredSection,
    discharge: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.criticalDepth(section, discharge, g).reading()

// C: rm_fluidchannel_critical_depth_propagate
/**
 * Critical depth in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalDepthPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.criticalDepthPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_specific_energy_u
/**
 * Specific energy in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun specificEnergy(
    section: MeasuredSection,
    depth: Measured,
    discharge: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.specificEnergy(section, depth, discharge, g).reading()

// C: rm_fluidchannel_specific_energy_propagate
/**
 * Specific energy in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun specificEnergyPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.specificEnergyPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_alternate_depth_u
/**
 * Alternate depth in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun alternateDepth(
    section: MeasuredSection,
    depth: Measured,
    discharge: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.alternateDepth(section, depth, discharge, g).reading()

// C: rm_fluidchannel_alternate_depth_propagate
/**
 * Alternate depth in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun alternateDepthPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.alternateDepthPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_specific_force_u
/**
 * Specific force in cubed length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun specificForce(
    section: MeasuredSection,
    depth: Measured,
    discharge: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.specificForce(section, depth, discharge, g).reading()

// C: rm_fluidchannel_specific_force_propagate
/**
 * Specific force in cubed length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun specificForcePropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.specificForcePropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_jump_head_loss_u
/**
 * Jump head loss in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun jumpHeadLoss(
    section: MeasuredSection,
    depth: Measured,
    discharge: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.jumpHeadLoss(section, depth, discharge, g).reading()

// C: rm_fluidchannel_jump_head_loss_propagate
/**
 * Jump head loss in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun jumpHeadLossPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.jumpHeadLossPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_minimum_specific_energy_u
/**
 * Minimum specific energy in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun minimumSpecificEnergy(
    section: MeasuredSection,
    discharge: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.minimumSpecificEnergy(section, discharge, g).reading()

// C: rm_fluidchannel_minimum_specific_energy_propagate
/**
 * Minimum specific energy in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun minimumSpecificEnergyPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.minimumSpecificEnergyPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_energy_discharge_u
/**
 * Discharge at a given depth and energy. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param energy specific energy, in length units as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun energyDischarge(
    section: MeasuredSection,
    depth: Measured,
    energy: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.energyDischarge(section, depth, energy, g).reading()

// C: rm_fluidchannel_energy_discharge_propagate
/**
 * Discharge at a given depth and energy. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun energyDischargePropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.energyDischargePropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_max_discharge_at_energy_u
/**
 * Maximum discharge at a given energy. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param energy specific energy, in length units as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun maxDischargeAtEnergy(
    section: MeasuredSection,
    energy: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.maxDischargeAtEnergy(section, energy, g).reading()

// C: rm_fluidchannel_max_discharge_at_energy_propagate
/**
 * Maximum discharge at a given energy. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun maxDischargeAtEnergyPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.maxDischargeAtEnergyPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_culvert_full_flow_discharge_u
/**
 * Full-barrel discharge in volume per unit of time. Measured form: the result carries the propagated standard deviation.
 *
 * @param culvert the culvert with measured dimensions
 * @param loss head loss, in length units as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertFullFlowDischarge(
    culvert: MeasuredCulvert,
    loss: Measured,
    k: Measured = measured(1.0),
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.culvertFullFlowDischarge(culvert, loss, k, g).reading()

// C: rm_fluidchannel_culvert_full_flow_discharge_propagate
/**
 * Full-barrel discharge in volume per unit of time. Array form of the propagation.
 *
 * @param culvert the culvert
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertFullFlowDischargePropagate(
    culvert: Culvert,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.culvertFullFlowDischargePropagate(culvert, values, stdDev, corr).reading()

// C: rm_fluidchannel_culvert_full_flow_loss_u
/**
 * Full-barrel culvert head loss in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param culvert the culvert with measured dimensions
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertFullFlowLoss(
    culvert: MeasuredCulvert,
    discharge: Measured,
    k: Measured = measured(1.0),
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.culvertFullFlowLoss(culvert, discharge, k, g).reading()

// C: rm_fluidchannel_culvert_full_flow_loss_propagate
/**
 * Full-barrel culvert head loss in length units. Array form of the propagation.
 *
 * @param culvert the culvert
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertFullFlowLossPropagate(
    culvert: Culvert,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.culvertFullFlowLossPropagate(culvert, values, stdDev, corr).reading()

// C: rm_fluidchannel_culvert_outlet_control_discharge_u
/**
 * Outlet-control discharge in volume per unit of time. Measured form: the result carries the propagated standard deviation.
 *
 * @param culvert the culvert with measured dimensions
 * @param headwater headwater depth above the inlet invert, in length units as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @param outletDepth water depth at the outlet, in length units as a measured number
 * @param slope bed slope, no unit as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertOutletControlDischarge(
    culvert: MeasuredCulvert,
    headwater: Measured,
    k: Measured = measured(1.0),
    g: Measured = measured(9.80665),
    outletDepth: Measured,
    slope: Measured,
): Reading =
    FluidChannel.culvertOutletControlDischarge(culvert, headwater, k, g, outletDepth, slope).reading()

// C: rm_fluidchannel_culvert_outlet_control_discharge_propagate
/**
 * Outlet-control discharge in volume per unit of time. Array form of the propagation.
 *
 * @param culvert the culvert
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertOutletControlDischargePropagate(
    culvert: Culvert,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.culvertOutletControlDischargePropagate(culvert, values, stdDev, corr).reading()

// C: rm_fluidchannel_culvert_outlet_control_headwater_u
/**
 * Outlet-control headwater in length units above the inlet invert. Measured form: the result carries the propagated standard deviation.
 *
 * @param culvert the culvert with measured dimensions
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @param outletDepth water depth at the outlet, in length units as a measured number
 * @param slope bed slope, no unit as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertOutletControlHeadwater(
    culvert: MeasuredCulvert,
    discharge: Measured,
    k: Measured = measured(1.0),
    g: Measured = measured(9.80665),
    outletDepth: Measured,
    slope: Measured,
): Reading =
    FluidChannel.culvertOutletControlHeadwater(culvert, discharge, k, g, outletDepth, slope).reading()

// C: rm_fluidchannel_culvert_outlet_control_headwater_propagate
/**
 * Outlet-control headwater in length units above the inlet invert. Array form of the propagation.
 *
 * @param culvert the culvert
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun culvertOutletControlHeadwaterPropagate(
    culvert: Culvert,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.culvertOutletControlHeadwaterPropagate(culvert, values, stdDev, corr).reading()

// C: rm_fluidchannel_friction_slope_u
/**
 * Dimensionless Manning friction slope. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param n Manning roughness, above 0 as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun frictionSlope(
    section: MeasuredSection,
    depth: Measured,
    discharge: Measured,
    n: Measured,
    k: Measured = measured(1.0),
): Reading =
    FluidChannel.frictionSlope(section, depth, discharge, n, k).reading()

// C: rm_fluidchannel_friction_slope_propagate
/**
 * Dimensionless Manning friction slope. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun frictionSlopePropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.frictionSlopePropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_gvf_slope_u
/**
 * Dimensionless depth gradient along the flow. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param n Manning roughness, above 0 as a measured number
 * @param slope bed slope, no unit as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun gvfSlope(
    section: MeasuredSection,
    depth: Measured,
    discharge: Measured,
    n: Measured,
    slope: Measured,
    k: Measured = measured(1.0),
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.gvfSlope(section, depth, discharge, n, slope, k, g).reading()

// C: rm_fluidchannel_gvf_slope_propagate
/**
 * Dimensionless depth gradient along the flow. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun gvfSlopePropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.gvfSlopePropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_chezy_normal_depth_u
/**
 * Chezy normal depth in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param c Chezy coefficient as a measured number
 * @param slope bed slope, no unit as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyNormalDepth(
    section: MeasuredSection,
    discharge: Measured,
    c: Measured,
    slope: Measured,
): Reading =
    FluidChannel.chezyNormalDepth(section, discharge, c, slope).reading()

// C: rm_fluidchannel_chezy_normal_depth_propagate
/**
 * Chezy normal depth in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyNormalDepthPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.chezyNormalDepthPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_normal_depth_u
/**
 * Manning normal depth in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param n Manning roughness, above 0 as a measured number
 * @param slope bed slope, no unit as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun normalDepth(
    section: MeasuredSection,
    discharge: Measured,
    n: Measured,
    slope: Measured,
    k: Measured = measured(1.0),
): Reading =
    FluidChannel.normalDepth(section, discharge, n, slope, k).reading()

// C: rm_fluidchannel_normal_depth_propagate
/**
 * Manning normal depth in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun normalDepthPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.normalDepthPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_bedload_eb_u
/**
 * Engelund and Hansen bed-load rate, in volume per unit of time and width. Measured form: the result carries the propagated standard deviation.
 *
 * @param shearStress bed shear stress, in force per area as a measured number
 * @param criticalShields critical Shields parameter, no unit as a measured number
 * @param sedimentDensity sediment grain density, in mass per volume as a measured number
 * @param waterDensity water density, in mass per volume as a measured number
 * @param grainDiameter grain diameter, in length units as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @param viscosity kinematic viscosity, in length squared per time as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun bedloadEb(
    shearStress: Measured,
    criticalShields: Measured,
    sedimentDensity: Measured,
    waterDensity: Measured,
    grainDiameter: Measured,
    g: Measured = measured(9.80665),
    viscosity: Measured,
): Reading =
    FluidChannel.bedloadEb(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity).reading()

// C: rm_fluidchannel_bedload_eb_propagate
/**
 * Engelund and Hansen bed-load rate, in volume per unit of time and width. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun bedloadEbPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.bedloadEbPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_bedload_mpm_u
/**
 * Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width. Measured form: the result carries the propagated standard deviation.
 *
 * @param shearStress bed shear stress, in force per area as a measured number
 * @param criticalShields critical Shields parameter, no unit as a measured number
 * @param sedimentDensity sediment grain density, in mass per volume as a measured number
 * @param waterDensity water density, in mass per volume as a measured number
 * @param grainDiameter grain diameter, in length units as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun bedloadMpm(
    shearStress: Measured,
    criticalShields: Measured,
    sedimentDensity: Measured,
    waterDensity: Measured,
    grainDiameter: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.bedloadMpm(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g).reading()

// C: rm_fluidchannel_bedload_mpm_propagate
/**
 * Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun bedloadMpmPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.bedloadMpmPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_critical_shear_stress_u
/**
 * Critical bed shear stress in force per area. Measured form: the result carries the propagated standard deviation.
 *
 * @param criticalShields critical Shields parameter, no unit as a measured number
 * @param sedimentDensity sediment grain density, in mass per volume as a measured number
 * @param waterDensity water density, in mass per volume as a measured number
 * @param grainDiameter grain diameter, in length units as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalShearStress(
    criticalShields: Measured,
    sedimentDensity: Measured,
    waterDensity: Measured,
    grainDiameter: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.criticalShearStress(criticalShields, sedimentDensity, waterDensity, grainDiameter, g).reading()

// C: rm_fluidchannel_critical_shear_stress_propagate
/**
 * Critical bed shear stress in force per area. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalShearStressPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.criticalShearStressPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_shields_parameter_u
/**
 * Shields parameter, no unit. Measured form: the result carries the propagated standard deviation.
 *
 * @param shearStress bed shear stress, in force per area as a measured number
 * @param sedimentDensity sediment grain density, in mass per volume as a measured number
 * @param waterDensity water density, in mass per volume as a measured number
 * @param grainDiameter grain diameter, in length units as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun shieldsParameter(
    shearStress: Measured,
    sedimentDensity: Measured,
    waterDensity: Measured,
    grainDiameter: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.shieldsParameter(shearStress, sedimentDensity, waterDensity, grainDiameter, g).reading()

// C: rm_fluidchannel_shields_parameter_propagate
/**
 * Shields parameter, no unit. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun shieldsParameterPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.shieldsParameterPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_compound_conveyance_dcm_u
/**
 * Divided-channel conveyance of a compound section. Measured form: the result carries the propagated standard deviation.
 *
 * @param bottomWidth bottom width of the main channel, in length units as a measured number
 * @param sideSlope side slope of the main channel, no unit as a measured number
 * @param bankHeight bank height, in length units as a measured number
 * @param leftWidth width of the left plain, in length units as a measured number
 * @param rightWidth width of the right plain, in length units as a measured number
 * @param depth water depth, in length units as a measured number
 * @param nMain Manning roughness of the main channel, above 0 as a measured number
 * @param nPlain Manning roughness of the plains, above 0 as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundConveyanceDcm(
    bottomWidth: Measured,
    sideSlope: Measured,
    bankHeight: Measured,
    leftWidth: Measured,
    rightWidth: Measured,
    depth: Measured,
    nMain: Measured,
    nPlain: Measured,
    k: Measured = measured(1.0),
): Reading =
    FluidChannel.compoundConveyanceDcm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k).reading()

// C: rm_fluidchannel_compound_conveyance_dcm_propagate
/**
 * Divided-channel conveyance of a compound section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundConveyanceDcmPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.compoundConveyanceDcmPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_compound_conveyance_scm_u
/**
 * Single-channel conveyance of a compound section. Measured form: the result carries the propagated standard deviation.
 *
 * @param bottomWidth bottom width of the main channel, in length units as a measured number
 * @param sideSlope side slope of the main channel, no unit as a measured number
 * @param bankHeight bank height, in length units as a measured number
 * @param leftWidth width of the left plain, in length units as a measured number
 * @param rightWidth width of the right plain, in length units as a measured number
 * @param depth water depth, in length units as a measured number
 * @param nMain Manning roughness of the main channel, above 0 as a measured number
 * @param nPlain Manning roughness of the plains, above 0 as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundConveyanceScm(
    bottomWidth: Measured,
    sideSlope: Measured,
    bankHeight: Measured,
    leftWidth: Measured,
    rightWidth: Measured,
    depth: Measured,
    nMain: Measured,
    nPlain: Measured,
    k: Measured = measured(1.0),
): Reading =
    FluidChannel.compoundConveyanceScm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k).reading()

// C: rm_fluidchannel_compound_conveyance_scm_propagate
/**
 * Single-channel conveyance of a compound section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundConveyanceScmPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.compoundConveyanceScmPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_compound_flow_area_u
/**
 * Flow area of a compound section. Measured form: the result carries the propagated standard deviation.
 *
 * @param bottomWidth bottom width of the main channel, in length units as a measured number
 * @param sideSlope side slope of the main channel, no unit as a measured number
 * @param bankHeight bank height, in length units as a measured number
 * @param leftWidth width of the left plain, in length units as a measured number
 * @param rightWidth width of the right plain, in length units as a measured number
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundFlowArea(
    bottomWidth: Measured,
    sideSlope: Measured,
    bankHeight: Measured,
    leftWidth: Measured,
    rightWidth: Measured,
    depth: Measured,
): Reading =
    FluidChannel.compoundFlowArea(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth).reading()

// C: rm_fluidchannel_compound_flow_area_propagate
/**
 * Flow area of a compound section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundFlowAreaPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.compoundFlowAreaPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_compound_wetted_perimeter_u
/**
 * Wetted perimeter of a compound section. Measured form: the result carries the propagated standard deviation.
 *
 * @param bottomWidth bottom width of the main channel, in length units as a measured number
 * @param sideSlope side slope of the main channel, no unit as a measured number
 * @param bankHeight bank height, in length units as a measured number
 * @param leftWidth width of the left plain, in length units as a measured number
 * @param rightWidth width of the right plain, in length units as a measured number
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundWettedPerimeter(
    bottomWidth: Measured,
    sideSlope: Measured,
    bankHeight: Measured,
    leftWidth: Measured,
    rightWidth: Measured,
    depth: Measured,
): Reading =
    FluidChannel.compoundWettedPerimeter(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth).reading()

// C: rm_fluidchannel_compound_wetted_perimeter_propagate
/**
 * Wetted perimeter of a compound section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundWettedPerimeterPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.compoundWettedPerimeterPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_compound_top_width_u
/**
 * Top width of a compound section. Measured form: the result carries the propagated standard deviation.
 *
 * @param bottomWidth bottom width of the main channel, in length units as a measured number
 * @param sideSlope side slope of the main channel, no unit as a measured number
 * @param bankHeight bank height, in length units as a measured number
 * @param leftWidth width of the left plain, in length units as a measured number
 * @param rightWidth width of the right plain, in length units as a measured number
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundTopWidth(
    bottomWidth: Measured,
    sideSlope: Measured,
    bankHeight: Measured,
    leftWidth: Measured,
    rightWidth: Measured,
    depth: Measured,
): Reading =
    FluidChannel.compoundTopWidth(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth).reading()

// C: rm_fluidchannel_compound_top_width_propagate
/**
 * Top width of a compound section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundTopWidthPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.compoundTopWidthPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_compound_hydraulic_radius_u
/**
 * Hydraulic radius of a compound section. Measured form: the result carries the propagated standard deviation.
 *
 * @param bottomWidth bottom width of the main channel, in length units as a measured number
 * @param sideSlope side slope of the main channel, no unit as a measured number
 * @param bankHeight bank height, in length units as a measured number
 * @param leftWidth width of the left plain, in length units as a measured number
 * @param rightWidth width of the right plain, in length units as a measured number
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundHydraulicRadius(
    bottomWidth: Measured,
    sideSlope: Measured,
    bankHeight: Measured,
    leftWidth: Measured,
    rightWidth: Measured,
    depth: Measured,
): Reading =
    FluidChannel.compoundHydraulicRadius(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth).reading()

// C: rm_fluidchannel_compound_hydraulic_radius_propagate
/**
 * Hydraulic radius of a compound section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun compoundHydraulicRadiusPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.compoundHydraulicRadiusPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_parabola_area_u
/**
 * Flow area of a parabolic section. Measured form: the result carries the propagated standard deviation.
 *
 * @param c shape coefficient of the parabola, above 0 as a measured number
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaArea(
    c: Measured,
    depth: Measured,
): Reading =
    FluidChannel.parabolaArea(c, depth).reading()

// C: rm_fluidchannel_parabola_area_propagate
/**
 * Flow area of a parabolic section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaAreaPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.parabolaAreaPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_parabola_wetted_perimeter_u
/**
 * Wetted perimeter of a parabolic section. Measured form: the result carries the propagated standard deviation.
 *
 * @param c shape coefficient of the parabola, above 0 as a measured number
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaWettedPerimeter(
    c: Measured,
    depth: Measured,
): Reading =
    FluidChannel.parabolaWettedPerimeter(c, depth).reading()

// C: rm_fluidchannel_parabola_wetted_perimeter_propagate
/**
 * Wetted perimeter of a parabolic section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaWettedPerimeterPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.parabolaWettedPerimeterPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_parabola_top_width_u
/**
 * Top width of a parabolic section. Measured form: the result carries the propagated standard deviation.
 *
 * @param c shape coefficient of the parabola, above 0 as a measured number
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaTopWidth(
    c: Measured,
    depth: Measured,
): Reading =
    FluidChannel.parabolaTopWidth(c, depth).reading()

// C: rm_fluidchannel_parabola_top_width_propagate
/**
 * Top width of a parabolic section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaTopWidthPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.parabolaTopWidthPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_parabola_hydraulic_radius_u
/**
 * Hydraulic radius of a parabolic section. Measured form: the result carries the propagated standard deviation.
 *
 * @param c shape coefficient of the parabola, above 0 as a measured number
 * @param depth water depth, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaHydraulicRadius(
    c: Measured,
    depth: Measured,
): Reading =
    FluidChannel.parabolaHydraulicRadius(c, depth).reading()

// C: rm_fluidchannel_parabola_hydraulic_radius_propagate
/**
 * Hydraulic radius of a parabolic section. Array form of the propagation.
 *
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun parabolaHydraulicRadiusPropagate(
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.parabolaHydraulicRadiusPropagate(values, stdDev, corr).reading()

// C: rm_fluidchannel_standard_step_depth_u
/**
 * Standard-step depth in length units. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param reach the reach data with measured fields
 * @param depth water depth, in length units as a measured number
 * @param dx distance to the next station, in length units as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun standardStepDepth(
    section: MeasuredSection,
    reach: MeasuredReach,
    depth: Measured,
    dx: Measured,
): Reading =
    FluidChannel.standardStepDepth(section, reach, depth, dx).reading()

// C: rm_fluidchannel_standard_step_depth_propagate
/**
 * Standard-step depth in length units. Array form of the propagation.
 *
 * @param section the channel shape
 * @param reach the reach data
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun standardStepDepthPropagate(
    section: Section,
    reach: Reach,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.standardStepDepthPropagate(section, reach, values, stdDev, corr).reading()

// C: rm_fluidchannel_chezy_coefficient_u
/**
 * Chezy coefficient. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param slope bed slope, no unit as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyCoefficient(
    section: MeasuredSection,
    depth: Measured,
    discharge: Measured,
    slope: Measured,
): Reading =
    FluidChannel.chezyCoefficient(section, depth, discharge, slope).reading()

// C: rm_fluidchannel_chezy_coefficient_propagate
/**
 * Chezy coefficient. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyCoefficientPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.chezyCoefficientPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_chezy_discharge_u
/**
 * Chezy discharge in volume per unit of time. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param c Chezy coefficient as a measured number
 * @param slope bed slope, no unit as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyDischarge(
    section: MeasuredSection,
    depth: Measured,
    c: Measured,
    slope: Measured,
): Reading =
    FluidChannel.chezyDischarge(section, depth, c, slope).reading()

// C: rm_fluidchannel_chezy_discharge_propagate
/**
 * Chezy discharge in volume per unit of time. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun chezyDischargePropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.chezyDischargePropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_critical_slope_u
/**
 * Dimensionless critical bed slope. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param n Manning roughness, above 0 as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalSlope(
    section: MeasuredSection,
    discharge: Measured,
    n: Measured,
    k: Measured = measured(1.0),
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.criticalSlope(section, discharge, n, k, g).reading()

// C: rm_fluidchannel_critical_slope_propagate
/**
 * Dimensionless critical bed slope. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun criticalSlopePropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.criticalSlopePropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_manning_discharge_u
/**
 * Manning discharge in volume per unit of time. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param n Manning roughness, above 0 as a measured number
 * @param slope bed slope, no unit as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun manningDischarge(
    section: MeasuredSection,
    depth: Measured,
    n: Measured,
    slope: Measured,
    k: Measured = measured(1.0),
): Reading =
    FluidChannel.manningDischarge(section, depth, n, slope, k).reading()

// C: rm_fluidchannel_manning_discharge_propagate
/**
 * Manning discharge in volume per unit of time. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun manningDischargePropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.manningDischargePropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_manning_roughness_u
/**
 * Manning roughness. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param discharge discharge, in volume per unit of time as a measured number
 * @param slope bed slope, no unit as a measured number
 * @param k unit factor of the Manning equation (1 for SI) as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun manningRoughness(
    section: MeasuredSection,
    depth: Measured,
    discharge: Measured,
    slope: Measured,
    k: Measured = measured(1.0),
): Reading =
    FluidChannel.manningRoughness(section, depth, discharge, slope, k).reading()

// C: rm_fluidchannel_manning_roughness_propagate
/**
 * Manning roughness. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun manningRoughnessPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.manningRoughnessPropagate(section, values, stdDev, corr).reading()

// C: rm_fluidchannel_mean_boundary_shear_stress_u
/**
 * Mean boundary shear stress. Measured form: the result carries the propagated standard deviation.
 *
 * @param section the channel shape with measured dimensions
 * @param depth water depth, in length units as a measured number
 * @param slope bed slope, no unit as a measured number
 * @param density fluid density, in mass per volume as a measured number
 * @param g gravity, in length per time squared as a measured number
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun meanBoundaryShearStress(
    section: MeasuredSection,
    depth: Measured,
    slope: Measured,
    density: Measured,
    g: Measured = measured(9.80665),
): Reading =
    FluidChannel.meanBoundaryShearStress(section, depth, slope, density, g).reading()

// C: rm_fluidchannel_mean_boundary_shear_stress_propagate
/**
 * Mean boundary shear stress. Array form of the propagation.
 *
 * @param section the channel shape
 * @param values the scalar inputs in plain-call order
 * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
 * @param corr the correlation matrix, or null for independent inputs
 * @return the value, standard deviation, gradient and warnings
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library rejects an input
 */
fun meanBoundaryShearStressPropagate(
    section: Section,
    values: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Reading =
    FluidChannel.meanBoundaryShearStressPropagate(section, values, stdDev, corr).reading()
