import type {
  Measure,
  MeasuredCulvert,
  MeasuredResult,
  MeasuredSection,
} from "../../wasm/js/fluid-channel.d.ts";
import { ExcelError, call, engine } from "./engine.ts";

type Grid = number[][];
type N = number;
type Cell = number | string;

const SECTION_FIELDS = 5;
const CULVERT_FIELDS = 7;

/** Reads one number; an empty cell counts as 0. */
function num(cell: unknown, what: string): number {
  if (cell === undefined || cell === null || cell === "") {
    return 0;
  }
  if (typeof cell !== "number") {
    throw new ExcelError("#VALUE!", `${what}: expected a number`);
  }
  return cell;
}

/** Reads a standard deviation; an empty cell counts as 0. */
function sd(cell: unknown, what: string): number {
  return num(cell, `${what} std_dev`);
}

/** Pairs a value and its standard deviation. */
function m(value: number, stdDev: number, what: string): Measure {
  return { value: num(value, what), stdDev: sd(stdDev, what) };
}

function oneRow(range: unknown[][], count: number, what: string): unknown[] {
  const row = range[0];
  if (range.length !== 1 || row?.length !== count) {
    throw new ExcelError("#VALUE!", `${what}: expected one row of ${String(count)} cells`);
  }
  return row;
}

function toSection(range: Grid, spread: Grid): MeasuredSection {
  const v = oneRow(range, SECTION_FIELDS, "section");
  const s = oneRow(spread, SECTION_FIELDS, "section std_dev");
  const kind = v[4];
  if (typeof kind !== "number" || !Number.isInteger(kind) || kind < 0 || kind > 3) {
    throw new ExcelError(
      "#NUM!",
      "kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)",
    );
  }
  return {
    width: m(num(v[0], "width"), num(s[0], "width"), "width"),
    bottom_width: m(num(v[1], "bottom_width"), num(s[1], "bottom_width"), "bottom_width"),
    side_slope: m(num(v[2], "side_slope"), num(s[2], "side_slope"), "side_slope"),
    diameter: m(num(v[3], "diameter"), num(s[3], "diameter"), "diameter"),
    kind,
  };
}

function toCulvert(range: Grid, spread: Grid): MeasuredCulvert {
  const v = oneRow(range, CULVERT_FIELDS, "culvert");
  const s = oneRow(spread, CULVERT_FIELDS, "culvert std_dev");
  const barrel = v[6];
  if (barrel !== 0 && barrel !== 1) {
    throw new ExcelError("#NUM!", "barrel: must be 0 (circle) or 1 (box)");
  }
  const f = (i: number, what: string): Measure => m(num(v[i], what), num(s[i], what), what);
  return {
    diameter: f(0, "diameter"),
    span: f(1, "span"),
    rise: f(2, "rise"),
    length: f(3, "length"),
    n: f(4, "n"),
    entrance_loss: f(5, "entrance_loss"),
    barrel,
  };
}

/** One result row: value, std_dev, note (empty, or the near_limit warning). */
function row(r: MeasuredResult): Cell[][] {
  const w = r.warnings[0];
  return [[r.value, r.stdDev, w === undefined ? "" : `near_limit: ${w.input}`]];
}

/**
 * Discharge by Manning. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction MANNING_DISCHARGE_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, at least 0, dimensionless.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param n_std_dev Standard deviation of n, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function manning_discharge_u(
  section: Grid,
  depth: N,
  n: N,
  slope: N,
  k: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  n_std_dev: N,
  slope_std_dev: N,
  k_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.manningDischarge(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(n, n_std_dev, "n"),
        m(slope, slope_std_dev, "slope"),
        m(k, k_std_dev, "k"),
      ),
    ),
  );
}

/**
 * Discharge by Chezy. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CHEZY_DISCHARGE_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param c Chezy coefficient, greater than 0, in length to the power one half per second.
 * @param slope Bed slope, at least 0, dimensionless.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param c_std_dev Standard deviation of c, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function chezy_discharge_u(
  section: Grid,
  depth: N,
  c: N,
  slope: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  c_std_dev: N,
  slope_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.chezyDischarge(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(c, c_std_dev, "c"),
        m(slope, slope_std_dev, "slope"),
      ),
    ),
  );
}

/**
 * Critical slope of a section. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CRITICAL_SLOPE_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param n_std_dev Standard deviation of n, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function critical_slope_u(
  section: Grid,
  discharge: N,
  n: N,
  k: N,
  g: N,
  section_std_dev: Grid,
  discharge_std_dev: N,
  n_std_dev: N,
  k_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.criticalSlope(
        toSection(section, section_std_dev),
        m(discharge, discharge_std_dev, "discharge"),
        m(n, n_std_dev, "n"),
        m(k, k_std_dev, "k"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Normal depth by Manning. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction NORMAL_DEPTH_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, greater than 0, dimensionless.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param n_std_dev Standard deviation of n, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function normal_depth_u(
  section: Grid,
  discharge: N,
  n: N,
  slope: N,
  k: N,
  section_std_dev: Grid,
  discharge_std_dev: N,
  n_std_dev: N,
  slope_std_dev: N,
  k_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.normalDepth(
        toSection(section, section_std_dev),
        m(discharge, discharge_std_dev, "discharge"),
        m(n, n_std_dev, "n"),
        m(slope, slope_std_dev, "slope"),
        m(k, k_std_dev, "k"),
      ),
    ),
  );
}

/**
 * Normal depth by Chezy. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CHEZY_NORMAL_DEPTH_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param c Chezy coefficient, greater than 0.
 * @param slope Bed slope, greater than 0, dimensionless.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param c_std_dev Standard deviation of c, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function chezy_normal_depth_u(
  section: Grid,
  discharge: N,
  c: N,
  slope: N,
  section_std_dev: Grid,
  discharge_std_dev: N,
  c_std_dev: N,
  slope_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.chezyNormalDepth(
        toSection(section, section_std_dev),
        m(discharge, discharge_std_dev, "discharge"),
        m(c, c_std_dev, "c"),
        m(slope, slope_std_dev, "slope"),
      ),
    ),
  );
}

/**
 * Friction slope by Manning. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction FRICTION_SLOPE_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param n_std_dev Standard deviation of n, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function friction_slope_u(
  section: Grid,
  depth: N,
  discharge: N,
  n: N,
  k: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  n_std_dev: N,
  k_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.frictionSlope(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(n, n_std_dev, "n"),
        m(k, k_std_dev, "k"),
      ),
    ),
  );
}

/**
 * Slope of the water surface of gradually varied flow. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction GVF_SLOPE_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, finite, dimensionless (negative for an adverse bed).
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param n_std_dev Standard deviation of n, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function gvf_slope_u(
  section: Grid,
  depth: N,
  discharge: N,
  n: N,
  slope: N,
  k: N,
  g: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  n_std_dev: N,
  slope_std_dev: N,
  k_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.gvfSlope(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(n, n_std_dev, "n"),
        m(slope, slope_std_dev, "slope"),
        m(k, k_std_dev, "k"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Depth at the next station by the standard step method. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction STANDARD_STEP_DEPTH_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param n Manning roughness, greater than 0, in the unit system of k.
 * @param slope Bed slope, finite, dimensionless (negative for an adverse bed).
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param depth Known depth, greater than 0, a length (at most the diameter for a circle).
 * @param dx Step length, finite and nonzero, a length; positive upstream for subcritical flow, negative downstream for supercritical flow.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param n_std_dev Standard deviation of n, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param dx_std_dev Standard deviation of dx, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function standard_step_depth_u(
  section: Grid,
  discharge: N,
  n: N,
  slope: N,
  k: N,
  g: N,
  depth: N,
  dx: N,
  section_std_dev: Grid,
  discharge_std_dev: N,
  n_std_dev: N,
  slope_std_dev: N,
  k_std_dev: N,
  g_std_dev: N,
  depth_std_dev: N,
  dx_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.standardStepDepth(
        toSection(section, section_std_dev),
        {
          discharge: m(discharge, discharge_std_dev, "discharge"),
          n: m(n, n_std_dev, "n"),
          slope: m(slope, slope_std_dev, "slope"),
          k: m(k, k_std_dev, "k"),
          g: m(g, g_std_dev, "g"),
        },
        m(depth, depth_std_dev, "depth"),
        m(dx, dx_std_dev, "dx"),
      ),
    ),
  );
}

/**
 * function toCulvert(range: number[][]): Culvert { const row = range[0]; if (range.length !== 1 || row?.length !== CULVERT_FIELDS) { throw new ExcelError("#VALUE!", `culvert: expected one row of ${String(CULVERT_FIELDS)} cells`); } const [diameter, span, rise, length, n, entranceLoss, barrel] = row as [ number, number, number, number, number, number, number, ]; if (barrel !== 0 && barrel !== 1) { throw new ExcelError("#NUM!", "barrel: must be 0 (circle) or 1 (box)"); } return { diameter, span, rise, length, n, entrance_loss: entranceLoss, barrel }; }  /** Head loss of a barrel that flows full. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CULVERT_FULL_FLOW_LOSS_U
 * @param culvert One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param culvert_std_dev Standard deviation of culvert, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function culvert_full_flow_loss_u(
  culvert: Grid,
  discharge: N,
  k: N,
  g: N,
  culvert_std_dev: Grid,
  discharge_std_dev: N,
  k_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.culvertFullFlowLoss(
        toCulvert(culvert, culvert_std_dev),
        m(discharge, discharge_std_dev, "discharge"),
        m(k, k_std_dev, "k"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Headwater depth of a culvert under outlet control. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CULVERT_OUTLET_CONTROL_HEADWATER_U
 * @param culvert One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param outlet_depth Depth at the outlet, at least 0, a length.
 * @param slope Barrel slope, finite, dimensionless.
 * @param culvert_std_dev Standard deviation of culvert, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @param outlet_depth_std_dev Standard deviation of outlet_depth, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function culvert_outlet_control_headwater_u(
  culvert: Grid,
  discharge: N,
  k: N,
  g: N,
  outlet_depth: N,
  slope: N,
  culvert_std_dev: Grid,
  discharge_std_dev: N,
  k_std_dev: N,
  g_std_dev: N,
  outlet_depth_std_dev: N,
  slope_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.culvertOutletControlHeadwater(
        toCulvert(culvert, culvert_std_dev),
        m(discharge, discharge_std_dev, "discharge"),
        m(k, k_std_dev, "k"),
        m(g, g_std_dev, "g"),
        m(outlet_depth, outlet_depth_std_dev, "outlet_depth"),
        m(slope, slope_std_dev, "slope"),
      ),
    ),
  );
}

/**
 * Discharge of a barrel that flows full, from a head loss. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CULVERT_FULL_FLOW_DISCHARGE_U
 * @param culvert One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit.
 * @param loss Head loss, at least 0, a length.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param culvert_std_dev Standard deviation of culvert, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param loss_std_dev Standard deviation of loss, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function culvert_full_flow_discharge_u(
  culvert: Grid,
  loss: N,
  k: N,
  g: N,
  culvert_std_dev: Grid,
  loss_std_dev: N,
  k_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.culvertFullFlowDischarge(
        toCulvert(culvert, culvert_std_dev),
        m(loss, loss_std_dev, "loss"),
        m(k, k_std_dev, "k"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Discharge of a culvert under outlet control, from a headwater depth. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CULVERT_OUTLET_CONTROL_DISCHARGE_U
 * @param culvert One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit.
 * @param headwater Headwater depth, a length.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param outlet_depth Depth at the outlet, at least 0, a length.
 * @param slope Barrel slope, finite, dimensionless.
 * @param culvert_std_dev Standard deviation of culvert, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param headwater_std_dev Standard deviation of headwater, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @param outlet_depth_std_dev Standard deviation of outlet_depth, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function culvert_outlet_control_discharge_u(
  culvert: Grid,
  headwater: N,
  k: N,
  g: N,
  outlet_depth: N,
  slope: N,
  culvert_std_dev: Grid,
  headwater_std_dev: N,
  k_std_dev: N,
  g_std_dev: N,
  outlet_depth_std_dev: N,
  slope_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.culvertOutletControlDischarge(
        toCulvert(culvert, culvert_std_dev),
        m(headwater, headwater_std_dev, "headwater"),
        m(k, k_std_dev, "k"),
        m(g, g_std_dev, "g"),
        m(outlet_depth, outlet_depth_std_dev, "outlet_depth"),
        m(slope, slope_std_dev, "slope"),
      ),
    ),
  );
}

/**
 * function toSection(range: Grid): Section { const row = range[0]; if (range.length !== 1 || row?.length !== SECTION_FIELDS) { throw new ExcelError("#VALUE!", `section: expected one row of ${String(SECTION_FIELDS)} cells`); } const [width, bottomWidth, sideSlope, diameter, kind] = row as [N, N, N, N, N]; if (!Number.isInteger(kind) || kind < 0 || kind > 3) { throw new ExcelError( "#NUM!", "kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)", ); } return { width, bottom_width: bottomWidth, side_slope: sideSlope, diameter, kind }; }  /** Area of flow. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction FLOW_AREA_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function flow_area_u(
  section: Grid,
  depth: N,
  section_std_dev: Grid,
  depth_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.flowArea(toSection(section, section_std_dev), m(depth, depth_std_dev, "depth")),
    ),
  );
}

/**
 * Wetted perimeter. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction WETTED_PERIMETER_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function wetted_perimeter_u(
  section: Grid,
  depth: N,
  section_std_dev: Grid,
  depth_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.wettedPerimeter(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
      ),
    ),
  );
}

/**
 * Top width of the water surface. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction TOP_WIDTH_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function top_width_u(
  section: Grid,
  depth: N,
  section_std_dev: Grid,
  depth_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.topWidth(toSection(section, section_std_dev), m(depth, depth_std_dev, "depth")),
    ),
  );
}

/**
 * Hydraulic radius. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction HYDRAULIC_RADIUS_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function hydraulic_radius_u(
  section: Grid,
  depth: N,
  section_std_dev: Grid,
  depth_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.hydraulicRadius(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
      ),
    ),
  );
}

/**
 * Depth of the centroid of the flow area. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CENTROID_DEPTH_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function centroid_depth_u(
  section: Grid,
  depth: N,
  section_std_dev: Grid,
  depth_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.centroidDepth(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
      ),
    ),
  );
}

/**
 * Froude number. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction FROUDE_NUMBER_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function froude_number_u(
  section: Grid,
  depth: N,
  discharge: N,
  g: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.froudeNumber(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Critical depth. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CRITICAL_DEPTH_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function critical_depth_u(
  section: Grid,
  discharge: N,
  g: N,
  section_std_dev: Grid,
  discharge_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.criticalDepth(
        toSection(section, section_std_dev),
        m(discharge, discharge_std_dev, "discharge"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Specific energy. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction SPECIFIC_ENERGY_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function specific_energy_u(
  section: Grid,
  depth: N,
  discharge: N,
  g: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.specificEnergy(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Alternate depth with the same specific energy. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction ALTERNATE_DEPTH_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function alternate_depth_u(
  section: Grid,
  depth: N,
  discharge: N,
  g: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.alternateDepth(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Specific force. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction SPECIFIC_FORCE_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function specific_force_u(
  section: Grid,
  depth: N,
  discharge: N,
  g: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.specificForce(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Sequent depth of a hydraulic jump. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction SEQUENT_DEPTH_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function sequent_depth_u(
  section: Grid,
  depth: N,
  discharge: N,
  g: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.sequentDepth(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Head loss of a hydraulic jump. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction JUMP_HEAD_LOSS_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function jump_head_loss_u(
  section: Grid,
  depth: N,
  discharge: N,
  g: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.jumpHeadLoss(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Discharge over a rectangular weir. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction RECTANGULAR_WEIR_DISCHARGE_U
 * @param width Crest width, greater than 0, a length.
 * @param head Head over the crest, at least 0, a length.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param width_std_dev Standard deviation of width, in its unit; an empty cell counts as 0.
 * @param head_std_dev Standard deviation of head, in its unit; an empty cell counts as 0.
 * @param cd_std_dev Standard deviation of cd, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function rectangular_weir_discharge_u(
  width: N,
  head: N,
  cd: N,
  g: N,
  width_std_dev: N,
  head_std_dev: N,
  cd_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.rectangularWeirDischarge(
        m(width, width_std_dev, "width"),
        m(head, head_std_dev, "head"),
        m(cd, cd_std_dev, "cd"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Discharge over a V-notch weir. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction V_NOTCH_WEIR_DISCHARGE_U
 * @param angle Full notch angle, greater than 0 and less than pi, in radians.
 * @param head Head over the notch, at least 0, a length.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param angle_std_dev Standard deviation of angle, in its unit; an empty cell counts as 0.
 * @param head_std_dev Standard deviation of head, in its unit; an empty cell counts as 0.
 * @param cd_std_dev Standard deviation of cd, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function v_notch_weir_discharge_u(
  angle: N,
  head: N,
  cd: N,
  g: N,
  angle_std_dev: N,
  head_std_dev: N,
  cd_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.vNotchWeirDischarge(
        m(angle, angle_std_dev, "angle"),
        m(head, head_std_dev, "head"),
        m(cd, cd_std_dev, "cd"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Discharge over a broad-crested weir. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction BROAD_CRESTED_WEIR_DISCHARGE_U
 * @param width Crest width, greater than 0, a length.
 * @param head Head over the crest, at least 0, a length.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param width_std_dev Standard deviation of width, in its unit; an empty cell counts as 0.
 * @param head_std_dev Standard deviation of head, in its unit; an empty cell counts as 0.
 * @param cd_std_dev Standard deviation of cd, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function broad_crested_weir_discharge_u(
  width: N,
  head: N,
  cd: N,
  g: N,
  width_std_dev: N,
  head_std_dev: N,
  cd_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.broadCrestedWeirDischarge(
        m(width, width_std_dev, "width"),
        m(head, head_std_dev, "head"),
        m(cd, cd_std_dev, "cd"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Head over a rectangular weir from a discharge. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction RECTANGULAR_WEIR_HEAD_U
 * @param width Crest width, greater than 0, a length.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param width_std_dev Standard deviation of width, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param cd_std_dev Standard deviation of cd, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function rectangular_weir_head_u(
  width: N,
  discharge: N,
  cd: N,
  g: N,
  width_std_dev: N,
  discharge_std_dev: N,
  cd_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.rectangularWeirHead(
        m(width, width_std_dev, "width"),
        m(discharge, discharge_std_dev, "discharge"),
        m(cd, cd_std_dev, "cd"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Discharge over a trapezoidal weir. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction TRAPEZOIDAL_WEIR_DISCHARGE_U
 * @param width Crest width, greater than 0, a length.
 * @param side_slope Side slope, horizontal per vertical, at least 0, dimensionless.
 * @param head Head over the crest, at least 0, a length.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param width_std_dev Standard deviation of width, in its unit; an empty cell counts as 0.
 * @param side_slope_std_dev Standard deviation of side_slope, in its unit; an empty cell counts as 0.
 * @param head_std_dev Standard deviation of head, in its unit; an empty cell counts as 0.
 * @param cd_std_dev Standard deviation of cd, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function trapezoidal_weir_discharge_u(
  width: N,
  side_slope: N,
  head: N,
  cd: N,
  g: N,
  width_std_dev: N,
  side_slope_std_dev: N,
  head_std_dev: N,
  cd_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.trapezoidalWeirDischarge(
        m(width, width_std_dev, "width"),
        m(side_slope, side_slope_std_dev, "side_slope"),
        m(head, head_std_dev, "head"),
        m(cd, cd_std_dev, "cd"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Head over a trapezoidal weir from a discharge. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction TRAPEZOIDAL_WEIR_HEAD_U
 * @param width Crest width, greater than 0, a length.
 * @param side_slope Side slope, horizontal per vertical, at least 0, dimensionless.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param width_std_dev Standard deviation of width, in its unit; an empty cell counts as 0.
 * @param side_slope_std_dev Standard deviation of side_slope, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param cd_std_dev Standard deviation of cd, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function trapezoidal_weir_head_u(
  width: N,
  side_slope: N,
  discharge: N,
  cd: N,
  g: N,
  width_std_dev: N,
  side_slope_std_dev: N,
  discharge_std_dev: N,
  cd_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.trapezoidalWeirHead(
        m(width, width_std_dev, "width"),
        m(side_slope, side_slope_std_dev, "side_slope"),
        m(discharge, discharge_std_dev, "discharge"),
        m(cd, cd_std_dev, "cd"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Head over a V-notch weir from a discharge. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction V_NOTCH_WEIR_HEAD_U
 * @param angle Full notch angle, greater than 0 and less than pi, in radians.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param cd Caller-supplied discharge coefficient, greater than 0, dimensionless.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param angle_std_dev Standard deviation of angle, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param cd_std_dev Standard deviation of cd, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function v_notch_weir_head_u(
  angle: N,
  discharge: N,
  cd: N,
  g: N,
  angle_std_dev: N,
  discharge_std_dev: N,
  cd_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.vNotchWeirHead(
        m(angle, angle_std_dev, "angle"),
        m(discharge, discharge_std_dev, "discharge"),
        m(cd, cd_std_dev, "cd"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Minimum specific energy. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction MINIMUM_SPECIFIC_ENERGY_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param discharge Discharge, at least 0, in the unit of the lengths cubed per second.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function minimum_specific_energy_u(
  section: Grid,
  discharge: N,
  g: N,
  section_std_dev: Grid,
  discharge_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.minimumSpecificEnergy(
        toSection(section, section_std_dev),
        m(discharge, discharge_std_dev, "discharge"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Discharge at a depth and a specific energy. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction ENERGY_DISCHARGE_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, at least 0, a length.
 * @param energy Specific energy, greater than 0, a length.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param energy_std_dev Standard deviation of energy, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function energy_discharge_u(
  section: Grid,
  depth: N,
  energy: N,
  g: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  energy_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.energyDischarge(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(energy, energy_std_dev, "energy"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Largest discharge at a specific energy. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction MAX_DISCHARGE_AT_ENERGY_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param energy Specific energy, greater than 0, a length.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param energy_std_dev Standard deviation of energy, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function max_discharge_at_energy_u(
  section: Grid,
  energy: N,
  g: N,
  section_std_dev: Grid,
  energy_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.maxDischargeAtEnergy(
        toSection(section, section_std_dev),
        m(energy, energy_std_dev, "energy"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}

/**
 * Manning roughness from a known flow. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction MANNING_ROUGHNESS_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param slope Bed slope, greater than 0, dimensionless.
 * @param k Unit constant, greater than 0 (1 in SI, 1.486 in US customary units).
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @param k_std_dev Standard deviation of k, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function manning_roughness_u(
  section: Grid,
  depth: N,
  discharge: N,
  slope: N,
  k: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  slope_std_dev: N,
  k_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.manningRoughness(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(slope, slope_std_dev, "slope"),
        m(k, k_std_dev, "k"),
      ),
    ),
  );
}

/**
 * Chezy coefficient from a known flow. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction CHEZY_COEFFICIENT_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param discharge Discharge, greater than 0, in the unit of the lengths cubed per second.
 * @param slope Bed slope, greater than 0, dimensionless.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param discharge_std_dev Standard deviation of discharge, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function chezy_coefficient_u(
  section: Grid,
  depth: N,
  discharge: N,
  slope: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  discharge_std_dev: N,
  slope_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.chezyCoefficient(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(discharge, discharge_std_dev, "discharge"),
        m(slope, slope_std_dev, "slope"),
      ),
    ),
  );
}

/**
 * Mean shear stress on the boundary. With a standard deviation for each input; returns a row: value, std_dev, note.
 * @customfunction MEAN_BOUNDARY_SHEAR_STRESS_U
 * @param section One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit.
 * @param depth Depth, greater than 0, a length (at most the diameter for a circle).
 * @param slope Bed slope, at least 0, dimensionless.
 * @param density Fluid density, greater than 0, in mass per volume.
 * @param g Gravity, greater than 0, in the unit of the lengths per second squared.
 * @param section_std_dev Standard deviation of section, in its unit; an empty cell counts as 0; same shape as the input (the kind cell is ignored).
 * @param depth_std_dev Standard deviation of depth, in its unit; an empty cell counts as 0.
 * @param slope_std_dev Standard deviation of slope, in its unit; an empty cell counts as 0.
 * @param density_std_dev Standard deviation of density, in its unit; an empty cell counts as 0.
 * @param g_std_dev Standard deviation of g, in its unit; an empty cell counts as 0.
 * @returns One row: value, std_dev, note. The note is empty or holds the near_limit warning.
 */
export function mean_boundary_shear_stress_u(
  section: Grid,
  depth: N,
  slope: N,
  density: N,
  g: N,
  section_std_dev: Grid,
  depth_std_dev: N,
  slope_std_dev: N,
  density_std_dev: N,
  g_std_dev: N,
): Cell[][] {
  return call(() =>
    row(
      engine().f64.meanBoundaryShearStress(
        toSection(section, section_std_dev),
        m(depth, depth_std_dev, "depth"),
        m(slope, slope_std_dev, "slope"),
        m(density, density_std_dev, "density"),
        m(g, g_std_dev, "g"),
      ),
    ),
  );
}
