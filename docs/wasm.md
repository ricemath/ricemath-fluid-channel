# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module and numbered core calls | done |
| 2: JavaScript wrapper | done |
| 3: types check and fixture replay gate | done |
| 4: wrapper guide and example | done |

## Install from npm

Run this command:

```sh
npm install @ricemath/fluid-channel
```

Use Node 22 or later.
Read the [npm page](https://www.npmjs.com/package/@ricemath/fluid-channel) for examples.
The text below tells how to build the module from source.

## Module ABI

No imports or wasm-bindgen. Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-fluid-channel-wasm`. Addresses are unsigned 32-bit byte offsets in exported memory. Lists contain little-endian f64 values (8-byte alignment). Call `rm_fluidchannel_wasm_args(count)` to allocate inputs, write them through a fresh memory view, then call `rm_fluidchannel_wasm_call(function)` or `rm_fluidchannel_wasm_call_f32(function)`. Read `rm_fluidchannel_wasm_result_ptr()` and `rm_fluidchannel_wasm_result_len()` after success. The f32 call rounds each float argument to f32 and widens each result to f64. Tags, counts and steps remain integers. Allocation or calls can grow memory: recreate JavaScript views afterwards. Pointers remain valid until the next allocation or call. Invalid allocation returns 0 and makes the next call malformed. Every allocation and call clears results. `rm_fluidchannel_wasm_error_ptr()` addresses the C error detail (208 bytes): code i32 at 0, set u32 at 4, expected/found/index u64 at 8/16/24, expected_value/found_value f64 at 32/40, field UTF-8[32] at 48, reason UTF-8[128] at 80. All numbers except code are zero. Text fields are NUL-terminated. Success resets detail. Status is 0, the C error code (kind + 256 times one-based C argument position), or 100 (`bad_call`). Kinds are 1 invalid_input, 2 out_of_range, 3 no_value, 4 no_convergence, 5 null_pointer, 6 panic, 7 unknown_error. Appended calls use their listed core argument positions; existing step calls retain C reach grouping. `rm_fluidchannel_wasm_status_name(status)` returns a static NUL-terminated C kind name or `bad_call`. `rm_fluidchannel_wasm_version()` returns a static NUL-terminated version. `rm_fluidchannel_wasm_function_count()` returns 40; `rm_fluidchannel_wasm_function_name(function)` returns a static NUL-terminated name, or 0 for unknown numbers. Wrong counts, unknown numbers, invalid integers and lists above 16777216 values return 100 with no results.

Records flatten in C field order: `section` = width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); `culvert` = diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); `reach` = discharge, n, slope, k, g. Unused dimensions are ignored. `depths[2]` is two adjacent values. For standard_step_profile, stations has a length prefix, then stations and the initial depths list; the result is the new depths list. Profile classes M1/M2/M3/S1/S2/S3/C1/C3/H2/H3/A2/A3 map to 0 through 11. Numbers 0–26 follow C export declarations. Additions follow root module order and declaration order within each module; these 13 functions currently have no root function re-export. Their signatures are unchanged; calls use the core modules directly.

| Number | Function | Arguments (records expanded as above) | Results |
|---|---|---|---|
| 0 | `manning_discharge` | section, depth, n, slope, k | value |
| 1 | `chezy_discharge` | section, depth, c, slope | value |
| 2 | `critical_slope` | section, discharge, n, k, g | value |
| 3 | `normal_depth` | section, discharge, n, slope, k | value |
| 4 | `chezy_normal_depth` | section, discharge, c, slope | value |
| 5 | `friction_slope` | section, depth, discharge, n, k | value |
| 6 | `gvf_slope` | section, depth, discharge, n, slope, k, g | value |
| 7 | `standard_step_depth` | section, discharge, n, slope, k, g, depth, dx | value |
| 8 | `direct_step_length` | section, discharge, n, slope, k, g, depths[2], steps | value |
| 9 | `culvert_full_flow_loss` | culvert, discharge, k, g | value |
| 10 | `culvert_outlet_control_headwater` | culvert, discharge, k, g, outlet_depth, slope | value |
| 11 | `flow_area` | section, depth | value |
| 12 | `wetted_perimeter` | section, depth | value |
| 13 | `top_width` | section, depth | value |
| 14 | `hydraulic_radius` | section, depth | value |
| 15 | `centroid_depth` | section, depth | value |
| 16 | `froude_number` | section, depth, discharge, g | value |
| 17 | `critical_depth` | section, discharge, g | value |
| 18 | `specific_energy` | section, depth, discharge, g | value |
| 19 | `alternate_depth` | section, depth, discharge, g | value |
| 20 | `specific_force` | section, depth, discharge, g | value |
| 21 | `sequent_depth` | section, depth, discharge, g | value |
| 22 | `jump_head_loss` | section, depth, discharge, g | value |
| 23 | `rectangular_weir_discharge` | width, head, cd, g | value |
| 24 | `v_notch_weir_discharge` | angle, head, cd, g | value |
| 25 | `broad_crested_weir_discharge` | width, head, cd, g | value |
| 26 | `rectangular_weir_head` | width, discharge, cd, g | value |
| 27 | `culvert_full_flow_discharge` | culvert, loss, k, g | value |
| 28 | `culvert_outlet_control_discharge` | culvert, headwater, k, g, outlet_depth, slope | value |
| 29 | `minimum_specific_energy` | section, discharge, g | value |
| 30 | `energy_discharge` | section, depth, energy, g | value |
| 31 | `max_discharge_at_energy` | section, energy, g | value |
| 32 | `profile_class` | section, depth, discharge, n, slope, k, g | profile code |
| 33 | `standard_step_profile` | section, reach, depth, stations[], depths[] | depths[] |
| 34 | `manning_roughness` | section, depth, discharge, slope, k | value |
| 35 | `chezy_coefficient` | section, depth, discharge, slope | value |
| 36 | `mean_boundary_shear_stress` | section, depth, slope, density, g | value |
| 37 | `trapezoidal_weir_discharge` | width, side_slope, head, cd, g | value |
| 38 | `trapezoidal_weir_head` | width, side_slope, discharge, cd, g | value |
| 39 | `v_notch_weir_head` | angle, discharge, cd, g | value |

## JavaScript wrapper

`wasm/js/fluid-channel.js` is an ES module for Node 22 and browsers. It exports
`STATUS` (frozen C kind constants and `BAD_CALL: 100`), `FluidChannelError`, and
`load(source)`. The wrapper performs no hydraulic calculation and does no I/O.
`load` accepts an ArrayBuffer, any typed-array view (respecting its byte offset
and length), a DataView, or a compiled WebAssembly.Module. Its result has exactly
`version`, `exports` (raw instance exports), `functionNames`, `f64`, and `f32`.
Function numbers are looked up in the module's `functionNames`, never hard-coded.

Each precision provides `call(name, args)` for the snake_case ABI names and flat
numeric arguments in the table above, plus the camelCase members below. Members
accept positional arguments. Records use the Rust field names and numeric tags
listed under Module ABI; supply every record field, including unused dimensions.
`reach` groups discharge, n, slope, k, g. `depths` for directStepLength is a pair;
stations and profile depths are arrays. The wrapper supplies the stations length.

Results are numbers, including the numeric profile class, or a frozen copied depth
array for standardStepProfile. The current ABI returns no result structs; records
retain Rust field names. f32 inputs and outputs pass through the module's f32 call,
with transport as f64. Memory views are recreated after exports that may grow memory.
`FluidChannelError` has `status` (full C code), `code` (kind name), `input` (the
C detail field), and `reason`. Unknown names throw status 100 before any ABI call.
Type-only declarations include Section, Culvert, Reach, ScalarResult, ProfileResult,
Result, Functions, and FluidChannel. No package installation is needed.

| Member | Arguments |
|---|---|
| `manningDischarge` | section, depth, n, slope, k |
| `chezyDischarge` | section, depth, c, slope |
| `criticalSlope` | section, discharge, n, k, g |
| `normalDepth` | section, discharge, n, slope, k |
| `chezyNormalDepth` | section, discharge, c, slope |
| `frictionSlope` | section, depth, discharge, n, k |
| `gvfSlope` | section, depth, discharge, n, slope, k, g |
| `standardStepDepth` | section, reach, depth, dx |
| `directStepLength` | section, reach, depths, steps |
| `culvertFullFlowLoss` | culvert, discharge, k, g |
| `culvertOutletControlHeadwater` | culvert, discharge, k, g, outlet_depth, slope |
| `flowArea` | section, depth |
| `wettedPerimeter` | section, depth |
| `topWidth` | section, depth |
| `hydraulicRadius` | section, depth |
| `centroidDepth` | section, depth |
| `froudeNumber` | section, depth, discharge, g |
| `criticalDepth` | section, discharge, g |
| `specificEnergy` | section, depth, discharge, g |
| `alternateDepth` | section, depth, discharge, g |
| `specificForce` | section, depth, discharge, g |
| `sequentDepth` | section, depth, discharge, g |
| `jumpHeadLoss` | section, depth, discharge, g |
| `rectangularWeirDischarge` | width, head, cd, g |
| `vNotchWeirDischarge` | angle, head, cd, g |
| `broadCrestedWeirDischarge` | width, head, cd, g |
| `rectangularWeirHead` | width, discharge, cd, g |
| `culvertFullFlowDischarge` | culvert, loss, k, g |
| `culvertOutletControlDischarge` | culvert, headwater, k, g, outlet_depth, slope |
| `minimumSpecificEnergy` | section, discharge, g |
| `energyDischarge` | section, depth, energy, g |
| `maxDischargeAtEnergy` | section, energy, g |
| `profileClass` | section, depth, discharge, n, slope, k, g |
| `standardStepProfile` | section, reach, depth, stations, depths |
| `manningRoughness` | section, depth, discharge, slope, k |
| `chezyCoefficient` | section, depth, discharge, slope |
| `meanBoundaryShearStress` | section, depth, slope, density, g |
| `trapezoidalWeirDischarge` | width, side_slope, head, cd, g |
| `trapezoidalWeirHead` | width, side_slope, discharge, cd, g |
| `vNotchWeirHead` | angle, discharge, cd, g |

Build with the command under Module ABI (use `nice -n 10` and `-j 2` to limit
CPU use), then run this example from the repository root:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/fluid-channel.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_fluid_channel_wasm.wasm'));
const section = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
console.log(m.version, m.f64.flowArea(section, 1), m.f64.wettedPerimeter(section, 1));
// 0.1.2 3 5
```

The following Node script checks both precisions, full error codes, an unknown
name without a module call, and exact declaration member parity. Run as
`node --input-type=module` with the script on stdin; each check takes under a second.

```js
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, FluidChannelError } from './wasm/js/fluid-channel.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_fluid_channel_wasm.wasm'));
const section = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
for (const f of [m.f64, m.f32]) {
  assert.equal(f.flowArea(section, 1), 3);
  assert.equal(f.wettedPerimeter(section, 1), 5);
  assert.throws(() => f.flowArea({ ...section, width: 0 }, 1),
    e => e instanceof FluidChannelError && e.status === 257 && e.code === 'invalid_input' && e.input === 'width' && !!e.reason);
  f.flowArea(section, 1);
  assert.throws(() => f.call('unknown', []),
    e => e instanceof FluidChannelError && e.status === 100 && e.code === 'bad_call');
  assert.equal(m.exports.rm_fluidchannel_wasm_result_len(), 1);
}
const declarations = readFileSync('wasm/js/fluid-channel.d.ts', 'utf8')
  .split('export interface Functions {')[1].split('\n}')[0];
assert.deepEqual([...declarations.matchAll(/^  (\w+)\(/gm)].map(x => x[1]).sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f64), Object.keys(m.f32));
assert.equal(Object.keys(m.f64).length, 41);
m.exports.memory.grow(1);
assert.equal(m.f64.flowArea(section, 1), 3);
const reach = { discharge: 1, n: 0.013, slope: 0.001, k: 1, g: 9.81 };
const profile = m.f64.standardStepProfile(section, reach, 1, [1, 2], [0, 0]);
assert.equal(profile.length, 2);
assert.ok(Object.isFrozen(profile));
console.log('PASS: values, errors, unknown name, declaration parity');
```

Run `nice -n 10 tools/gate.sh` for the project checks; successful completion ends
with `GATE GREEN`. The gate includes the fixture replay and the example below.

## Measured inputs (uncertainty)

Plain calls are as described above and do not change. The measured form is a separate path.
The module exports `rm_fluidchannel_wasm_call_u` and `rm_fluidchannel_wasm_call_u_f32` for the function numbers
of the core `_propagate` functions (all except 8, 32 and 33). The argument list is the plain list, then the same
list again with each value replaced by its standard deviation (tags ignored). The result list is
`[value, std_dev, note, gradient...]`; the gradient has one entry for each core slot (a section has two, a culvert
five). The inputs are independent: the core runs with no correlation matrix.

In JavaScript, pass `{ value, stdDev }` records in place of numbers under the same member names. The wrapper
checks the numeric path first and inspects records only when a value is not a number.

```js
const channel = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
m.f64.flowArea(channel, 0.5);                                   // 1.5, unchanged plain call
m.f64.flowArea(channel, { value: 0.5, stdDev: 0.01 }).stdDev;   // 0.03
```

The inputs are independent. For correlated inputs, compute the variance from the gradient `g`, the deviations `u`
and the correlation `r` as the sum of `g[i] g[j] u[i] u[j] r[i][j]`. See `wasm/js/README.md` for a worked example.

The 14 functions that `loadExpansion` gives (parabola, compound section and sediment) accept a
`{ value, stdDev }` record in place of a number. The call then returns `{ value, stdDev, gradient, inputs,
warnings }`. The wasm export for this is `expansion_call_u` (and `expansion_call_u_f32`): the list holds the
plain arguments, then one standard deviation for each. `wasm/tests/coverage.mjs` reads the C header and fails
when a function with an uncertainty form is not in the module.

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. When Node and `wasm32-unknown-unknown` are installed,
the WebAssembly step builds the release module in `target/wasm/`, checks its empty
import list, checks JavaScript value exports and declaration members, and replays
all 14 fixture files through both precisions. Missing Node or the target produces
`SKIPPED:`; the rest of the gate still runs.

`wasm/examples/fixture_results.rs` includes the generated fixture files directly.
It validates each native call against the fixture's error kind and optional field,
rejects malformed calls, and emits one tab-separated `R` record per row:
`R`, precision, function number, file and zero-based case, argument bits, result
bits, full status, detail field (`-` when empty). Lists are comma-separated
16-digit hexadecimal f64 transport bits; an empty list is `-`. f32 results are
exactly widened to f64, as in the ABI. The final line is `END <count>`.
This stream is also available to other language replays.

`wasm/tests/replay.mjs` loads the module through the wrapper and checks every
status, result bit (including NaN payloads), and detail field against this native
stream. It requires the END count and every function in both precisions, prints
at most 20 differences, and fails on any difference. It also checks flowArea,
rectangularWeirDischarge, and standardStepProfile against flat calls.
`wasm/tests/check-types.mjs` checks exports in both directions, all Functions
members, and a private package with no dependencies. Both scripts use only Node's
standard library; this is a name check, not a TypeScript compiler substitute.
The independent oracle accuracy checks remain in the Rust fixture tests.

## Build

Installing the Rust target is an owner step: `rustup target add wasm32-unknown-unknown`.
Then build the module from the repository root:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-fluid-channel-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_fluid_channel_wasm.wasm`.

## Use from Node

Use Node 22 or later. Import `load` from `wasm/js/fluid-channel.js`, read the `.wasm` file,
and call `await load(bytes)`. Call members of `m.f64` or `m.f32`, for example
`m.f64.flowArea(section, 1)`. A failed call throws `FluidChannelError` with `status`,
`code`, `input` and `reason`. The script `wasm/js/example.mjs` takes the path of the
`.wasm` file as its first argument.

## Rules

- Use one module instance per thread. An instance holds one block of memory and is not safe for shared use.
- The module has no imports. Instantiate it with an empty import object, or let `load` do it.
- The f32 members round the inputs and results to 32-bit floating point; f64 members give the bits of the native build.
- A list (stations or depths) may hold at most 16777216 values; a longer list is a `bad_call` error.
- A panic in the module is a `WebAssembly.RuntimeError`. It is not a `FluidChannelError`.
- The npm package is `@ricemath/fluid-channel`. See Install from npm.

## Example

Run `node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_fluid_channel_wasm.wasm`.
The gate runs the example and compares its output with this block.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2
flowArea 3
manningDischarge 5.1913311860268045
criticalDepth 0.46713635126797376
rectangularWeirDischarge 0.24563270140598137
froudeNumber (f32) 0.3192754089832306
error 257 invalid_input width must be greater than 0
```
