/** @typedef {{width: number, bottom_width: number, side_slope: number, diameter: number, kind: number}} Section */
/** @typedef {{diameter: number, span: number, rise: number, length: number, n: number, entrance_loss: number, barrel: number}} Culvert */
/** @typedef {{discharge: number, n: number, slope: number, k: number, g: number}} Reach */
/** @typedef {number | readonly number[]} Result */
/** @typedef {number | Section | Culvert | Reach | readonly number[]} Argument */
/** @typedef {{call: (name: string, args: ArrayLike<number>) => Result} & Record<string, (...args: any[]) => Result>} Functions */

/** C error kinds; a core status also encodes the argument position. */
export const STATUS = Object.freeze({OK: 0, INVALID_INPUT: 1, OUT_OF_RANGE: 2,
  NO_VALUE: 3, NO_CONVERGENCE: 4, NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7, BAD_CALL: 100});

/** A core error or malformed wrapper call. */
export class FluidChannelError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'FluidChannelError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Member name, module function name, ordered argument names. No function numbers.
/** @type {readonly (readonly [string, string, string])[]} */
const members = [
  ['manningDischarge', 'manning_discharge', 'section depth n slope k'],
  ['chezyDischarge', 'chezy_discharge', 'section depth c slope'],
  ['criticalSlope', 'critical_slope', 'section discharge n k g'],
  ['normalDepth', 'normal_depth', 'section discharge n slope k'],
  ['chezyNormalDepth', 'chezy_normal_depth', 'section discharge c slope'],
  ['frictionSlope', 'friction_slope', 'section depth discharge n k'],
  ['gvfSlope', 'gvf_slope', 'section depth discharge n slope k g'],
  ['standardStepDepth', 'standard_step_depth', 'section reach depth dx'],
  ['directStepLength', 'direct_step_length', 'section reach depths steps'],
  ['culvertFullFlowLoss', 'culvert_full_flow_loss', 'culvert discharge k g'],
  ['culvertOutletControlHeadwater', 'culvert_outlet_control_headwater', 'culvert discharge k g outlet_depth slope'],
  ['flowArea', 'flow_area', 'section depth'],
  ['wettedPerimeter', 'wetted_perimeter', 'section depth'],
  ['topWidth', 'top_width', 'section depth'],
  ['hydraulicRadius', 'hydraulic_radius', 'section depth'],
  ['centroidDepth', 'centroid_depth', 'section depth'],
  ['froudeNumber', 'froude_number', 'section depth discharge g'],
  ['criticalDepth', 'critical_depth', 'section discharge g'],
  ['specificEnergy', 'specific_energy', 'section depth discharge g'],
  ['alternateDepth', 'alternate_depth', 'section depth discharge g'],
  ['specificForce', 'specific_force', 'section depth discharge g'],
  ['sequentDepth', 'sequent_depth', 'section depth discharge g'],
  ['jumpHeadLoss', 'jump_head_loss', 'section depth discharge g'],
  ['rectangularWeirDischarge', 'rectangular_weir_discharge', 'width head cd g'],
  ['vNotchWeirDischarge', 'v_notch_weir_discharge', 'angle head cd g'],
  ['broadCrestedWeirDischarge', 'broad_crested_weir_discharge', 'width head cd g'],
  ['rectangularWeirHead', 'rectangular_weir_head', 'width discharge cd g'],
  ['culvertFullFlowDischarge', 'culvert_full_flow_discharge', 'culvert loss k g'],
  ['culvertOutletControlDischarge', 'culvert_outlet_control_discharge', 'culvert headwater k g outlet_depth slope'],
  ['minimumSpecificEnergy', 'minimum_specific_energy', 'section discharge g'],
  ['energyDischarge', 'energy_discharge', 'section depth energy g'],
  ['maxDischargeAtEnergy', 'max_discharge_at_energy', 'section energy g'],
  ['profileClass', 'profile_class', 'section depth discharge n slope k g'],
  ['standardStepProfile', 'standard_step_profile', 'section reach depth stations depths'],
  ['manningRoughness', 'manning_roughness', 'section depth discharge slope k'],
  ['chezyCoefficient', 'chezy_coefficient', 'section depth discharge slope'],
  ['meanBoundaryShearStress', 'mean_boundary_shear_stress', 'section depth slope density g'],
  ['trapezoidalWeirDischarge', 'trapezoidal_weir_discharge', 'width side_slope head cd g'],
  ['trapezoidalWeirHead', 'trapezoidal_weir_head', 'width side_slope discharge cd g'],
  ['vNotchWeirHead', 'v_notch_weir_head', 'angle discharge cd g'],
];
/** @type {Record<string, readonly string[]>} */
const records = {section: ['width', 'bottom_width', 'side_slope', 'diameter', 'kind'],
  culvert: ['diameter', 'span', 'rise', 'length', 'n', 'entrance_loss', 'barrel'],
  reach: ['discharge', 'n', 'slope', 'k', 'g']};
/** @param {string} reason @returns {never} */
function badCall(reason) { throw new FluidChannelError(STATUS.BAD_CALL, 'bad_call', '', reason); }

/** File name of the module that the npm package ships next to this file. */
const packagedFile = 'fluid-channel.wasm';

/** Read the packaged module: node:fs for a file URL (Node), fetch for other URLs (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(packagedFile, import.meta.url);
  if (url.protocol === 'file:') {
    // Specifiers in variables: the wrapper type check runs without Node type declarations.
    const fsModule = 'node:fs/promises';
    const urlModule = 'node:url';
    const {readFile} = await import(fsModule);
    const {fileURLToPath} = await import(urlModule);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) badCall(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate supplied bytes or a compiled module, without imports. With no argument, read the
 * module packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: Functions, f32: Functions}>}
 */
export async function load(source) {
  const input = source === undefined ? await packagedBytes() : source;
  const module = input instanceof WebAssembly.Module ? input : await WebAssembly.compile(
    /** @type {BufferSource} */ (ArrayBuffer.isView(input)
      ? new Uint8Array(/** @type {ArrayBufferView} */ (input).buffer,
        /** @type {ArrayBufferView} */ (input).byteOffset,
        /** @type {ArrayBufferView} */ (input).byteLength)
      : input));
  const instance = await WebAssembly.instantiate(module, {});
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {...number} args @returns {number} */
  const invoke = (name, ...args) => {
    const fn = /** @type {(...args: number[]) => number} */ (exports[`rm_fluidchannel_wasm_${name}`]);
    return fn(...args) >>> 0;
  };
  const decoder = new TextDecoder();
  /** @param {number} pointer @param {number} [limit] */
  const text = (pointer, limit = memory.buffer.byteLength - pointer) => {
    const bytes = new Uint8Array(memory.buffer, pointer, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const version = text(invoke('version'));
  const functionNames = Object.freeze(Array.from({length: invoke('function_count')},
    (_, index) => text(invoke('function_name', index))));
  /** @param {string} callExport @returns {Functions} */
  const precision = (callExport) => {
    /** @param {string} name @param {ArrayLike<number>} args @returns {Result} */
    const call = (name, args) => {
      const index = functionNames.indexOf(name);
      if (index < 0) badCall(`unknown function: ${name}`);
      if (!args || !Number.isInteger(args.length) || args.length < 0 || args.length > 16777216) badCall('invalid argument list');
      // Snapshot inputs before allocation can detach a caller's memory view.
      const values = Array.from(args);
      if (values.some(value => typeof value !== 'number')) badCall('expected numbers');
      const pointer = invoke('args', values.length);
      if (!pointer) badCall('invalid allocation');
      let view = new DataView(memory.buffer);
      values.forEach((value, i) => view.setFloat64(pointer + 8 * i, value, true));
      const status = invoke(callExport, index);
      if (status !== STATUS.OK) {
        const detail = invoke('error_ptr');
        const code = text(invoke('status_name', status));
        throw new FluidChannelError(status, code, text(detail + 48, 32), text(detail + 80, 128));
      }
      const start = invoke('result_ptr');
      const length = invoke('result_len');
      view = new DataView(memory.buffer);
      const result = Array.from({length}, (_, i) => view.getFloat64(start + 8 * i, true));
      return name === 'standard_step_profile' ? Object.freeze(result) : result[0];
    };
    const functions = /** @type {Functions} */ ({call});
    for (const [member, name, names] of members) {
      const arguments_ = names.split(' ');
      functions[member] = (/** @type {Argument[]} */ ...args) => {
        if (args.length !== arguments_.length) badCall(`wrong argument count: ${member}`);
        /** @type {number[]} */
        const flat = [];
        arguments_.forEach((argument, i) => {
          const value = args[i];
          const fields = records[argument];
          if (fields) {
            if (value === null || typeof value !== 'object') badCall(`expected ${argument} record`);
            const record = /** @type {Record<string, number>} */ (value);
            flat.push(...fields.map(field => record[field]));
          } else if (argument === 'stations' || argument === 'depths') {
            if (!Array.isArray(value)) badCall(`expected ${argument} array`);
            const list = /** @type {number[]} */ (value);
            if (argument === 'stations') flat.push(list.length);
            for (const item of list) flat.push(item);
          } else {
            flat.push(/** @type {number} */ (value));
          }
        });
        return call(name, flat);
      };
    }
    return Object.freeze(functions);
  };
  return Object.freeze({version, exports, functionNames, f64: precision('call'), f32: precision('call_f32')});
}

// Parabola, compound-section and sediment functions, in the order of the module's numbers.
/** @type {readonly (readonly [string, number])[]} */
const expansion = [
  ['parabolaArea', 2], ['parabolaWettedPerimeter', 2], ['parabolaTopWidth', 2],
  ['parabolaHydraulicRadius', 2], ['compoundFlowArea', 6], ['compoundWettedPerimeter', 6],
  ['compoundTopWidth', 6], ['compoundHydraulicRadius', 6], ['compoundConveyanceDcm', 9],
  ['compoundConveyanceScm', 9], ['shieldsParameter', 5], ['criticalShearStress', 5],
  ['bedloadMpm', 6], ['bedloadEb', 7],
];

/** Load the parabola, compound-section and sediment functions; `source` is as for `load`.
 * Each takes its numbers in the order of the C header ricemath_fluidchannel_expansion.h.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{f64: Expansion, f32: Expansion}>}
 */
export async function loadExpansion(source) {
  const {exports} = await load(source);
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {...number} args @returns {number} */
  const invoke = (name, ...args) => {
    const fn = /** @type {(...args: number[]) => number} */ (exports[`rm_fluidchannel_wasm_${name}`]);
    return fn(...args) >>> 0;
  };
  const decoder = new TextDecoder();
  /** @param {number} pointer @param {number} limit */
  const text = (pointer, limit) => {
    const bytes = new Uint8Array(memory.buffer, pointer, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  /** @param {string} callExport @returns {Expansion} */
  const precision = (callExport) => Object.freeze(/** @type {Expansion} */ (Object.fromEntries(
    expansion.map(([member, count], index) => [member, (/** @type {number[]} */ ...args) => {
      if (args.length !== count) badCall(`wrong argument count: ${member}`);
      if (args.some(value => typeof value !== 'number')) badCall('expected numbers');
      const pointer = invoke('args', count);
      if (!pointer) badCall('invalid allocation');
      const input = new DataView(memory.buffer);
      args.forEach((value, i) => input.setFloat64(pointer + 8 * i, value, true));
      const status = invoke(callExport, index);
      if (status !== STATUS.OK) {
        const detail = invoke('error_ptr');
        const name = invoke('status_name', status);
        throw new FluidChannelError(status, text(name, memory.buffer.byteLength - name),
          text(detail + 48, 32), text(detail + 80, 128));
      }
      return new DataView(memory.buffer).getFloat64(invoke('result_ptr'), true);
    }]))));
  return Object.freeze({f64: precision('expansion_call'), f32: precision('expansion_call_f32')});
}
