# Excel add-in (Office.js custom functions)

## Status

| Part | Status |
|---|---|
| 1 to 4: functions, errors, `functions.json`, manifest, runtime page, build | done |
| 5: this document, the example and the README line | done |
| Publication (AppSource, npm) | not done: nothing is published |
| XLL (native add-in) | follows: see [docs/excel-xll.md](excel-xll.md) |

Nothing of the add-in is published. You build it from a checkout.

## Functions

The add-in has 40 custom functions in the namespace `FLUIDCHANNEL`. Type them in a cell as `=FLUIDCHANNEL.<ID>(...)`.
All numbers are double precision. There is no single precision.
A record argument (`section`, `culvert`, `reach`) is a range of one row, in the field order below.

- `section`: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle).
- `culvert`: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box).
- `reach`: discharge, n, slope, k, g.

Lengths are in the unit of the caller. `k` is 1 in SI and 1.486 in US customary units. You supply every roughness and weir coefficient.

| Excel name | Arguments (units and ranges) | Rust function |
|---|---|---|
| `FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS` | `culvert`: One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units); `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `culvert_full_flow_loss` |
| `FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER` | `culvert`: One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units); `g`: Gravity, greater than 0, in the unit of the lengths per second squared; `outlet_depth`: Depth at the outlet, at least 0, a length; `slope`: Barrel slope, finite, dimensionless | `culvert_outlet_control_headwater` |
| `FLUIDCHANNEL.CULVERT_FULL_FLOW_DISCHARGE` | `culvert`: One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit; `loss`: Head loss, at least 0, a length; `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units); `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `culvert_full_flow_discharge` |
| `FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_DISCHARGE` | `culvert`: One row: diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); lengths in the caller's unit; `headwater`: Headwater depth, a length; `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units); `g`: Gravity, greater than 0, in the unit of the lengths per second squared; `outlet_depth`: Depth at the outlet, at least 0, a length; `slope`: Barrel slope, finite, dimensionless | `culvert_outlet_control_discharge` |
| `FLUIDCHANNEL.FLOW_AREA` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length | `flow_area` |
| `FLUIDCHANNEL.WETTED_PERIMETER` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length | `wetted_perimeter` |
| `FLUIDCHANNEL.TOP_WIDTH` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length | `top_width` |
| `FLUIDCHANNEL.HYDRAULIC_RADIUS` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length | `hydraulic_radius` |
| `FLUIDCHANNEL.CENTROID_DEPTH` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length | `centroid_depth` |
| `FLUIDCHANNEL.FROUDE_NUMBER` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `froude_number` |
| `FLUIDCHANNEL.CRITICAL_DEPTH` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `critical_depth` |
| `FLUIDCHANNEL.SPECIFIC_ENERGY` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `specific_energy` |
| `FLUIDCHANNEL.ALTERNATE_DEPTH` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `alternate_depth` |
| `FLUIDCHANNEL.MINIMUM_SPECIFIC_ENERGY` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `minimum_specific_energy` |
| `FLUIDCHANNEL.ENERGY_DISCHARGE` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length; `energy`: Specific energy, greater than 0, a length; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `energy_discharge` |
| `FLUIDCHANNEL.MAX_DISCHARGE_AT_ENERGY` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `energy`: Specific energy, greater than 0, a length; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `max_discharge_at_energy` |
| `FLUIDCHANNEL.SPECIFIC_FORCE` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `specific_force` |
| `FLUIDCHANNEL.SEQUENT_DEPTH` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `sequent_depth` |
| `FLUIDCHANNEL.JUMP_HEAD_LOSS` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `jump_head_loss` |
| `FLUIDCHANNEL.NORMAL_DEPTH` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `n`: Manning roughness, greater than 0, in the unit system of k; `slope`: Bed slope, greater than 0, dimensionless; `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units) | `normal_depth` |
| `FLUIDCHANNEL.CHEZY_NORMAL_DEPTH` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `c`: Chezy coefficient, greater than 0; `slope`: Bed slope, greater than 0, dimensionless | `chezy_normal_depth` |
| `FLUIDCHANNEL.FRICTION_SLOPE` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, at least 0, a length; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `n`: Manning roughness, greater than 0, in the unit system of k; `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units) | `friction_slope` |
| `FLUIDCHANNEL.GVF_SLOPE` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, greater than 0, a length (at most the diameter for a circle); `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `n`: Manning roughness, greater than 0, in the unit system of k; `slope`: Bed slope, finite, dimensionless (negative for an adverse bed); `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units); `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `gvf_slope` |
| `FLUIDCHANNEL.DIRECT_STEP_LENGTH` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `discharge`: Discharge, greater than 0, in the unit of the lengths cubed per second; `n`: Manning roughness, greater than 0, in the unit system of k; `slope`: Bed slope, finite, dimensionless (negative for an adverse bed); `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units); `g`: Gravity, greater than 0, in the unit of the lengths per second squared; `depths`: Exactly two cells, read row by row: positive first and last depths, lengths; `steps`: Number of steps, a whole number from 1 to 4294967295, dimensionless | `direct_step_length` |
| `FLUIDCHANNEL.PROFILE_CLASS` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, greater than 0, a length (at most the diameter for a circle); `discharge`: Discharge, greater than 0, in the unit of the lengths cubed per second; `n`: Manning roughness, greater than 0, in the unit system of k; `slope`: Bed slope, finite, dimensionless (negative for an adverse bed); `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units); `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `profile_class` |
| `FLUIDCHANNEL.STANDARD_STEP_DEPTH` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `discharge`: Discharge, greater than 0, in the unit of the lengths cubed per second; `n`: Manning roughness, greater than 0, in the unit system of k; `slope`: Bed slope, finite, dimensionless (negative for an adverse bed); `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units); `g`: Gravity, greater than 0, in the unit of the lengths per second squared; `depth`: Known depth, greater than 0, a length (at most the diameter for a circle); `dx`: Step length, finite and nonzero, a length; positive upstream for subcritical flow, negative downstream for supercritical flow | `standard_step_depth` |
| `FLUIDCHANNEL.STANDARD_STEP_PROFILE` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `reach`: One row: discharge, n, slope, k, g (units as in STANDARD_STEP_DEPTH); `depth`: Known depth at the start, greater than 0, a length (at most the diameter for a circle); `stations`: Station positions, read row by row, finite nonzero lengths of one sign with increasing magnitude; same direction as STANDARD_STEP_DEPTH; `depths`: Initial depth buffer, read row by row, as many cells as stations; values are replaced by the wrapper | `standard_step_profile` |
| `FLUIDCHANNEL.MANNING_DISCHARGE` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, greater than 0, a length (at most the diameter for a circle); `n`: Manning roughness, greater than 0, in the unit system of k; `slope`: Bed slope, at least 0, dimensionless; `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units) | `manning_discharge` |
| `FLUIDCHANNEL.CHEZY_DISCHARGE` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, greater than 0, a length (at most the diameter for a circle); `c`: Chezy coefficient, greater than 0, in length to the power one half per second; `slope`: Bed slope, at least 0, dimensionless | `chezy_discharge` |
| `FLUIDCHANNEL.CRITICAL_SLOPE` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `discharge`: Discharge, greater than 0, in the unit of the lengths cubed per second; `n`: Manning roughness, greater than 0, in the unit system of k; `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units); `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `critical_slope` |
| `FLUIDCHANNEL.MANNING_ROUGHNESS` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, greater than 0, a length (at most the diameter for a circle); `discharge`: Discharge, greater than 0, in the unit of the lengths cubed per second; `slope`: Bed slope, greater than 0, dimensionless; `k`: Unit constant, greater than 0 (1 in SI, 1.486 in US customary units) | `manning_roughness` |
| `FLUIDCHANNEL.CHEZY_COEFFICIENT` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, greater than 0, a length (at most the diameter for a circle); `discharge`: Discharge, greater than 0, in the unit of the lengths cubed per second; `slope`: Bed slope, greater than 0, dimensionless | `chezy_coefficient` |
| `FLUIDCHANNEL.MEAN_BOUNDARY_SHEAR_STRESS` | `section`: One row: width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); lengths in the caller's unit; `depth`: Depth, greater than 0, a length (at most the diameter for a circle); `slope`: Bed slope, at least 0, dimensionless; `density`: Fluid density, greater than 0, in mass per volume; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `mean_boundary_shear_stress` |
| `FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE` | `width`: Crest width, greater than 0, a length; `head`: Head over the crest, at least 0, a length; `cd`: Caller-supplied discharge coefficient, greater than 0, dimensionless; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `rectangular_weir_discharge` |
| `FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE` | `angle`: Full notch angle, greater than 0 and less than pi, in radians; `head`: Head over the notch, at least 0, a length; `cd`: Caller-supplied discharge coefficient, greater than 0, dimensionless; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `v_notch_weir_discharge` |
| `FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE` | `width`: Crest width, greater than 0, a length; `head`: Head over the crest, at least 0, a length; `cd`: Caller-supplied discharge coefficient, greater than 0, dimensionless; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `broad_crested_weir_discharge` |
| `FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD` | `width`: Crest width, greater than 0, a length; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `cd`: Caller-supplied discharge coefficient, greater than 0, dimensionless; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `rectangular_weir_head` |
| `FLUIDCHANNEL.TRAPEZOIDAL_WEIR_DISCHARGE` | `width`: Crest width, greater than 0, a length; `side_slope`: Side slope, horizontal per vertical, at least 0, dimensionless; `head`: Head over the crest, at least 0, a length; `cd`: Caller-supplied discharge coefficient, greater than 0, dimensionless; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `trapezoidal_weir_discharge` |
| `FLUIDCHANNEL.TRAPEZOIDAL_WEIR_HEAD` | `width`: Crest width, greater than 0, a length; `side_slope`: Side slope, horizontal per vertical, at least 0, dimensionless; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `cd`: Caller-supplied discharge coefficient, greater than 0, dimensionless; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `trapezoidal_weir_head` |
| `FLUIDCHANNEL.V_NOTCH_WEIR_HEAD` | `angle`: Full notch angle, greater than 0 and less than pi, in radians; `discharge`: Discharge, at least 0, in the unit of the lengths cubed per second; `cd`: Caller-supplied discharge coefficient, greater than 0, dimensionless; `g`: Gravity, greater than 0, in the unit of the lengths per second squared | `v_notch_weir_head` |

## Errors

A failed call shows an Excel error. The message appears when you hover over the cell.

| Cause | Excel error | Message |
|---|---|---|
| The core reports `invalid_input` or `no_value` | `#NUM!` | `<code>: <input>: <reason>` |
| Any other core error (for example `out_of_range` or `no_convergence`) | `#VALUE!` | `<code>: <reason>` |
| A range of the wrong shape | `#VALUE!` | for example `section: expected one row of 5 cells` |
| An enum outside its values | `#NUM!` | for example `kind: must be 0 (rectangle), 1 (trapezoid), 2 (triangle) or 3 (circle)` |

## How it works

- One shared runtime page (`excel/src/functions.html`) loads the WebAssembly module and the JavaScript wrapper once. Every function uses it.
- `register.ts` associates each function id with its implementation in `excel/src/functions.ts`.
- `excel/generated/functions.json` is generated from the JSDoc of `functions.ts` by `excel/tools/addin.mjs functions-json`. The gate checks that the file matches.
- Each function reads its ranges, calls the wrapper, and the wrapper calls the Rust function of the same name. The Rust code does the math. The add-in has no math of its own.
- The manifest `excel/manifest.xml` registers the functions and the runtime page.

## Build and sideload

These are owner steps. The gate does not run them.

1. Build: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve the folder over HTTPS on `localhost:3000`. The URLs in the manifest are placeholders. Replace them to host the add-in elsewhere.
3. In Excel, open Insert > Add-ins > Upload My Add-in and choose the manifest.
4. The online `office-addin-manifest validate` is an owner check. The gate does not run it.

## Lint and tests

The gate (`tools/gate.sh`) runs these Excel steps:

- `functions.json` matches the JSDoc.
- `tsc --strict --noEmit`.
- `eslint` (typescript-eslint strict) and `prettier --check`.
- The manifest check.
- Node tests (`node:test`, no Excel needed) over the wasm module: every `excel/tests/*.test.ts`.
- The add-in build.

The gate never runs `npm install`. Install the host tools once with this command:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Write a lint exception in this form only. The reason is required:

```ts
// eslint-disable-next-line <rule> -- <reason>
```

## Example

The example loads the module from its first argument and prints what an Excel user sees. A test keeps the output equal to this document.
Run it with `node --experimental-strip-types excel/examples/example.ts target/wasm/fluid-channel.wasm`.

<!-- expected output of excel/examples/example.ts -->
```text
=FLUIDCHANNEL.FLOW_AREA(A1:E1, 1.2) -> 4.56
=FLUIDCHANNEL.FROUDE_NUMBER(A1:E1, 1.2, 6, 9.81) -> 0.465546961211
=FLUIDCHANNEL.MANNING_DISCHARGE(A1:E1, 1.2, 0.014, 0.001, 1) -> 8.27999932843
=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(2, 0.3, 0.62, 9.81) -> 0.601674782586
=FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS(A2:G2, 2, 1, 9.81) -> 0.31802920196
=FLUIDCHANNEL.FLOW_AREA(A1:E1, -1) -> #NUM! (invalid_input: depth: must be at least 0)
=FLUIDCHANNEL.FLOW_AREA(A1:D1, 1.2) -> #VALUE! (section: expected one row of 5 cells)
```

The source:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/fluid-channel.js";
import { ExcelError, setEngine } from "../src/engine.ts";
import {
  culvert_full_flow_loss,
  flow_area,
  froude_number,
  manning_discharge,
  rectangular_weir_discharge,
} from "../src/functions.ts";

type Cell = () => number;

/** Shows a number as Excel shows it with 12 significant digits. */
function show(value: number): string {
  return String(Number(value.toPrecision(12)));
}

/** Evaluates one cell: a number, or the error code with its hover message. */
function evaluate(cell: Cell): string {
  try {
    return show(cell());
  } catch (error) {
    if (error instanceof ExcelError) {
      return `${error.code} (${error.message})`;
    }
    throw error;
  }
}

const modulePath = process.argv[2];
if (modulePath === undefined) {
  throw new Error("usage: node --experimental-strip-types example.ts <module.wasm>");
}
setEngine(await load(readFileSync(modulePath)));

const trapezoid = [[0, 2, 1.5, 0, 1]];
const rows: [string, Cell][] = [
  ["=FLUIDCHANNEL.FLOW_AREA(A1:E1, 1.2)", (): number => flow_area(trapezoid, 1.2)],
  [
    "=FLUIDCHANNEL.FROUDE_NUMBER(A1:E1, 1.2, 6, 9.81)",
    (): number => froude_number(trapezoid, 1.2, 6, 9.81),
  ],
  [
    "=FLUIDCHANNEL.MANNING_DISCHARGE(A1:E1, 1.2, 0.014, 0.001, 1)",
    (): number => manning_discharge(trapezoid, 1.2, 0.014, 0.001, 1),
  ],
  [
    "=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(2, 0.3, 0.62, 9.81)",
    (): number => rectangular_weir_discharge(2, 0.3, 0.62, 9.81),
  ],
  [
    "=FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS(A2:G2, 2, 1, 9.81)",
    (): number => culvert_full_flow_loss([[1.2, 0, 0, 30, 0.013, 0.5, 0]], 2, 1, 9.81),
  ],
  ["=FLUIDCHANNEL.FLOW_AREA(A1:E1, -1)", (): number => flow_area(trapezoid, -1)],
  ["=FLUIDCHANNEL.FLOW_AREA(A1:D1, 1.2)", (): number => flow_area([[0, 2, 1.5, 0]], 1.2)],
];

for (const [formula, cell] of rows) {
  console.log(`${formula} -> ${evaluate(cell)}`);
}
```
