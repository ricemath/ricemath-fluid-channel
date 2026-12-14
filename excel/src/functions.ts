import type { Culvert } from '../../wasm/js/fluid-channel.d.ts';
import { call, engine } from './engine.ts';
import { ExcelError } from './engine.ts';

const CULVERT_FIELDS = 7;

/** Reads a culvert from a one-row range in field order; checks the barrel enum. */
function toCulvert(range: number[][]): Culvert {
  const row = range[0];
  if (range.length !== 1 || row === undefined || row.length !== CULVERT_FIELDS) {
    throw new ExcelError('#VALUE!', `culvert: expected one row of ${String(CULVERT_FIELDS)} cells`);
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
    throw new ExcelError('#NUM!', 'barrel: must be 0 (circle) or 1 (box)');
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
