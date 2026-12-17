/** Plain ABI records; unused section and barrel dimensions are ignored. */
export interface Section { width: number; bottom_width: number; side_slope: number; diameter: number; kind: number }
export interface Culvert { diameter: number; span: number; rise: number; length: number; n: number; entrance_loss: number; barrel: number }
export interface Reach { discharge: number; n: number; slope: number; k: number; g: number }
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
  chezyDischarge(section: Section, depth: number, c: number, slope: number): ScalarResult;
  criticalSlope(section: Section, discharge: number, n: number, k: number, g: number): ScalarResult;
  normalDepth(section: Section, discharge: number, n: number, slope: number, k: number): ScalarResult;
  chezyNormalDepth(section: Section, discharge: number, c: number, slope: number): ScalarResult;
  frictionSlope(section: Section, depth: number, discharge: number, n: number, k: number): ScalarResult;
  gvfSlope(section: Section, depth: number, discharge: number, n: number, slope: number, k: number, g: number): ScalarResult;
  standardStepDepth(section: Section, reach: Reach, depth: number, dx: number): ScalarResult;
  directStepLength(section: Section, reach: Reach, depths: readonly [number, number], steps: number): ScalarResult;
  culvertFullFlowLoss(culvert: Culvert, discharge: number, k: number, g: number): ScalarResult;
  culvertOutletControlHeadwater(culvert: Culvert, discharge: number, k: number, g: number, outlet_depth: number, slope: number): ScalarResult;
  flowArea(section: Section, depth: number): ScalarResult;
  wettedPerimeter(section: Section, depth: number): ScalarResult;
  topWidth(section: Section, depth: number): ScalarResult;
  hydraulicRadius(section: Section, depth: number): ScalarResult;
  centroidDepth(section: Section, depth: number): ScalarResult;
  froudeNumber(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  criticalDepth(section: Section, discharge: number, g: number): ScalarResult;
  specificEnergy(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  alternateDepth(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  specificForce(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  sequentDepth(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  jumpHeadLoss(section: Section, depth: number, discharge: number, g: number): ScalarResult;
  rectangularWeirDischarge(width: number, head: number, cd: number, g: number): ScalarResult;
  vNotchWeirDischarge(angle: number, head: number, cd: number, g: number): ScalarResult;
  broadCrestedWeirDischarge(width: number, head: number, cd: number, g: number): ScalarResult;
  rectangularWeirHead(width: number, discharge: number, cd: number, g: number): ScalarResult;
  culvertFullFlowDischarge(culvert: Culvert, loss: number, k: number, g: number): ScalarResult;
  culvertOutletControlDischarge(culvert: Culvert, headwater: number, k: number, g: number, outlet_depth: number, slope: number): ScalarResult;
  minimumSpecificEnergy(section: Section, discharge: number, g: number): ScalarResult;
  energyDischarge(section: Section, depth: number, energy: number, g: number): ScalarResult;
  maxDischargeAtEnergy(section: Section, energy: number, g: number): ScalarResult;
  profileClass(section: Section, depth: number, discharge: number, n: number, slope: number, k: number, g: number): ScalarResult;
  standardStepProfile(section: Section, reach: Reach, depth: number, stations: readonly number[], depths: readonly number[]): ProfileResult;
  manningRoughness(section: Section, depth: number, discharge: number, slope: number, k: number): ScalarResult;
  chezyCoefficient(section: Section, depth: number, discharge: number, slope: number): ScalarResult;
  meanBoundaryShearStress(section: Section, depth: number, slope: number, density: number, g: number): ScalarResult;
  trapezoidalWeirDischarge(width: number, side_slope: number, head: number, cd: number, g: number): ScalarResult;
  trapezoidalWeirHead(width: number, side_slope: number, discharge: number, cd: number, g: number): ScalarResult;
  vNotchWeirHead(angle: number, discharge: number, cd: number, g: number): ScalarResult;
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
  parabolaWettedPerimeter(c: number, depth: number): number;
  parabolaTopWidth(c: number, depth: number): number;
  parabolaHydraulicRadius(c: number, depth: number): number;
  compoundFlowArea(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number): number;
  compoundWettedPerimeter(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number): number;
  compoundTopWidth(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number): number;
  compoundHydraulicRadius(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number): number;
  compoundConveyanceDcm(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number, nMain: number, nPlain: number, k: number): number;
  compoundConveyanceScm(bottomWidth: number, sideSlope: number, bankHeight: number, leftWidth: number, rightWidth: number, depth: number, nMain: number, nPlain: number, k: number): number;
  shieldsParameter(shearStress: number, sedimentDensity: number, waterDensity: number, grainDiameter: number, g: number): number;
  criticalShearStress(criticalShields: number, sedimentDensity: number, waterDensity: number, grainDiameter: number, g: number): number;
  bedloadMpm(shearStress: number, criticalShields: number, sedimentDensity: number, waterDensity: number, grainDiameter: number, g: number): number;
  bedloadEb(shearStress: number, criticalShields: number, sedimentDensity: number, waterDensity: number, grainDiameter: number, g: number, viscosity: number): number;
}

/** Load the parabola, compound-section and sediment functions; `source` is as for `load`. */
export declare function loadExpansion(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<{f64: Expansion; f32: Expansion}>;
