// Parabola, compound-section and sediment functions, over `loadExpansion` of the wasm wrapper.
import type { Expansion } from "../../wasm/js/fluid-channel.d.ts";
import { call } from "./engine.ts";

let current: Expansion | undefined;

/** Sets the loaded expansion functions. */
export function setExpansion(value: { readonly f64: Expansion }): void {
  current = value.f64;
}

function expansion(): Expansion {
  if (current === undefined) {
    throw new Error("the expansion is not set: call setExpansion first");
  }
  return current;
}

/**
 * Flow area of a parabolic channel.
 * @customfunction PARABOLA_AREA
 * @param c Parabola coefficient c in x = c sqrt(y), greater than 0, a length^(1/2).
 * @param depth Water depth, a length.
 * @returns Flow area of a parabolic channel.
 */
export function parabola_area(c: number, depth: number): number {
  return call(() => expansion().parabolaArea(c, depth));
}

/**
 * Wetted perimeter of a parabolic channel.
 * @customfunction PARABOLA_WETTED_PERIMETER
 * @param c Parabola coefficient c in x = c sqrt(y), greater than 0, a length^(1/2).
 * @param depth Water depth, a length.
 * @returns Wetted perimeter of a parabolic channel.
 */
export function parabola_wetted_perimeter(c: number, depth: number): number {
  return call(() => expansion().parabolaWettedPerimeter(c, depth));
}

/**
 * Top width of a parabolic channel.
 * @customfunction PARABOLA_TOP_WIDTH
 * @param c Parabola coefficient c in x = c sqrt(y), greater than 0, a length^(1/2).
 * @param depth Water depth, a length.
 * @returns Top width of a parabolic channel.
 */
export function parabola_top_width(c: number, depth: number): number {
  return call(() => expansion().parabolaTopWidth(c, depth));
}

/**
 * Hydraulic radius of a parabolic channel.
 * @customfunction PARABOLA_HYDRAULIC_RADIUS
 * @param c Parabola coefficient c in x = c sqrt(y), greater than 0, a length^(1/2).
 * @param depth Water depth, a length.
 * @returns Hydraulic radius of a parabolic channel.
 */
export function parabola_hydraulic_radius(c: number, depth: number): number {
  return call(() => expansion().parabolaHydraulicRadius(c, depth));
}

/**
 * Flow area of a compound section.
 * @customfunction COMPOUND_FLOW_AREA
 * @param bottom_width Bottom width of the main channel, a length.
 * @param side_slope Side slope of the main channel, horizontal per vertical.
 * @param bank_height Depth of the main channel to the floodplains, a length.
 * @param left_width Width of the left floodplain, a length.
 * @param right_width Width of the right floodplain, a length.
 * @param depth Water depth, a length.
 * @returns Flow area of a compound section.
 */
export function compound_flow_area(
  bottom_width: number,
  side_slope: number,
  bank_height: number,
  left_width: number,
  right_width: number,
  depth: number,
): number {
  return call(() =>
    expansion().compoundFlowArea(
      bottom_width,
      side_slope,
      bank_height,
      left_width,
      right_width,
      depth,
    ),
  );
}

/**
 * Wetted perimeter of a compound section.
 * @customfunction COMPOUND_WETTED_PERIMETER
 * @param bottom_width Bottom width of the main channel, a length.
 * @param side_slope Side slope of the main channel, horizontal per vertical.
 * @param bank_height Depth of the main channel to the floodplains, a length.
 * @param left_width Width of the left floodplain, a length.
 * @param right_width Width of the right floodplain, a length.
 * @param depth Water depth, a length.
 * @returns Wetted perimeter of a compound section.
 */
export function compound_wetted_perimeter(
  bottom_width: number,
  side_slope: number,
  bank_height: number,
  left_width: number,
  right_width: number,
  depth: number,
): number {
  return call(() =>
    expansion().compoundWettedPerimeter(
      bottom_width,
      side_slope,
      bank_height,
      left_width,
      right_width,
      depth,
    ),
  );
}

/**
 * Top width of a compound section.
 * @customfunction COMPOUND_TOP_WIDTH
 * @param bottom_width Bottom width of the main channel, a length.
 * @param side_slope Side slope of the main channel, horizontal per vertical.
 * @param bank_height Depth of the main channel to the floodplains, a length.
 * @param left_width Width of the left floodplain, a length.
 * @param right_width Width of the right floodplain, a length.
 * @param depth Water depth, a length.
 * @returns Top width of a compound section.
 */
export function compound_top_width(
  bottom_width: number,
  side_slope: number,
  bank_height: number,
  left_width: number,
  right_width: number,
  depth: number,
): number {
  return call(() =>
    expansion().compoundTopWidth(
      bottom_width,
      side_slope,
      bank_height,
      left_width,
      right_width,
      depth,
    ),
  );
}

/**
 * Hydraulic radius of a compound section.
 * @customfunction COMPOUND_HYDRAULIC_RADIUS
 * @param bottom_width Bottom width of the main channel, a length.
 * @param side_slope Side slope of the main channel, horizontal per vertical.
 * @param bank_height Depth of the main channel to the floodplains, a length.
 * @param left_width Width of the left floodplain, a length.
 * @param right_width Width of the right floodplain, a length.
 * @param depth Water depth, a length.
 * @returns Hydraulic radius of a compound section.
 */
export function compound_hydraulic_radius(
  bottom_width: number,
  side_slope: number,
  bank_height: number,
  left_width: number,
  right_width: number,
  depth: number,
): number {
  return call(() =>
    expansion().compoundHydraulicRadius(
      bottom_width,
      side_slope,
      bank_height,
      left_width,
      right_width,
      depth,
    ),
  );
}

/**
 * Conveyance of a compound section, divided-channel method.
 * @customfunction COMPOUND_CONVEYANCE_DCM
 * @param bottom_width Bottom width of the main channel, a length.
 * @param side_slope Side slope of the main channel, horizontal per vertical.
 * @param bank_height Depth of the main channel to the floodplains, a length.
 * @param left_width Width of the left floodplain, a length.
 * @param right_width Width of the right floodplain, a length.
 * @param depth Water depth, a length.
 * @param n_main Manning n of the main channel.
 * @param n_plain Manning n of the floodplains.
 * @param k Manning unit factor (1 in SI, 1.486 in US customary units).
 * @returns Conveyance of a compound section, divided-channel method.
 */
export function compound_conveyance_dcm(
  bottom_width: number,
  side_slope: number,
  bank_height: number,
  left_width: number,
  right_width: number,
  depth: number,
  n_main: number,
  n_plain: number,
  k: number,
): number {
  return call(() =>
    expansion().compoundConveyanceDcm(
      bottom_width,
      side_slope,
      bank_height,
      left_width,
      right_width,
      depth,
      n_main,
      n_plain,
      k,
    ),
  );
}

/**
 * Conveyance of a compound section, single-channel method.
 * @customfunction COMPOUND_CONVEYANCE_SCM
 * @param bottom_width Bottom width of the main channel, a length.
 * @param side_slope Side slope of the main channel, horizontal per vertical.
 * @param bank_height Depth of the main channel to the floodplains, a length.
 * @param left_width Width of the left floodplain, a length.
 * @param right_width Width of the right floodplain, a length.
 * @param depth Water depth, a length.
 * @param n_main Manning n of the main channel.
 * @param n_plain Manning n of the floodplains.
 * @param k Manning unit factor (1 in SI, 1.486 in US customary units).
 * @returns Conveyance of a compound section, single-channel method.
 */
export function compound_conveyance_scm(
  bottom_width: number,
  side_slope: number,
  bank_height: number,
  left_width: number,
  right_width: number,
  depth: number,
  n_main: number,
  n_plain: number,
  k: number,
): number {
  return call(() =>
    expansion().compoundConveyanceScm(
      bottom_width,
      side_slope,
      bank_height,
      left_width,
      right_width,
      depth,
      n_main,
      n_plain,
      k,
    ),
  );
}

/**
 * Shields parameter.
 * @customfunction SHIELDS_PARAMETER
 * @param shear_stress Bed shear stress, Pa.
 * @param sediment_density Sediment density, kg/m^3.
 * @param water_density Water density, kg/m^3.
 * @param grain_diameter Grain diameter, m.
 * @param g Gravity, m/s^2.
 * @returns Shields parameter.
 */
export function shields_parameter(
  shear_stress: number,
  sediment_density: number,
  water_density: number,
  grain_diameter: number,
  g: number,
): number {
  return call(() =>
    expansion().shieldsParameter(shear_stress, sediment_density, water_density, grain_diameter, g),
  );
}

/**
 * Bed shear stress at incipient motion, Pa.
 * @customfunction CRITICAL_SHEAR_STRESS
 * @param critical_shields Critical Shields parameter.
 * @param sediment_density Sediment density, kg/m^3.
 * @param water_density Water density, kg/m^3.
 * @param grain_diameter Grain diameter, m.
 * @param g Gravity, m/s^2.
 * @returns Bed shear stress at incipient motion, Pa.
 */
export function critical_shear_stress(
  critical_shields: number,
  sediment_density: number,
  water_density: number,
  grain_diameter: number,
  g: number,
): number {
  return call(() =>
    expansion().criticalShearStress(
      critical_shields,
      sediment_density,
      water_density,
      grain_diameter,
      g,
    ),
  );
}

/**
 * Bed load by Meyer-Peter Mueller.
 * @customfunction BEDLOAD_MPM
 * @param shear_stress Bed shear stress, Pa.
 * @param critical_shields Critical Shields parameter.
 * @param sediment_density Sediment density, kg/m^3.
 * @param water_density Water density, kg/m^3.
 * @param grain_diameter Grain diameter, m.
 * @param g Gravity, m/s^2.
 * @returns Bed load by Meyer-Peter Mueller.
 */
export function bedload_mpm(
  shear_stress: number,
  critical_shields: number,
  sediment_density: number,
  water_density: number,
  grain_diameter: number,
  g: number,
): number {
  return call(() =>
    expansion().bedloadMpm(
      shear_stress,
      critical_shields,
      sediment_density,
      water_density,
      grain_diameter,
      g,
    ),
  );
}

/**
 * Bed load by Einstein-Brown.
 * @customfunction BEDLOAD_EB
 * @param shear_stress Bed shear stress, Pa.
 * @param critical_shields Critical Shields parameter.
 * @param sediment_density Sediment density, kg/m^3.
 * @param water_density Water density, kg/m^3.
 * @param grain_diameter Grain diameter, m.
 * @param g Gravity, m/s^2.
 * @param viscosity Kinematic viscosity of the water, m^2/s.
 * @returns Bed load by Einstein-Brown.
 */
export function bedload_eb(
  shear_stress: number,
  critical_shields: number,
  sediment_density: number,
  water_density: number,
  grain_diameter: number,
  g: number,
  viscosity: number,
): number {
  return call(() =>
    expansion().bedloadEb(
      shear_stress,
      critical_shields,
      sediment_density,
      water_density,
      grain_diameter,
      g,
      viscosity,
    ),
  );
}
