import type { Culvert, Reach, Section } from "../../wasm/js/fluid-channel.d.ts";
import { call, engine } from "./engine.ts";
import { ExcelError } from "./engine.ts";

const CULVERT_FIELDS = 7;

/** Reads a culvert from a one-row range in field order; checks the barrel enum. */
function toCulvert(range: number[][]): Culvert {
  const row = range[0];
  if (range.length !== 1 || row?.length !== CULVERT_FIELDS) {
    throw new ExcelError("#VALUE!", `culvert: expected one row of ${String(CULVERT_FIELDS)} cells`);
  }
  const [diameter, span, rise, length, n, entranceLoss, barrel] = row as [
    number,
    number,
    number,
    number,
    number,
    number,
    number,
  ];
  if (barrel !== 0 && barrel !== 1) {
    throw new ExcelError("#NUM!", "barrel: must be 0 (circle) or 1 (box)");
  }
  return { diameter, span, rise, length, n, entrance_loss: entranceLoss, barrel };
}

/**
 * Head loss of a barrel that flows full.
 * @customfunction CULVERT_FULL_FLOW_LOSS
 * @param culvert One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Head loss, a length.
 */
export function culvert_full_flow_loss(
  culvert: number[][],
  discharge: number,
  k: number,
  g: number,
): number {
  return call(() => engine().f64.culvertFullFlowLoss(toCulvert(culvert), discharge, k, g));
}

/**
 * Headwater depth of a culvert under outlet control.
 * @customfunction CULVERT_OUTLET_CONTROL_HEADWATER
 * @param culvert One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param outlet_depth Depth at the outlet, at least 0, a length.
 * @param slope Barrel slope, finite, dimensionless.
 * @returns Headwater depth, a length (it may be below 0).
 */
export function culvert_outlet_control_headwater(
  culvert: number[][],
  discharge: number,
  k: number,
  g: number,
  outlet_depth: number,
  slope: number,
): number {
  return call(() =>
    engine().f64.culvertOutletControlHeadwater(
      toCulvert(culvert),
      discharge,
      k,
      g,
      outlet_depth,
      slope,
    ),
  );
}

/**
 * Discharge of a barrel that flows full, from a head loss.
 * @customfunction CULVERT_FULL_FLOW_DISCHARGE
 * @param culvert One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit.
 * @param loss Head loss, at least 0, a length.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Discharge, in the unit of the lengths cubed per second.
 */
export function culvert_full_flow_discharge(
  culvert: number[][],
  loss: number,
  k: number,
  g: number,
): number {
  return call(() => engine().f64.culvertFullFlowDischarge(toCulvert(culvert), loss, k, g));
}

/**
 * Discharge of a culvert under outlet control, from a headwater depth.
 * @customfunction CULVERT_OUTLET_CONTROL_DISCHARGE
 * @param culvert One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit.
 * @param headwater Headwater depth, a length.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param outlet_depth Depth at the outlet, at least 0, a length.
 * @param slope Barrel slope, finite, dimensionless.
 * @returns Discharge, in the unit of the lengths cubed per second.
 */
export function culvert_outlet_control_discharge(
  culvert: number[][],
  headwater: number,
  k: number,
  g: number,
  outlet_depth: number,
  slope: number,
): number {
  return call(() =>
    engine().f64.culvertOutletControlDischarge(
      toCulvert(culvert),
      headwater,
      k,
      g,
      outlet_depth,
      slope,
    ),
  );
}

type Grid = number[][];
type N = number;
const SECTION_FIELDS = 5;

/** Reads a section from a one-row range in field order; checks the kind enum. */
function toSection(range: Grid): Section {
  const row = range[0];
  if (range.length !== 1 || row?.length !== SECTION_FIELDS) {
    throw new ExcelError("#VALUE!", `section: expected one row of ${String(SECTION_FIELDS)} cells`);
  }
  const [width, bottomWidth, sideSlope, diameter, kind] = row as [N, N, N, N, N];
  if (!Number.isInteger(kind) || kind < 0 || kind > 3) {
    throw new ExcelError(
      "#NUM!",
      "kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)",
    );
  }
  return { width, bottom_width: bottomWidth, side_slope: sideSlope, diameter, kind };
}

/**
 * Area of flow.
 * @customfunction FLOW_AREA
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @returns Flow area, an area.
 */
export function flow_area(section: Grid, depth: N): N {
  return call(() => engine().f64.flowArea(toSection(section), depth));
}

/**
 * Wetted perimeter.
 * @customfunction WETTED_PERIMETER
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @returns Wetted perimeter, a length.
 */
export function wetted_perimeter(section: Grid, depth: N): N {
  return call(() => engine().f64.wettedPerimeter(toSection(section), depth));
}

/**
 * Top width of the water surface.
 * @customfunction TOP_WIDTH
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @returns Top width, a length.
 */
export function top_width(section: Grid, depth: N): N {
  return call(() => engine().f64.topWidth(toSection(section), depth));
}

/**
 * Hydraulic radius.
 * @customfunction HYDRAULIC_RADIUS
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @returns Hydraulic radius, a length.
 */
export function hydraulic_radius(section: Grid, depth: N): N {
  return call(() => engine().f64.hydraulicRadius(toSection(section), depth));
}

/**
 * Depth of the centroid of the flow area.
 * @customfunction CENTROID_DEPTH
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @returns Depth of the centroid of the flow area below the surface, a length.
 */
export function centroid_depth(section: Grid, depth: N): N {
  return call(() => engine().f64.centroidDepth(toSection(section), depth));
}

/**
 * Froude number.
 * @customfunction FROUDE_NUMBER
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Froude number, dimensionless.
 */
export function froude_number(section: Grid, depth: N, discharge: N, g: N): N {
  return call(() => engine().f64.froudeNumber(toSection(section), depth, discharge, g));
}

/**
 * Critical depth.
 * @customfunction CRITICAL_DEPTH
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Critical depth, a length.
 */
export function critical_depth(section: Grid, discharge: N, g: N): N {
  return call(() => engine().f64.criticalDepth(toSection(section), discharge, g));
}

/**
 * Specific energy.
 * @customfunction SPECIFIC_ENERGY
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Specific energy, a length.
 */
export function specific_energy(section: Grid, depth: N, discharge: N, g: N): N {
  return call(() => engine().f64.specificEnergy(toSection(section), depth, discharge, g));
}

/**
 * Alternate depth with the same specific energy.
 * @customfunction ALTERNATE_DEPTH
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Alternate depth, a length.
 */
export function alternate_depth(section: Grid, depth: N, discharge: N, g: N): N {
  return call(() => engine().f64.alternateDepth(toSection(section), depth, discharge, g));
}

/**
 * Minimum specific energy.
 * @customfunction MINIMUM_SPECIFIC_ENERGY
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Minimum specific energy, a length.
 */
export function minimum_specific_energy(section: Grid, discharge: N, g: N): N {
  return call(() => engine().f64.minimumSpecificEnergy(toSection(section), discharge, g));
}

/**
 * Discharge at a depth and a specific energy.
 * @customfunction ENERGY_DISCHARGE
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param energy Specific energy, greater than 0, a length.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Discharge, in the unit of the lengths cubed per second.
 */
export function energy_discharge(section: Grid, depth: N, energy: N, g: N): N {
  return call(() => engine().f64.energyDischarge(toSection(section), depth, energy, g));
}

/**
 * Largest discharge at a specific energy.
 * @customfunction MAX_DISCHARGE_AT_ENERGY
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param energy Specific energy, greater than 0, a length.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Largest discharge, in the unit of the lengths cubed per second.
 */
export function max_discharge_at_energy(section: Grid, energy: N, g: N): N {
  return call(() => engine().f64.maxDischargeAtEnergy(toSection(section), energy, g));
}

/**
 * Specific force.
 * @customfunction SPECIFIC_FORCE
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Specific force, a length cubed.
 */
export function specific_force(section: Grid, depth: N, discharge: N, g: N): N {
  return call(() => engine().f64.specificForce(toSection(section), depth, discharge, g));
}

/**
 * Sequent depth of a hydraulic jump.
 * @customfunction SEQUENT_DEPTH
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Sequent depth, a length.
 */
export function sequent_depth(section: Grid, depth: N, discharge: N, g: N): N {
  return call(() => engine().f64.sequentDepth(toSection(section), depth, discharge, g));
}

/**
 * Head loss of a hydraulic jump.
 * @customfunction JUMP_HEAD_LOSS
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Head loss of the jump, a length.
 */
export function jump_head_loss(section: Grid, depth: N, discharge: N, g: N): N {
  return call(() => engine().f64.jumpHeadLoss(toSection(section), depth, discharge, g));
}

/**
 * Normal depth by Manning.
 * @customfunction NORMAL_DEPTH
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, greater than 0, dimensionless.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @returns Normal depth, a length.
 */
export function normal_depth(section: Grid, discharge: N, n: N, slope: N, k: N): N {
  return call(() => engine().f64.normalDepth(toSection(section), discharge, n, slope, k));
}

/**
 * Normal depth by Chezy.
 * @customfunction CHEZY_NORMAL_DEPTH
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param c Chezy coefficient, greater than 0.
 * @param slope Bed slope, greater than 0, dimensionless.
 * @returns Normal depth, a length.
 */
export function chezy_normal_depth(section: Grid, discharge: N, c: N, slope: N): N {
  return call(() => engine().f64.chezyNormalDepth(toSection(section), discharge, c, slope));
}

/**
 * Friction slope by Manning.
 * @customfunction FRICTION_SLOPE
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @returns Friction slope, dimensionless.
 */
export function friction_slope(section: Grid, depth: N, discharge: N, n: N, k: N): N {
  return call(() => engine().f64.frictionSlope(toSection(section), depth, discharge, n, k));
}

const reachOf = (discharge: N, n: N, slope: N, k: N, g: N): Reach => ({
  discharge,
  n,
  slope,
  k,
  g,
});

/**
 * Slope of the water surface of gradually varied flow.
 * @customfunction GVF_SLOPE
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, finite, dimensionless (negative for an adverse bed).
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Slope of the water surface, dimensionless.
 */
export function gvf_slope(section: Grid, depth: N, discharge: N, n: N, slope: N, k: N, g: N): N {
  return call(() => engine().f64.gvfSlope(toSection(section), depth, discharge, n, slope, k, g));
}

/**
 * Reach length between two depths by the direct step method.
 * @customfunction DIRECT_STEP_LENGTH
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, finite, dimensionless (negative for an adverse bed).
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param depths Exactly two cells, read row by row: positive first and last depths, lengths.
 * @param steps Number of steps, a whole number from 1 to 4294967295, dimensionless.
 * @returns Reach length, a length.
 */
export function direct_step_length(
  section: Grid,
  discharge: N,
  n: N,
  slope: N,
  k: N,
  g: N,
  depths: Grid,
  steps: N,
): N {
  if (!Number.isInteger(steps) || steps < 1 || steps > 0xffff_ffff) {
    throw new ExcelError("#NUM!", "steps: must be a whole number from 1 to 4294967295");
  }
  const ends = depths.flat();
  if (ends.length !== 2) {
    throw new ExcelError("#VALUE!", "depths: expected exactly two cells");
  }
  const [first, last] = ends as [N, N];
  const reach = reachOf(discharge, n, slope, k, g);
  return call(() => engine().f64.directStepLength(toSection(section), reach, [first, last], steps));
}

/**
 * Class of the water surface profile (the number of the engine's profile table).
 * @customfunction PROFILE_CLASS
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, finite, dimensionless (negative for an adverse bed).
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Profile class number, dimensionless: 0 M1, 1 M2, 2 M3, 3 S1, 4 S2, 5 S3, 6 C1, 7 C3, 8 H2, 9 H3, 10 A2, 11 A3.
 */
export function profile_class(
  section: Grid,
  depth: N,
  discharge: N,
  n: N,
  slope: N,
  k: N,
  g: N,
): N {
  return call(() =>
    engine().f64.profileClass(toSection(section), depth, discharge, n, slope, k, g),
  );
}

/**
 * Depth at the next station by the standard step method.
 * @customfunction STANDARD_STEP_DEPTH
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, finite, dimensionless (negative for an adverse bed).
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param depth Known depth, greater than 0, a length (at most the diameter for a circle).
 * @param dx Step length, finite and nonzero, a length; positive upstream for subcritical flow, negative downstream for supercritical flow.
 * @returns Depth at the new station, a length.
 */
export function standard_step_depth(
  section: Grid,
  discharge: N,
  n: N,
  slope: N,
  k: N,
  g: N,
  depth: N,
  dx: N,
): N {
  const reach = reachOf(discharge, n, slope, k, g);
  return call(() => engine().f64.standardStepDepth(toSection(section), reach, depth, dx));
}

/**
 * Depths at a list of stations by the standard step method.
 * @customfunction STANDARD_STEP_PROFILE
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param reach One row: discharge, n, slope, k, g (units as in STANDARD_STEP_DEPTH).
 * @param depth Known depth at the start, greater than 0, a length (at most the diameter for a circle).
 * @param stations Station positions, read row by row, finite nonzero lengths of one sign with increasing magnitude; same direction as STANDARD_STEP_DEPTH.
 * @param depths Initial depth buffer, read row by row, as many cells as stations; values are replaced by the wrapper.
 * @returns A column of depths, lengths.
 */
export function standard_step_profile(
  section: Grid,
  reach: Grid,
  depth: N,
  stations: Grid,
  depths: Grid,
): Grid {
  if (reach.length !== 1 || reach[0]?.length !== 5) {
    throw new ExcelError("#VALUE!", "reach: expected one row of five cells");
  }
  const [q, n, slope, k, g] = reach[0] as [N, N, N, N, N];
  const r = reachOf(q, n, slope, k, g);
  const out = call(() =>
    engine().f64.standardStepProfile(toSection(section), r, depth, stations.flat(), depths.flat()),
  );
  return out.map((value) => [value]);
}

/**
 * Discharge by Manning.
 * @customfunction MANNING_DISCHARGE
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, at least 0, dimensionless.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @returns Discharge, in the unit of the lengths cubed per second.
 */
export function manning_discharge(section: Grid, depth: N, n: N, slope: N, k: N): N {
  return call(() => engine().f64.manningDischarge(toSection(section), depth, n, slope, k));
}

/**
 * Discharge by Chezy.
 * @customfunction CHEZY_DISCHARGE
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param c Chezy coefficient, greater than 0, in length to the power one half per second.
 * @param slope Bed slope, at least 0, dimensionless.
 * @returns Discharge, in the unit of the lengths cubed per second.
 */
export function chezy_discharge(section: Grid, depth: N, c: N, slope: N): N {
  return call(() => engine().f64.chezyDischarge(toSection(section), depth, c, slope));
}

/**
 * Critical slope of a section.
 * @customfunction CRITICAL_SLOPE
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Critical slope, dimensionless.
 */
export function critical_slope(section: Grid, discharge: N, n: N, k: N, g: N): N {
  return call(() => engine().f64.criticalSlope(toSection(section), discharge, n, k, g));
}

/**
 * Manning roughness from a known flow.
 * @customfunction MANNING_ROUGHNESS
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param slope Bed slope, greater than 0, dimensionless.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @returns Manning roughness, in the unit system of k.
 */
export function manning_roughness(section: Grid, depth: N, discharge: N, slope: N, k: N): N {
  return call(() => engine().f64.manningRoughness(toSection(section), depth, discharge, slope, k));
}

/**
 * Chezy coefficient from a known flow.
 * @customfunction CHEZY_COEFFICIENT
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param slope Bed slope, greater than 0, dimensionless.
 * @returns Chezy coefficient, in the unit of the lengths to the power one half per second.
 */
export function chezy_coefficient(section: Grid, depth: N, discharge: N, slope: N): N {
  return call(() => engine().f64.chezyCoefficient(toSection(section), depth, discharge, slope));
}

/**
 * Mean shear stress on the boundary.
 * @customfunction MEAN_BOUNDARY_SHEAR_STRESS
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param slope Bed slope, at least 0, dimensionless.
 * @param density Fluid density, greater than 0, in mass per volume.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Shear stress, density times length times gravity.
 */
export function mean_boundary_shear_stress(section: Grid, depth: N, slope: N, density: N, g: N): N {
  return call(() =>
    engine().f64.meanBoundaryShearStress(toSection(section), depth, slope, density, g),
  );
}

/**
 * Discharge over a rectangular weir.
 * @customfunction RECTANGULAR_WEIR_DISCHARGE
 * @param width Crest width, greater than 0, a length.
 * @param head Head over the crest, at least 0, a length.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Discharge, in the unit of the lengths cubed per second.
 */
export function rectangular_weir_discharge(width: N, head: N, cd: N, g: N): N {
  return call(() => engine().f64.rectangularWeirDischarge(width, head, cd, g));
}

/**
 * Discharge over a V-notch weir.
 * @customfunction V_NOTCH_WEIR_DISCHARGE
 * @param angle Full notch angle, greater than 0 and less than pi, in radians.
 * @param head Head over the notch, at least 0, a length.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Discharge, in the unit of the lengths cubed per second.
 */
export function v_notch_weir_discharge(angle: N, head: N, cd: N, g: N): N {
  return call(() => engine().f64.vNotchWeirDischarge(angle, head, cd, g));
}

/**
 * Discharge over a broad-crested weir.
 * @customfunction BROAD_CRESTED_WEIR_DISCHARGE
 * @param width Crest width, greater than 0, a length.
 * @param head Head over the crest, at least 0, a length.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Discharge, in the unit of the lengths cubed per second.
 */
export function broad_crested_weir_discharge(width: N, head: N, cd: N, g: N): N {
  return call(() => engine().f64.broadCrestedWeirDischarge(width, head, cd, g));
}

/**
 * Head over a rectangular weir from a discharge.
 * @customfunction RECTANGULAR_WEIR_HEAD
 * @param width Crest width, greater than 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Head, a length.
 */
export function rectangular_weir_head(width: N, discharge: N, cd: N, g: N): N {
  return call(() => engine().f64.rectangularWeirHead(width, discharge, cd, g));
}

/**
 * Discharge over a trapezoidal weir.
 * @customfunction TRAPEZOIDAL_WEIR_DISCHARGE
 * @param width Crest width, greater than 0, a length.
 * @param side_slope Side slope, horizontal per vertical, at least 0, dimensionless.
 * @param head Head over the crest, at least 0, a length.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Discharge, in the unit of the lengths cubed per second.
 */
export function trapezoidal_weir_discharge(width: N, side_slope: N, head: N, cd: N, g: N): N {
  return call(() => engine().f64.trapezoidalWeirDischarge(width, side_slope, head, cd, g));
}

/**
 * Head over a trapezoidal weir from a discharge.
 * @customfunction TRAPEZOIDAL_WEIR_HEAD
 * @param width Crest width, greater than 0, a length.
 * @param side_slope Side slope, horizontal per vertical, at least 0, dimensionless.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Head, a length.
 */
export function trapezoidal_weir_head(width: N, side_slope: N, discharge: N, cd: N, g: N): N {
  return call(() => engine().f64.trapezoidalWeirHead(width, side_slope, discharge, cd, g));
}

/**
 * Head over a V-notch weir from a discharge.
 * @customfunction V_NOTCH_WEIR_HEAD
 * @param angle Full notch angle, greater than 0 and less than pi, in radians.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @returns Head, a length.
 */
export function v_notch_weir_head(angle: N, discharge: N, cd: N, g: N): N {
  return call(() => engine().f64.vNotchWeirHead(angle, discharge, cd, g));
}
