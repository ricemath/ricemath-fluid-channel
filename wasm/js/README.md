# @ricemath/fluid-channel

This package calculates open-channel hydraulics: Manning and Chezy discharge, normal and critical depth, hydraulic jumps, steps, weirs and culvert outlet control.
Every number comes from the packaged `.wasm` file.
The JavaScript file only passes the arguments to that file and reads the results.
You supply the roughness and weir coefficients.

## Install

```sh
npm install @ricemath/fluid-channel
```

Use Node 22 or later.
The package is an ES module only.
Use `import`, not `require`.

## Example (Node)

Save this program as `example.mjs`.
Then run `node example.mjs`.

```js
import { load } from '@ricemath/fluid-channel';

// With no argument, load() reads the fluid-channel.wasm file of the package.
const m = await load();
// A rectangular channel (kind 0), 3 m wide. A rectangle does not use the other dimensions.
const section = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
// SI units: depth 1 m, Manning n 0.013, slope 0.001, unit factor k = 1, g = 9.81 m/s².
console.log('flowArea', m.f64.flowArea(section, 1));
// output: flowArea 3
const q = m.f64.manningDischarge(section, 1, 0.013, 0.001, 1);
console.log('manningDischarge', q);
// output: manningDischarge 5.1913311860268045
console.log('criticalDepth', m.f64.criticalDepth(section, q, 9.81));
// output: criticalDepth 0.6733103933828668
```

## Example (browser)

With no argument, `load()` fetches `fluid-channel.wasm` from the folder of `fluid-channel.js`.
Keep the two files in the same folder.

```js
import { load } from '@ricemath/fluid-channel';

const m = await load();
```

A bundler can move the `.wasm` file.
Then give `load()` the bytes of the file.
Replace the URL in this example with the URL that your server uses.

```js
const response = await fetch('/assets/fluid-channel.wasm');
const m = await load(await response.arrayBuffer());
```

The bytes can be an `ArrayBuffer`, a typed array or a `DataView`.
`load()` also accepts a compiled `WebAssembly.Module`.

```js
const response = await fetch('/assets/fluid-channel.wasm');
const compiled = await WebAssembly.compile(await response.arrayBuffer());
const m = await load(compiled);
```

## Functions

The package exports `load`, `FluidChannelError` and `STATUS`.
`load` returns `version`, `exports`, `functionNames`, `f64` and `f32`.
`f64` and `f32` have the same members.

| Function or group | What it does |
|---|---|
| `load` | Instantiates the WebAssembly module. |
| `call` | Calls a function by its snake_case name with a flat list of numbers. |
| `flowArea`, `wettedPerimeter`, `topWidth`, `hydraulicRadius`, `centroidDepth` | Give the geometry of a channel section at a depth. |
| `manningDischarge`, `chezyDischarge` | Give the uniform discharge. |
| `normalDepth`, `chezyNormalDepth` | Give the normal depth for a discharge. |
| `manningRoughness`, `chezyCoefficient` | Give the roughness or coefficient for a known discharge. |
| `criticalDepth`, `criticalSlope`, `froudeNumber` | Give the critical depth, the critical slope and the Froude number. |
| `specificEnergy`, `alternateDepth`, `minimumSpecificEnergy` | Give the specific energy, the alternate depth and the minimum energy. |
| `energyDischarge`, `maxDischargeAtEnergy` | Give the discharge for a specific energy. |
| `specificForce`, `sequentDepth`, `jumpHeadLoss` | Give the momentum function and the hydraulic jump results. |
| `meanBoundaryShearStress` | Gives the mean shear stress on the wetted boundary. |
| `frictionSlope`, `gvfSlope`, `profileClass` | Give the slopes and the profile class of gradually varied flow. |
| `directStepLength`, `standardStepDepth`, `standardStepProfile` | Calculate water surface profiles with step methods. |
| `rectangularWeirDischarge`, `vNotchWeirDischarge`, `broadCrestedWeirDischarge`, `trapezoidalWeirDischarge` | Give the discharge of a weir. |
| `rectangularWeirHead`, `vNotchWeirHead`, `trapezoidalWeirHead` | Give the head of a weir for a discharge. |
| `culvertFullFlowLoss`, `culvertFullFlowDischarge` | Give the head loss or the discharge of a full culvert barrel. |
| `culvertOutletControlHeadwater`, `culvertOutletControlDischarge` | Give the headwater or the discharge under outlet control. |

The records have these fields:

- `Section`: `width`, `bottom_width`, `side_slope`, `diameter`, `kind` (0 rectangle, 1 trapezoid, 2 triangle, 3 circle).
- `Culvert`: `diameter`, `span`, `rise`, `length`, `n`, `entrance_loss`, `barrel` (0 circle, 1 box).
- `Reach`: `discharge`, `n`, `slope`, `k`, `g`.

Supply every field of a record, also the unused dimensions.
The file `fluid-channel.d.ts` of the package gives the argument order of each function.

## Errors

A failed call throws a `FluidChannelError`.
The error has these properties:

- `status`: the full status number.
- `code`: the name of the error kind.
- `input`: the name of the field that failed. It can be empty.
- `reason`: the cause.

`STATUS` holds the kind numbers. `STATUS.OK` is 0.

| `code` | `STATUS` name | Kind number |
|---|---|---|
| `invalid_input` | `INVALID_INPUT` | 1 |
| `out_of_range` | `OUT_OF_RANGE` | 2 |
| `no_value` | `NO_VALUE` | 3 |
| `no_convergence` | `NO_CONVERGENCE` | 4 |
| `null_pointer` | `NULL_POINTER` | 5 |
| `panic` | `PANIC` | 6 |
| `unknown_error` | `UNKNOWN_ERROR` | 7 |
| `bad_call` | `BAD_CALL` | 100 |

For a calculation error, `status` is the kind number plus 256 times the argument position.
The position starts at 1.
For `bad_call`, `status` is 100.
An unknown function name or a wrong argument count gives `bad_call`.
A panic in the module throws a `WebAssembly.RuntimeError`, not a `FluidChannelError`.

## Numbers and accuracy

- All numeric arguments are JavaScript numbers.
- A result is a number. `standardStepProfile` returns a frozen array of depths.
- `profileClass` returns a number from 0 to 11: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3.
- The `f64` members give the same bits as the native Rust build. The repository tests this with its fixture rows.
- The `f32` members round the inputs and results to 32-bit floating point.
- Use any consistent system of units. The unit factor `k` of Manning is 1 in SI and 1.486 in US customary units.
- Angles are in radians. Side slopes are horizontal divided by vertical.
- A list of stations or depths can have at most 16777216 values.
- Use one module instance for each thread.

## Documentation

Read [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-channel/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option.
See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
