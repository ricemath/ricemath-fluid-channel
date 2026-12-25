/** Plain ABI records; unused section and barrel dimensions are ignored. */
export interface Section { width: number; bottom_width: number; side_slope: number; diameter: number; kind: number }
export interface Culvert { diameter: number; span: number; rise: number; length: number; n: number; entrance_loss: number; barrel: number }
export interface Reach { discharge: number; n: number; slope: number; k: number; g: number }
/** A measured input: a nominal value and its standard deviation (independent of the other inputs). */
export interface Measure { value: number; stdDev: number }
export type Measured = number | Measure;
/** Plain ABI records whose numeric fields may be measured; `kind` and `barrel` stay numbers. */
export interface MeasuredSection { width: Measured; bottom_width: Measured; side_slope: Measured; diameter: Measured; kind: number }
export interface MeasuredCulvert { diameter: Measured; span: Measured; rise: Measured; length: Measured; n: Measured; entrance_loss: Measured; barrel: number }
export interface MeasuredReach { discharge: Measured; n: Measured; slope: Measured; k: Measured; g: Measured }
/** `inputs` names the core deviation slots ('' for a slot that the section kind does not use);
 * `gradient` holds the partial derivative for each slot, in that order. */
export interface MeasuredResult {
  value: number;
  stdDev: number;
  gradient: number[];
  inputs: string[];
  warnings: {kind: 'near_limit'; input: string}[];
}
export type ScalarResult = number;
export type ProfileResult = readonly number[];
export type Result = ScalarResult | ProfileResult;
export declare const STATUS: Readonly<{OK: 0; INVALID_INPUT: 1; OUT_OF_RANGE: 2; NO_VALUE: 3; NO_CONVERGENCE: 4; NULL_POINTER: 5; PANIC: 6; UNKNOWN_ERROR: 7; BAD_CALL: 100}>;
export declare class FluidChannelError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export interface Functions {
  call(name: string, args: ArrayLike<number>): Result;
  manningDischarge(section: Section, depth: number, n: number, slope: number, k: number): ScalarResult;
  manningDischarge(section: MeasuredSection, depth: Measured, n: Measured, slope: Measured, k: Measured): MeasuredResult;
  chezyDischarge(section: Section, depth: number, c: number, slope: number): ScalarResult;
  chezyDischarge(section: MeasuredSection, depth: Measured, c: Measured, slope: Measured): MeasuredResult;
  criticalSlope(section: Section, discharge: number, n: number, k: number, g: number): ScalarResult;
  criticalSlope(section: MeasuredSection, discharge: Measured, n: Measured, k: Measured, g: Measured): MeasuredResult;
  normalDepth(section: Section, discharge: number, n: number, slope: number, k: number): ScalarResult;
  normalDepth(section: MeasuredSection, discharge: Measured, n: Measured, slope: Measured, k: Measured): MeasuredResult;
  chezyNormalDepth(section: Section, discharge: number, c: number, slope: number): ScalarResult;
  chezyNormalDepth(section: MeasuredSection, discharge: Measured, c: Measured, slope: Measured): MeasuredResult;
  frictionSlope(section: Section, depth: number, discharge: number, n: number, k: number): ScalarResult;
  frictionSlope(section: MeasuredSection, depth: Measured, discharge: Measured, n: Measured, k: Measured): MeasuredResult;
  gvfSlope(section: Section, depth: number, discharge: number, n: number, slope: number, k: number, g: number): ScalarResult;
  gvfSlope(section: MeasuredSection, depth: Measured, discharge: Measured, n: Measured, slope: Measured, k: Measured, g: Measured): MeasuredResult;
  standardStepDepth(section: Section, reach: Reach, depth: number, dx: number): ScalarResult;
  standardStepDepth(section: MeasuredSection, reach: MeasuredReach, depth: Measured, dx: Measured): MeasuredResult;
  directStepLength(section: Section, reach: Reach, depths: readonly [number, number], steps: number): ScalarResult;
  culvertFullFlowLoss(culvert: Culvert, discharge: number, k: number, g: number): ScalarResult;
  culvertFullFlowLoss(culvert: MeasuredCulvert, discharge: Measured, k: Measured, g: Measured): MeasuredResult;
  culvertOutletControlHeadwater(culvert: Culvert, discharge: number, k: number, g: number, outlet_depth: number, slope: number): ScalarResult;
  culvertOutletControlHeadwater(culvert: MeasuredCulvert, discharge: Measured, k: Measured, g: Measured, outlet_depth: Measured, slope: Measured): MeasuredResult;
  flowArea(section: Section, depth: number): ScalarResult;
  flowArea(section: MeasuredSection, depth: Measured): MeasuredResult;
  wettedPerimeter(section: Section, depth: number): ScalarResult;
  wettedPerimeter(section: MeasuredSection, depth: Measured): MeasuredResult;
  topWidth(section: Section, depth: number): ScalarResult;
  topWidth(section: MeasuredSection, depth: Measured): MeasuredResult;
  hydraulicRadius(section: Section, depth: number): ScalarResult;
  hydraulicRadius(section: MeasuredSection, depth: Measured): MeasuredResult;
  centroidDepth(section: Section, depth: number): ScalarResult;
  centroidDepth(section: MeasuredSection, depth: Measured): MeasuredResult;
  froudeNumber(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  froudeNumber(section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured): MeasuredResult;
  criticalDepth(section: Section, discharge: number, g: number): ScalarResult;
  criticalDepth(section: MeasuredSection, discharge: Measured, g: Measured): MeasuredResult;
  specificEnergy(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  specificEnergy(section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured): MeasuredResult;
  alternateDepth(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  alternateDepth(section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured): MeasuredResult;
  specificForce(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  specificForce(section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured): MeasuredResult;
  sequentDepth(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  sequentDepth(section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured): MeasuredResult;
  jumpHeadLoss(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  jumpHeadLoss(section: MeasuredSection, depth: Measured, discharge: Measured, g: Measured): MeasuredResult;
  rectangularWeirDischarge(width: number, head: number, cd: number, g: number): ScalarResult;
  rectangularWeirDischarge(width: Measured, head: Measured, cd: Measured, g: Measured): MeasuredResult;
  vNotchWeirDischarge(angle: number, head: number, cd: number, g: number): ScalarResult;
  vNotchWeirDischarge(angle: Measured, head: Measured, cd: Measured, g: Measured): MeasuredResult;
  broadCrestedWeirDischarge(width: number, head: number, cd: number, g: number): ScalarResult;
  broadCrestedWeirDischarge(width: Measured, head: Measured, cd: Measured, g: Measured): MeasuredResult;
  rectangularWeirHead(width: number, discharge: number, cd: number, g: number): ScalarResult;
  rectangularWeirHead(width: Measured, discharge: Measured, cd: Measured, g: Measured): MeasuredResult;
  culvertFullFlowDischarge(culvert: Culvert, loss: number, k: number, g: number): ScalarResult;
  culvertFullFlowDischarge(culvert: MeasuredCulvert, loss: Measured, k: Measured, g: Measured): MeasuredResult;
  culvertOutletControlDischarge(culvert: Culvert, headwater: number, k: number, g: number, outlet_depth: number, slope: number): ScalarResult;
  culvertOutletControlDischarge(culvert: MeasuredCulvert, headwater: Measured, k: Measured, g: Measured, outlet_depth: Measured, slope: Measured): MeasuredResult;
  minimumSpecificEnergy(section: Section, discharge: number, g: number): ScalarResult;
  minimumSpecificEnergy(section: MeasuredSection, discharge: Measured, g: Measured): MeasuredResult;
  energyDischarge(section: Section, depth: number, energy: number, g: number): ScalarResult;
  energyDischarge(section: MeasuredSection, depth: Measured, energy: Measured, g: Measured): MeasuredResult;
  maxDischargeAtEnergy(section: Section, energy: number, g: number): ScalarResult;
  maxDischargeAtEnergy(section: MeasuredSection, energy: Measured, g: Measured): MeasuredResult;
  profileClass(section: Section, depth: number, discharge: number, n: number, slope: number, k: number, g: number): ScalarResult;
  standardStepProfile(section: Section, reach: Reach, depth: number, stations: readonly number[], depths: readonly number[]): ProfileResult;
  manningRoughness(section: Section, depth: number, discharge: number, slope: number, k: number): ScalarResult;
  manningRoughness(section: MeasuredSection, depth: Measured, discharge: Measured, slope: Measured, k: Measured): MeasuredResult;
  chezyCoefficient(section: Section, depth: number, discharge: number, slope: number): ScalarResult;
  chezyCoefficient(section: MeasuredSection, depth: Measured, discharge: Measured, slope: Measured): MeasuredResult;
  meanBoundaryShearStress(section: Section, depth: number, slope: number, density: number, g: number): ScalarResult;
  meanBoundaryShearStress(section: MeasuredSection, depth: Measured, slope: Measured, density: Measured, g: Measured): MeasuredResult;
  trapezoidalWeirDischarge(width: number, side_slope: number, head: number, cd: number, g: number): ScalarResult;
  trapezoidalWeirDischarge(width: Measured, side_slope: Measured, head: Measured, cd: Measured, g: Measured): MeasuredResult;
  trapezoidalWeirHead(width: number, side_slope: number, discharge: number, cd: number, g: number): ScalarResult;
  trapezoidalWeirHead(width: Measured, side_slope: Measured, discharge: Measured, cd: Measured, g: Measured): MeasuredResult;
  vNotchWeirHead(angle: number, discharge: number, cd: number, g: number): ScalarResult;
  vNotchWeirHead(angle: Measured, discharge: Measured, cd: Measured, g: Measured): MeasuredResult;
}
export interface FluidChannel {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Readonly<Functions>;
  readonly f32: Readonly<Functions>;
}
/** With no argument, loads the fluid-channel.wasm file packaged next to the JavaScript file. */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Readonly<FluidChannel>>;

/** Parabola, compound-section and sediment functions. Each throws `FluidChannelError`. */
export interface Expansion {
  parabolaArea(c: number, depth: number): number;
  parabolaArea(c: Measured, depth: Measured): MeasuredResult;
  parabolaWettedPerimeter(c: number, depth: number): number;
  parabolaWettedPerimeter(c: Measured, depth: Measured): MeasuredResult;
  parabolaTopWidth(c: number, depth: number): number;
  parabolaTopWidth(c: Measured, depth: Measured): MeasuredResult;
  parabolaHydraulicRadius(c: number, depth: number): number;
  parabolaHydraulicRadius(c: Measured, depth: Measured): MeasuredResult;
  compoundFlowArea(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number): number;
  compoundFlowArea(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured): MeasuredResult;
  compoundWettedPerimeter(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number): number;
  compoundWettedPerimeter(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured): MeasuredResult;
  compoundTopWidth(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number): number;
  compoundTopWidth(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured): MeasuredResult;
  compoundHydraulicRadius(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number): number;
  compoundHydraulicRadius(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured): MeasuredResult;
  compoundConveyanceDcm(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number, nMain: number, nPlain: number, k: number): number;
  compoundConveyanceDcm(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured, nMain: Measured, nPlain: Measured, k: Measured): MeasuredResult;
  compoundConveyanceScm(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number, nMain: number, nPlain: number, k: number): number;
  compoundConveyanceScm(bottomWidth: Measured, sideSlope: Measured, bankHeight: Measured, leftWidth: Measured, rightWidth: Measured, depth: Measured, nMain: Measured, nPlain: Measured, k: Measured): MeasuredResult;
  shieldsParameter(shearStress: number, sedimentDensity: number, waterDensity: number, grainDiameter: number, g: number): number;
  shieldsParameter(shearStress: Measured, sedimentDensity: Measured, waterDensity: Measured, grainDiameter: Measured, g: Measured): MeasuredResult;
  criticalShearStress(criticalShields: number, sedimentDensity: number, waterDensity: number, grainDiameter: number, g: number): number;
  criticalShearStress(criticalShields: Measured, sedimentDensity: Measured, waterDensity: Measured, grainDiameter: Measured, g: Measured): MeasuredResult;
  bedloadMpm(shearStress: number, criticalShields: number, sedimentDensity: number, waterDensity: number, grainDiameter: number, g: number): number;
  bedloadMpm(shearStress: Measured, criticalShields: Measured, sedimentDensity: Measured, waterDensity: Measured, grainDiameter: Measured, g: Measured): MeasuredResult;
  bedloadEb(shearStress: number, criticalShields: number, sedimentDensity: number, waterDensity: number, grainDiameter: number, g: number, viscosity: number): number;
  bedloadEb(shearStress: Measured, criticalShields: Measured, sedimentDensity: Measured, waterDensity: Measured, grainDiameter: Measured, g: Measured, viscosity: Measured): MeasuredResult;
}

/** Load the parabola, compound-section and sediment functions; `source` is as for `load`. */
export declare function loadExpansion(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<{f64: Expansion; f32: Expansion}>;
