# @ricemath/fluid-channel, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

The package is a WebAssembly module with a small JavaScript layer and TypeScript types.
Every number comes from the packaged `.wasm` file.
The JavaScript file only passes the arguments to that file and reads the results.

## Install

```sh
npm install @ricemath/fluid-channel
```

- Release 0.1.1 is on npm (2026-12-10).
- Use Node 22 or later. A browser with WebAssembly support also works.
- The package is an ES module only. Use `import`, not `require`.
- The import line is:

```js
import { load, FluidChannelError, STATUS } from '@ricemath/fluid-channel';
```

## Quick start

### Node

Save this program as `example.mjs`.
Then run `node example.mjs`.
The `// output:` lines show what it prints.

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

### Browser

With no argument, `load()` fetches `fluid-channel.wasm` from the folder of `fluid-channel.js`.
Keep the two files in the same folder.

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

### An error

A failed call throws a `FluidChannelError`.
This program uses a depth below 0.

```js
import { load, FluidChannelError } from '@ricemath/fluid-channel';

const m = await load();
const section = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
try {
  // A depth of 0 or less is not valid.
  m.f64.flowArea(section, -1);
} catch (error) {
  if (!(error instanceof FluidChannelError)) throw error;
  console.log(error.code);
  // output: invalid_input
  console.log(error.status);
  // output: 513
  console.log(error.input);
  // output: depth
  console.log(error.reason);
  // output: must be at least 0
}
```

The batch functions are available in the Rust library only.
Not in this language: rectangular_weir_discharge_batch, broad_crested_weir_discharge_batch, batch_kernel.

## Functions

The package exports `load`, `FluidChannelError` and `STATUS`.
`load` returns `version`, `exports`, `functionNames`, `f64` and `f32`.
`f64` and `f32` have the same members.
`call(name, args)` calls a function by its snake_case name with a flat list of numbers.
Each result is a `number`, except `standardStepProfile`, which returns a frozen array of depths.

| Function | What it does |
|---|---|
| [`manningDischarge`](#manningdischarge) | Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness. |
| [`chezyDischarge`](#chezydischarge) | Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag. |
| [`criticalSlope`](#criticalslope) | Tells you the bed slope at which the water flows at the critical depth for a given discharge. |
| [`normalDepth`](#normaldepth) | Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness. |
| [`chezyNormalDepth`](#chezynormaldepth) | Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag. |
| [`frictionSlope`](#frictionslope) | Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge. |
| [`gvfSlope`](#gvfslope) | Tells you how fast the depth of the water changes along the channel, at one place. |
| [`standardStepDepth`](#standardstepdepth) | Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them. |
| [`directStepLength`](#directsteplength) | Tells you how far along the channel the water goes from one depth to another depth. |
| [`culvertFullFlowLoss`](#culvertfullflowloss) | Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. |
| [`culvertOutletControlHeadwater`](#culvertoutletcontrolheadwater) | Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge. |
| [`flowArea`](#flowarea) | Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water. |
| [`wettedPerimeter`](#wettedperimeter) | Tells you how much of the channel wall the water touches, when you know the shape and the depth. |
| [`topWidth`](#topwidth) | Tells you how wide the water surface is, when you know the shape and the depth. |
| [`hydraulicRadius`](#hydraulicradius) | Tells you how well the channel shape carries water at a given depth. |
| [`centroidDepth`](#centroiddepth) | Tells you how far below the water surface the centre of the water area lies. |
| [`froudeNumber`](#froudenumber) | Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. |
| [`criticalDepth`](#criticaldepth) | Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge. |
| [`specificEnergy`](#specificenergy) | Tells you how much energy the water has, as a height, when you know the depth and the discharge. |
| [`alternateDepth`](#alternatedepth) | Tells you the second depth at which the water has the same energy. |
| [`specificForce`](#specificforce) | Tells you how hard the water pushes, at a given depth and discharge. |
| [`sequentDepth`](#sequentdepth) | Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump. |
| [`jumpHeadLoss`](#jumpheadloss) | Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump. |
| [`rectangularWeirDischarge`](#rectangularweirdischarge) | Tells you how much water flows over a rectangular weir, when you know its width and the water head. |
| [`vNotchWeirDischarge`](#vnotchweirdischarge) | Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head. |
| [`broadCrestedWeirDischarge`](#broadcrestedweirdischarge) | Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head. |
| [`rectangularWeirHead`](#rectangularweirhead) | Tells you how high the water rises over a rectangular weir, when you know the discharge and the width. |
| [`culvertFullFlowDischarge`](#culvertfullflowdischarge) | Tells you how much water a full culvert carries, when you know how much head it loses. |
| [`culvertOutletControlDischarge`](#culvertoutletcontroldischarge) | Tells you how much water a culvert carries, when you know the headwater level and the outlet depth. |
| [`minimumSpecificEnergy`](#minimumspecificenergy) | Tells you the smallest energy at which a given discharge can flow in the channel. |
| [`energyDischarge`](#energydischarge) | Tells you how much water flows at a given depth, when the water has a given energy. |
| [`maxDischargeAtEnergy`](#maxdischargeatenergy) | Tells you the largest discharge that a channel can pass at a given energy. |
| [`profileClass`](#profileclass) | Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. |
| [`standardStepProfile`](#standardstepprofile) | Tells you the depth of the water at a list of places along the channel, when you know the depth at the start. |
| [`manningRoughness`](#manningroughness) | Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope. |
| [`chezyCoefficient`](#chezycoefficient) | Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope. |
| [`meanBoundaryShearStress`](#meanboundaryshearstress) | Tells you the average drag force of the water on the channel wall, for each unit of wall area. |
| [`trapezoidalWeirDischarge`](#trapezoidalweirdischarge) | Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head. |
| [`trapezoidalWeirHead`](#trapezoidalweirhead) | Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope. |
| [`vNotchWeirHead`](#vnotchweirhead) | Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle. |

The records have these fields.
Give every field, also the unused dimensions.

- `Section`: `width`, `bottom_width`, `side_slope`, `diameter`, `kind` (0 rectangle, 1 trapezoid, 2 triangle, 3 circle).
- `Culvert`: `diameter`, `span`, `rise`, `length`, `n`, `entrance_loss`, `barrel` (0 circle, 1 box).
- `Reach`: `discharge`, `n`, `slope`, `k`, `g`.

Each example below runs after this set-up code.
Each example prints the `f64` result first and the `f32` result second.

```js
import { load } from '@ricemath/fluid-channel';

const m = await load();
const section = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
const reach = { discharge: 5, n: 0.013, slope: 0.001, k: 1, g: 9.81 };
const culvert = { diameter: 1, span: 0, rise: 0, length: 20, n: 0.013, entrance_loss: 0.5, barrel: 0 };
```

Not in this language: `abs`, `asin`, `cbrt`, `from_f64`, `hypot`, `is_finite`, `is_nan`, `max`, `min`, `powf`, `sqrt`, `tan`, `to_f64`.

### `manningDischarge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `m.f64.manningDischarge(section, depth, n, slope, k)` gives a `number`. `m.f32.manningDischarge(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `n` | `number` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `slope` | `number` | none | The bed slope. | bed slope, 0 or more |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0; 1 for SI |

- **Result:** `number`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.manningDischarge(section, 1, 0.013, 0.001, 1));
console.log(m.f32.manningDischarge(section, 1, 0.013, 0.001, 1));
```

```text
5.1913311860268045
5.191330909729004
```

- **Method:** The library uses the Manning equation.

### `chezyDischarge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `m.f64.chezyDischarge(section, depth, c, slope)` gives a `number`. `m.f32.chezyDischarge(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `c` | `number` | m^(1/2)/s in SI | The Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `number` | none | The bed slope. | bed slope, 0 or more |

- **Result:** `number`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.chezyDischarge(section, 1, 50, 0.001));
console.log(m.f32.chezyDischarge(section, 1, 50, 0.001));
```

```text
3.674234614174767
3.674234628677368
```

- **Method:** The library uses the Chezy equation.

### `criticalSlope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `m.f64.criticalSlope(section, discharge, n, k, g)` gives a `number`. `m.f32.criticalSlope(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `n` | `number` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The critical slope, a number without unit.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.criticalSlope(section, 5, 0.013, 1, 9.81));
console.log(m.f32.criticalSlope(section, 5, 0.013, 1, 9.81));
```

```text
0.0030952537268978055
0.0030952526722103357
```

- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `normalDepth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `m.f64.normalDepth(section, discharge, n, slope, k)` gives a `number`. `m.f32.normalDepth(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `n` | `number` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `slope` | `number` | none | The bed slope. | no unit, above 0 |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |

- **Result:** `number`. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.normalDepth(section, 5, 0.013, 0.001, 1));
console.log(m.f32.normalDepth(section, 5, 0.013, 0.001, 1));
```

```text
0.973573343474334
0.9735731482505798
```

- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `chezyNormalDepth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `m.f64.chezyNormalDepth(section, discharge, c, slope)` gives a `number`. `m.f32.chezyNormalDepth(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `c` | `number` | m^(1/2)/s in SI | The Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `number` | none | The bed slope. | no unit, above 0 |

- **Result:** `number`. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.chezyNormalDepth(section, 5, 50, 0.001));
console.log(m.f32.chezyNormalDepth(section, 5, 50, 0.001));
```

```text
1.270845817473049
1.2708457708358765
```

- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `frictionSlope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `m.f64.frictionSlope(section, depth, discharge, n, k)` gives a `number`. `m.f32.frictionSlope(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `n` | `number` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |

- **Result:** `number`. The friction slope, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.frictionSlope(section, 1, 5, 0.013, 1));
console.log(m.f32.frictionSlope(section, 1, 5, 0.013, 1));
```

```text
0.0009276465562636123
0.0009276465279981494
```

- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `gvfSlope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `m.f64.gvfSlope(section, depth, discharge, n, slope, k, g)` gives a `number`. `m.f32.gvfSlope(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `n` | `number` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `slope` | `number` | none | The bed slope. | bed slope, any finite number |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The change of depth for each unit of length, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.gvfSlope(section, 1, 5, 0.013, 0.001, 1, 9.81));
console.log(m.f32.gvfSlope(section, 1, 5, 0.013, 0.001, 1, 9.81));
```

```text
0.00010093356845450583
0.00010093366290675476
```

- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `standardStepDepth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `m.f64.standardStepDepth(section, reach, depth, dx)` gives a `number`. `m.f32.standardStepDepth(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `reach` | `Reach` | none | The flow data of one reach: discharge, n, slope, k and g. | No limit beyond the rules of the other inputs. |
| `depth` | `number` | length | The depth of the water. | known depth, above 0 |
| `dx` | `number` | length | The distance to the next station. | distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow |

- **Result:** `number`. The depth at the new place, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.standardStepDepth(section, reach, 1.2, 10));
console.log(m.f32.standardStepDepth(section, reach, 1.2, 10));
```

```text
1.194768542358221
1.1947685480117798
```

- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `directStepLength`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `m.f64.directStepLength(section, reach, depths, steps)` gives a `number`. `m.f32.directStepLength(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `reach` | `Reach` | none | The flow data of one reach: discharge, n, slope, k and g. | No limit beyond the rules of the other inputs. |
| `depths` | `readonly [number, number]` | length | The start depth and the end depth. | the start depth and the end depth, each above 0 |
| `steps` | `number` | count | The number of steps. | number of equal depth steps, an integer from 1 to 4294967295; no unit |

- **Result:** `number`. The distance along the channel, in length units.
- **Errors:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.directStepLength(section, reach, [1.2, 1.0], 4));
console.log(m.f32.directStepLength(section, reach, [1.2, 1.0], 4));
```

```text
-664.6207531135328
-664.6201171875
```

- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `culvertFullFlowLoss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `m.f64.culvertFullFlowLoss(culvert, discharge, k, g)` gives a `number`. `m.f32.culvertFullFlowLoss(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `Culvert` | none | The culvert barrel and its data. | a `Culvert` value, as above |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The head loss, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.culvertFullFlowLoss(culvert, 5, 1, 9.81));
console.log(m.f32.culvertFullFlowLoss(culvert, 5, 1, 9.81));
```

```text
3.9683155527563794
3.968315362930298
```

- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `culvertOutletControlHeadwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `m.f64.culvertOutletControlHeadwater(culvert, discharge, k, g, outlet_depth, slope)` gives a `number`. `m.f32.culvertOutletControlHeadwater(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `Culvert` | none | The culvert barrel and its data. | a `Culvert` value |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `outlet_depth` | `number` | length | The water depth at the culvert outlet. | water depth above the outlet floor, length, 0 or more |
| `slope` | `number` | none | The bed slope. | barrel slope, any finite number |

- **Result:** `number`. The headwater level, in length units.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.culvertOutletControlHeadwater(culvert, 5, 1, 9.81, 0.5, 0.001));
console.log(m.f32.culvertOutletControlHeadwater(culvert, 5, 1, 9.81, 0.5, 0.001));
```

```text
4.44831555275638
4.448315143585205
```

- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `flowArea`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `m.f64.flowArea(section, depth)` gives a `number`. `m.f32.flowArea(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle |
| `depth` | `number` | length | The depth of the water. | length, above 0; for a circle at most the diameter |

- **Result:** `number`. The area of the water, in length squared.
- **Errors:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.flowArea(section, 1));
console.log(m.f32.flowArea(section, 1));
```

```text
3
3
```

- **Method:** The library uses the area formula of the shape.

### `wettedPerimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `m.f64.wettedPerimeter(section, depth)` gives a `number`. `m.f32.wettedPerimeter(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0; for a circle at most the diameter |

- **Result:** `number`. The length of the wet wall, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.wettedPerimeter(section, 1));
console.log(m.f32.wettedPerimeter(section, 1));
```

```text
5
5
```

- **Method:** The library uses the perimeter formula of the shape.

### `topWidth`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `m.f64.topWidth(section, depth)` gives a `number`. `m.f32.topWidth(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0; for a circle at most the diameter |

- **Result:** `number`. The width of the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.topWidth(section, 1));
console.log(m.f32.topWidth(section, 1));
```

```text
3
3
```

- **Method:** The library uses the surface width formula of the shape.

### `hydraulicRadius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `m.f64.hydraulicRadius(section, depth)` gives a `number`. `m.f32.hydraulicRadius(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0; for a circle at most the diameter |

- **Result:** `number`. The hydraulic radius, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.hydraulicRadius(section, 1));
console.log(m.f32.hydraulicRadius(section, 1));
```

```text
0.6
0.6000000238418579
```

- **Method:** The library divides the flow area by the wetted perimeter.

### `centroidDepth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `m.f64.centroidDepth(section, depth)` gives a `number`. `m.f32.centroidDepth(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0; for a circle at most the diameter |

- **Result:** `number`. The depth of the centre of the water area below the surface, in length units.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.centroidDepth(section, 1));
console.log(m.f32.centroidDepth(section, 1));
```

```text
0.5
0.5
```

- **Method:** The library uses the centroid formula of the shape.

### `froudeNumber`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `m.f64.froudeNumber(section, depth, discharge, g)` gives a `number`. `m.f32.froudeNumber(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume each unit of time, 0 or more |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The Froude number, a number without unit.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.froudeNumber(section, 1, 5, 9.81));
console.log(m.f32.froudeNumber(section, 1, 5, 9.81));
```

```text
0.5321257140117508
0.5321256518363953
```

- **Method:** The library divides the speed of the water by the speed of a small wave.

### `criticalDepth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `m.f64.criticalDepth(section, discharge, g)` gives a `number`. `m.f32.criticalDepth(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume each unit of time, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The critical depth, in length units.
- **Errors:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.criticalDepth(section, 5, 9.81));
console.log(m.f32.criticalDepth(section, 5, 9.81));
```

```text
0.6566634296821353
0.6566634774208069
```

- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `specificEnergy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `m.f64.specificEnergy(section, depth, discharge, g)` gives a `number`. `m.f32.specificEnergy(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The specific energy, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.specificEnergy(section, 1, 5, 9.81));
console.log(m.f32.specificEnergy(section, 1, 5, 9.81));
```

```text
1.1415788877562578
1.1415789127349854
```

- **Method:** The library adds the depth and the speed head.

### `alternateDepth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `m.f64.alternateDepth(section, depth, discharge, g)` gives a `number`. `m.f32.alternateDepth(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The alternate depth, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.alternateDepth(section, 0.5, 5, 9.81));
console.log(m.f32.alternateDepth(section, 0.5, 5, 9.81));
```

```text
0.885931448913828
0.8859313726425171
```

- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `specificForce`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `m.f64.specificForce(section, depth, discharge, g)` gives a `number`. `m.f32.specificForce(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The specific force, in length cubed.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.specificForce(section, 1, 5, 9.81));
console.log(m.f32.specificForce(section, 1, 5, 9.81));
```

```text
2.349473326537547
2.349473237991333
```

- **Method:** The library adds the momentum term and the pressure term.

### `sequentDepth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `m.f64.sequentDepth(section, depth, discharge, g)` gives a `number`. `m.f32.sequentDepth(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The sequent depth, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.sequentDepth(section, 0.4, 5, 9.81));
console.log(m.f32.sequentDepth(section, 0.4, 5, 9.81));
```

```text
1.0065607641401975
1.0065606832504272
```

- **Method:** The library finds the other depth that has the same specific force.

### `jumpHeadLoss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `m.f64.jumpHeadLoss(section, depth, discharge, g)` gives a `number`. `m.f32.jumpHeadLoss(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The energy loss, in length units.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.jumpHeadLoss(section, 0.4, 5, 9.81));
console.log(m.f32.jumpHeadLoss(section, 0.4, 5, 9.81));
```

```text
0.13856800437931308
0.1385679692029953
```

- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `rectangularWeirDischarge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `m.f64.rectangularWeirDischarge(width, head, cd, g)` gives a `number`. `m.f32.rectangularWeirDischarge(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | The width. | length, above 0 |
| `head` | `number` | length | The head above the weir crest. | length, 0 or more |
| `cd` | `number` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.rectangularWeirDischarge(2, 0.3, 0.6, 9.81));
console.log(m.f32.rectangularWeirDischarge(2, 0.3, 0.6, 9.81));
```

```text
0.5822659186316849
0.5822660326957703
```

- **Method:** The library uses the weir equation with the head to the power 3/2.

### `vNotchWeirDischarge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `m.f64.vNotchWeirDischarge(angle, head, cd, g)` gives a `number`. `m.f32.vNotchWeirDischarge(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | radian | The full angle of the V notch. | the full angle of the notch, in radians, above 0 and below pi |
| `head` | `number` | length | The head above the weir crest. | length, 0 or more |
| `cd` | `number` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.vNotchWeirDischarge(1.5, 0.3, 0.6, 9.81));
console.log(m.f32.vNotchWeirDischarge(1.5, 0.3, 0.6, 9.81));
```

```text
0.06509242422520334
0.06509244441986084
```

- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `broadCrestedWeirDischarge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `m.f64.broadCrestedWeirDischarge(width, head, cd, g)` gives a `number`. `m.f32.broadCrestedWeirDischarge(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | The width. | length, above 0 |
| `head` | `number` | length | The head above the weir crest. | length, 0 or more |
| `cd` | `number` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.broadCrestedWeirDischarge(2, 0.3, 0.6, 9.81));
console.log(m.f32.broadCrestedWeirDischarge(2, 0.3, 0.6, 9.81));
```

```text
0.336171384861948
0.336171418428421
```

- **Method:** The library uses the equation for critical flow over the weir crest.

### `rectangularWeirHead`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `m.f64.rectangularWeirHead(width, discharge, cd, g)` gives a `number`. `m.f32.rectangularWeirHead(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | The width. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `cd` | `number` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.rectangularWeirHead(2, 5, 0.6, 9.81));
console.log(m.f32.rectangularWeirHead(2, 5, 0.6, 9.81));
```

```text
1.2580184501833025
1.2580184936523438
```

- **Method:** The library turns the rectangular weir equation around.

### `culvertFullFlowDischarge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `m.f64.culvertFullFlowDischarge(culvert, loss, k, g)` gives a `number`. `m.f32.culvertFullFlowDischarge(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `Culvert` | none | The culvert barrel and its data. | a `Culvert` value |
| `loss` | `number` | length | The head loss in the barrel. | head loss, length, 0 or more |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.culvertFullFlowDischarge(culvert, 0.3, 1, 9.81));
console.log(m.f32.culvertFullFlowDischarge(culvert, 0.3, 1, 9.81));
```

```text
1.3747620408595767
1.3747621774673462
```

- **Method:** The library turns the full flow loss equation around.

### `culvertOutletControlDischarge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `m.f64.culvertOutletControlDischarge(culvert, headwater, k, g, outlet_depth, slope)` gives a `number`. `m.f32.culvertOutletControlDischarge(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `Culvert` | none | The culvert barrel and its data. | a `Culvert` value |
| `headwater` | `number` | length | The headwater depth. | water level above the inlet floor, length, any finite number |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |
| `outlet_depth` | `number` | length | The water depth at the culvert outlet. | length, 0 or more |
| `slope` | `number` | none | The bed slope. | barrel slope, any finite number |

- **Result:** `number`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.culvertOutletControlDischarge(culvert, 2, 1, 9.81, 0.5, 0.001));
console.log(m.f32.culvertOutletControlDischarge(culvert, 2, 1, 9.81, 0.5, 0.001));
```

```text
3.094487257938085
3.094487428665161
```

- **Method:** The library finds the available head and turns the loss equation around.

### `minimumSpecificEnergy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `m.f64.minimumSpecificEnergy(section, discharge, g)` gives a `number`. `m.f32.minimumSpecificEnergy(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The minimum specific energy, in length units.
- **Errors:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.minimumSpecificEnergy(section, 5, 9.81));
console.log(m.f32.minimumSpecificEnergy(section, 5, 9.81));
```

```text
0.984995144523203
0.9849951267242432
```

- **Method:** The library finds the critical depth and gives the energy there.

### `energyDischarge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `m.f64.energyDischarge(section, depth, energy, g)` gives a `number`. `m.f32.energyDischarge(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `energy` | `number` | length | The specific energy. | length, above 0, and not below the depth |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.energyDischarge(section, 1, 2, 9.81));
console.log(m.f32.energyDischarge(section, 1, 2, 9.81));
```

```text
13.288340754210061
13.288341522216797
```

- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `maxDischargeAtEnergy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `m.f64.maxDischargeAtEnergy(section, energy, g)` gives a `number`. `m.f32.maxDischargeAtEnergy(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `energy` | `number` | length | The specific energy. | length, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The largest discharge, in volume each unit of time.
- **Errors:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.maxDischargeAtEnergy(section, 2, 9.81));
console.log(m.f32.maxDischargeAtEnergy(section, 2, 9.81));
```

```text
14.4665130560201
14.466513633728027
```

- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `profileClass`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `m.f64.profileClass(section, depth, discharge, n, slope, k, g)` gives a `number`. `m.f32.profileClass(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `n` | `number` | s/m^(1/3) in SI | The Manning roughness. | Manning roughness, above 0 |
| `slope` | `number` | none | The bed slope. | bed slope, any finite number, negative for an adverse bed |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`: the profile code, 0 to 11 (M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3).
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.profileClass(section, 1, 5, 0.013, 0.001, 1, 9.81));
console.log(m.f32.profileClass(section, 1, 5, 0.013, 0.001, 1, 9.81));
```

```text
0
0
```

- **Method:** The library compares the depth with the normal depth and the critical depth.

### `standardStepProfile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `m.f64.standardStepProfile(section, reach, depth, stations, depths)` gives a `number` array. `m.f32.standardStepProfile(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `reach` | `Reach` | none | The flow data of one reach: discharge, n, slope, k and g. | a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth` |
| `depth` | `number` | length | The depth of the water. | start depth, above 0 |
| `stations` | `readonly number[]` | length | The distances from the start. | distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow |
| `depths` | `readonly number[]` | length | An array as long as `stations`. Its values are not used; only its length counts. | a list as long as `stations`; initial values are unused; output values use length units |

- **Result:** `readonly number[]`: one depth for each station, in length units.
- **Errors:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.standardStepProfile(section, reach, 1.2, [10, 20, 30], [0, 0, 0]));
console.log(m.f32.standardStepProfile(section, reach, 1.2, [10, 20, 30], [0, 0, 0]));
```

```text
[ 1.194768542358221, 1.1896046134079827, 1.1845088025605774 ]
[ 1.1947685480117798, 1.1896045207977295, 1.1845085620880127 ]
```

- **Method:** The library calls `standard_step_depth` for each station, one after the other.

### `manningRoughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `m.f64.manningRoughness(section, depth, discharge, slope, k)` gives a `number`. `m.f32.manningRoughness(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `slope` | `number` | none | The bed slope. | no unit, above 0 |
| `k` | `number` | none | The Manning unit factor. | unit factor, above 0 |

- **Result:** `number`. The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.manningRoughness(section, 1, 5, 0.001, 1));
console.log(m.f32.manningRoughness(section, 1, 5, 0.001, 1));
```

```text
0.01349746108366969
0.013497461564838886
```

- **Method:** The library turns the Manning equation around to give `n`.

### `chezyCoefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `m.f64.chezyCoefficient(section, depth, discharge, slope)` gives a `number`. `m.f32.chezyCoefficient(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, above 0 |
| `slope` | `number` | none | The bed slope. | no unit, above 0 |

- **Result:** `number`. The Chezy coefficient, in square root of length per time.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.chezyCoefficient(section, 1, 5, 0.001));
console.log(m.f32.chezyCoefficient(section, 1, 5, 0.001));
```

```text
68.04138174397718
68.0413818359375
```

- **Method:** The library turns the Chezy equation around to give the coefficient.

### `meanBoundaryShearStress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `m.f64.meanBoundaryShearStress(section, depth, slope, density, g)` gives a `number`. `m.f32.meanBoundaryShearStress(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | none | The channel shape. | as for `flow_area` |
| `depth` | `number` | length | The depth of the water. | length, above 0 |
| `slope` | `number` | none | The bed slope. | no unit, 0 or more |
| `density` | `number` | mass per volume (kg/m³) | The density of the water. | mass of water for each unit of volume, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The shear stress, in force for each unit of area.
- **Errors:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.meanBoundaryShearStress(section, 1, 0.001, 1000, 9.81));
console.log(m.f32.meanBoundaryShearStress(section, 1, 0.001, 1000, 9.81));
```

```text
5.886
5.886000156402588
```

- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `trapezoidalWeirDischarge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `m.f64.trapezoidalWeirDischarge(width, side_slope, head, cd, g)` gives a `number`. `m.f32.trapezoidalWeirDischarge(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | The width. | bottom width, length, above 0 |
| `side_slope` | `number` | none (horizontal per vertical) | The side slope. | horizontal over vertical, 0 or more |
| `head` | `number` | length | The head above the weir crest. | length, 0 or more |
| `cd` | `number` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The discharge, in volume each unit of time.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.trapezoidalWeirDischarge(2, 1, 0.3, 0.6, 9.81));
console.log(m.f32.trapezoidalWeirDischarge(2, 1, 0.3, 0.6, 9.81));
```

```text
0.6521378288674871
0.6521378755569458
```

- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `trapezoidalWeirHead`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `m.f64.trapezoidalWeirHead(width, side_slope, discharge, cd, g)` gives a `number`. `m.f32.trapezoidalWeirHead(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `number` | length | The width. | bottom width, length, above 0 |
| `side_slope` | `number` | none (horizontal per vertical) | The side slope. | 0 or more |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `cd` | `number` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The head, in length units.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.trapezoidalWeirHead(2, 1, 5, 0.6, 9.81));
console.log(m.f32.trapezoidalWeirHead(2, 1, 5, 0.6, 9.81));
```

```text
1.0043958535197413
1.0043957233428955
```

- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `vNotchWeirHead`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `m.f64.vNotchWeirHead(angle, discharge, cd, g)` gives a `number`. `m.f32.vNotchWeirHead(...)` takes the same arguments and rounds in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | radian | The full angle of the V notch. | in radians, above 0 and below pi |
| `discharge` | `number` | volume per time (m³/s in SI) | The discharge. | volume per time, 0 or more |
| `cd` | `number` | none | The weir coefficient. | weir coefficient, above 0 |
| `g` | `number` | length per time² (m/s²) | The acceleration of gravity. | gravity, above 0 |

- **Result:** `number`. The head, in length units.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative. The call throws a `FluidChannelError`. Read `input` to see which argument to correct and `reason` to see why. A wrong number of arguments gives `bad_call`.
- **Example:**

```js
console.log(m.f64.vNotchWeirHead(1.5, 5, 0.6, 9.81));
console.log(m.f32.vNotchWeirHead(1.5, 5, 0.6, 9.81));
```

```text
1.7033232636914146
1.703323245048523
```

- **Method:** The library turns the V-notch equation around.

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

## Number types

Plain calls take JavaScript `number` values. The `f64` members keep double precision;
the existing `f32` members calculate in single precision.
Each plain function also has an `F32` ending, for example `flowAreaF32`.
It rounds every real input with `Math.fround`, including record fields and array items,
uses the single precision calculation and gives a single precision result.
The same endings work on `f64` and `f32`, and on `loadExpansion()` functions.

`Ratio` takes a `bigint` or `{ num, den }` with `bigint` parts for every real input.
You can mix them in one call. Record fields and array items accept the same forms;
record tags (`kind`, `barrel`) and step counts stay ordinary numbers.
Each input integer or ratio part must fit in a signed 64-bit integer.
A zero denominator is an error. Negative denominators are accepted.

Most ratio calls round each ratio to double precision and return a `number`.
An integer that double precision cannot hold exactly, such as `9007199254740993n`,
is an error in these calls. `shieldsParameterRatio` and `criticalShearStressRatio`
return an exact reduced `{ num, den }` with a positive denominator.
Their integer arithmetic stays exact, including integers above `2^53`.
The `I64` ending takes only `bigint` real inputs and has the same result rules as `Ratio`.
Both endings use double precision for rounded results, even on `f32`.

```js
import { load, loadExpansion } from '@ricemath/fluid-channel';
const m = await load();
const e = await loadExpansion();
const section = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
const exactSection = { width: 3n, bottom_width: 0n, side_slope: 0n, diameter: 0n, kind: 0 };
console.log(m.f64.flowArea(section, 2)); // output: 6
console.log(m.f64.flowAreaF32(section, 2)); // output: 6
console.log(m.f64.flowAreaRatio(exactSection, { num: 1n, den: 2n })); // output: 1.5
console.log(m.f64.flowAreaI64(exactSection, 2n)); // output: 6
console.log(e.f64.shieldsParameterRatio({ num: 33n, den: 2n }, 2650n, 1000n,
  { num: 1n, den: 100n }, 10n)); // output: { num: 1n, den: 10n }
```

`standardStepProfile` has `F32` only: the shared table has no ratio or integer form
for its output buffer. Its stations and depths use the existing arrays.
The batch functions `rectangular_weir_discharge_batch` and `broad_crested_weir_discharge_batch`
have no JavaScript forms: the present binding has no batch input or per-lane result ABI.
`batch_kernel` selects a Rust implementation and has no numeric JavaScript call.
All other bound functions support the endings allowed by the shared number-form table.

A list can have at most 16777216 values. Use any consistent system of units.
Manning's unit factor `k` is 1 in SI and 1.486 in US customary units.
Angles are in radians. Side slopes are horizontal divided by vertical.
Use one module instance for each thread.

## Measured inputs and uncertainty

The plain calls above do not change. Each call keeps its name, its arguments, its errors and its result bits.
This section is only for inputs that you measured.

Pass `{ value, stdDev }` records in place of numbers, under the same member names. Records and numbers can be mixed.
The call returns `{ value, stdDev, gradient, inputs, warnings }`. `value` has the same bits as the plain result.
`gradient` holds one partial derivative for each input slot, in argument order. `inputs` names the slots.
A section has two slots (`width` and an empty slot for a rectangle). An exact number has `stdDev` 0.

```js
import { load } from '@ricemath/fluid-channel';

const { f64 } = await load();
const channel = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
// Plain call: a number in, a number out. It is unchanged.
console.log(f64.flowArea(channel, 0.5));
// output: 1.5
// The same call with measured inputs: the width is 3 +/- 0.03, the depth is 0.5 +/- 0.01.
const r = f64.flowArea({ ...channel, width: { value: 3, stdDev: 0.03 } }, { value: 0.5, stdDev: 0.01 });
console.log(r.value, r.stdDev, r.gradient, r.inputs);
// output: 1.5 0.03354101966249685 [ 0.5, 0, 3 ] [ 'width', '', 'depth' ]
```

The inputs are independent: `stdDev` assumes that the errors of the inputs are not correlated.
For correlated inputs, use the gradient `g`, the deviations `u` and the correlation matrix `r`.
The variance is the sum of `g[i] g[j] u[i] u[j] r[i][j]` over all `i` and `j`.

```js
const g = [r.gradient[0], r.gradient[2]];
const u = [0.03, 0.01];
const corr = [[1, 0.8], [0.8, 1]];
let variance = 0;
for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) variance += g[i] * g[j] * u[i] * u[j] * corr[i][j];
console.log(Math.sqrt(variance));
// output: 0.04295346318982906
```

A call throws `FluidChannelError` for a negative, infinite or NaN `stdDev` (the error names `std_dev`), for a
nominal point that the plain call refuses, and for a RiceMath `Uncertain` object (its correlations would be lost).
When the interval of two standard deviations of an input leaves its range, the result has an entry
`{ kind: 'near_limit', input }` in `warnings`, and `console.warn` names the input.
`directStepLength`, `profileClass` and `standardStepProfile` have no measured form.

The 14 functions of `loadExpansion` (the parabola, compound-section and sediment functions) also take
measured inputs. Give a `{ value, stdDev }` record in place of a number for one or more inputs. The call
then returns `{ value, stdDev, gradient, inputs, warnings }` as the other measured calls do. The inputs are
independent. The `value` is the plain result. A negative `stdDev` throws a `FluidChannelError`.

## Accuracy

The validation report records 27 functions of the Rust core, with 2,342 rows for each number type.
Each row compares the library with a reference value that was computed with mpmath at 100 digits.
The largest error is 13.28 for `f64` and 7.424 for `f32`.
The unit of this error is the machine epsilon of the number type, multiplied by the size of the result.
It is not a percentage.
The checks cover the tested rows only, not all inputs and not measured data.
The full numbers are in the [validation report](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/validation-report.json).

## Release notes

- 0.1.1 (2026-12-10): the first release of `@ricemath/fluid-channel` on npm. It has the functions of the Rust crate release 0.1.1 and the TypeScript types.
- 0.1.0 (2026-12-08): the Rust crate only. The npm package has no 0.1.0.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).

## Technical notes

- Read [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/wasm.md) for the module interface, the build and the tests.
- The `.wasm` file is built from the Rust crate with `wasm/build-npm.sh`.
- Tests replay the validation rows through the JavaScript layer and require the same result bits as Rust.
- `wasm/tests/readme.mjs` packs the package, installs it offline and runs every example of this page.
  It compares each output with the block after the example.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
