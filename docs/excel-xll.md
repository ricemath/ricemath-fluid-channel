# FLUIDCHANNEL, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

In Excel you type a formula such as `=FLUIDCHANNEL.FLOW_AREA(A1:E1, 1)` in a cell. Each function returns one number, or a cell error such as `#NUM!`. Excel uses double precision only. The add-in is in this repository only. It is in no package registry.

## Install

**Supported:** 64-bit Excel for Windows. The add-in file is an XLL. It is not signed.

### Which one to choose

- An **Office add-in** (Office.js) runs in Excel on the web, on Mac and on Windows, and needs a web server. This checkout does not contain an Office add-in or its guide.
- An **XLL** is a file that Excel loads as an add-in. It runs in Windows desktop Excel, needs no web server and has no web-call overhead on large sheets. This is the route that this repository has. The speed has not been measured here.
- Both routes use the same names, `FLUIDCHANNEL.<NAME>`. Load only one route at a time.

### Install the XLL

1. Build or obtain the XLL from a source you trust. Copy
   `ricemath_fluidchannel.xll` to a trusted folder that you will keep in place.
2. For a downloaded file, right-click the XLL in Windows Explorer, select
   **Properties**, tick **Unblock** if shown, and select **Apply**, then **OK**.
   Do this before adding the file to Excel. If Windows has not marked the file
   as downloaded, the Unblock checkbox may be absent.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. Select
   **Excel Add-ins** in the Manage list, then **Go > Browse**. Select the XLL,
   enable its checkbox and select **OK**.
4. Use the `FLUIDCHANNEL.*` functions in cells. Load only one add-in route.

The add-in is never signed (D55). Windows SmartScreen or Excel may warn about
an unsigned add-in. The owner must assess the file's origin before enabling it.
Unblocking does not sign the file or override an organization's add-in policy;
follow that policy if Excel still blocks loading. No certificate is needed to
build this XLL.

To get the XLL file, build it from a checkout. The commands are in [Technical notes](#technical-notes).

**Import line:** none. Excel finds the `FLUIDCHANNEL.*` names after you load the add-in.

## Quick start

### Get a result

Put the numbers `3, 0, 0, 0, 0` in cells A1:E1. This is a rectangular section 3 m wide. Lengths are in metres, `Q` is in m³/s and `g` is in m/s². Type these formulas in other cells:

```text
=FLUIDCHANNEL.FLOW_AREA(A1:E1, 1)
=FLUIDCHANNEL.SPECIFIC_ENERGY(A1:E1, 1, 2, 9.81)
=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(2, 0.5, 0.62, 9.81)
```

### Show an error

A depth of -1 is not valid. The cell shows `#NUM!`.

```text
=FLUIDCHANNEL.FLOW_AREA(A1:E1, -1)
```

The test harness prints the same four calls with 12 significant digits (`%.12g`). Excel shows the digits that the cell format allows.

<!-- expected output of the XLL harness example -->
```text
FLUIDCHANNEL.FLOW_AREA = 3
FLUIDCHANNEL.SPECIFIC_ENERGY = 1.02265262204
FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE = 1.2945980071
FLUIDCHANNEL.FLOW_AREA (depth -1) = #NUM!
```

The batch functions are available in the Rust library only.
Not in this language: rectangular_weir_discharge_batch, broad_crested_weir_discharge_batch, batch_kernel.

## Numbers with an uncertainty (the `_U` forms)

Each function of the XLL that has a form with an uncertainty in the C library has a second function with the ending `_U`. For example, `FLUIDCHANNEL.FLOW_AREA_U`. There are 51 of them. They have the same inputs as the plain function, and then one standard deviation for each input.

- A section or a culvert is a range, as in the plain function. Its standard deviations are a second range of the same size. The last cell is the kind. Excel ignores it, but it must hold a number.
- Each other input is one cell. The standard deviations of these inputs follow in the same order, after all the inputs.
- The result is one row of three cells: the value, the standard deviation and a note. The note is text, for example `no note` or `near_limit: input 2`.
- `standard_step_depth` gives the reach (discharge, n, slope, k, g) as five single cells, in the same way as the plain function.
- A bad input gives a cell error, as in the plain function. A standard deviation that is below zero gives `#NUM!`.
- A value that is not a number gives the error `#NUM!` in its cell.

Example: `=FLUIDCHANNEL.FLOW_AREA_U(A1:E1, A2:E2, 0.3, 0.01)`. Row 1 holds the section. Row 2 holds the standard deviations of the section. The depth is 0.3 and its standard deviation is 0.01.

The functions that take a callback are not in the XLL, and none of the 51 forms needs one.

## Functions

Use one consistent set of units in each call. L is length and T is time. `g` is L/T². `slope` and side slopes have no unit. Angles are in radians. `n` is the Manning roughness that you give (s/m^(1/3) in SI), `k` is its unit factor (1 for SI, 1.486 for US customary units), `c` is the Chezy coefficient (L^(1/2)/T) and `cd` is the weir coefficient. There are no design-code factors or coefficient tables.

The table lists every function, its arguments in order and its result unit. Each name links to its section.

| Excel name | Excel arguments | Result units |
|---|---|---|
| `FLUIDCHANNEL.FLOW_AREA` | `section, depth` | L² |
| `FLUIDCHANNEL.WETTED_PERIMETER` | `section, depth` | L |
| `FLUIDCHANNEL.TOP_WIDTH` | `section, depth` | L |
| `FLUIDCHANNEL.HYDRAULIC_RADIUS` | `section, depth` | L |
| `FLUIDCHANNEL.CENTROID_DEPTH` | `section, depth` | L |
| `FLUIDCHANNEL.FROUDE_NUMBER` | `section, depth, Q, g` | dimensionless |
| `FLUIDCHANNEL.CRITICAL_DEPTH` | `section, Q, g` | L |
| `FLUIDCHANNEL.MANNING_DISCHARGE` | `section, depth, n, slope, k` | L³/T |
| `FLUIDCHANNEL.CHEZY_DISCHARGE` | `section, depth, c, slope` | L³/T |
| `FLUIDCHANNEL.CRITICAL_SLOPE` | `section, Q, n, k, g` | dimensionless |
| `FLUIDCHANNEL.NORMAL_DEPTH` | `section, Q, n, slope, k` | L |
| `FLUIDCHANNEL.CHEZY_NORMAL_DEPTH` | `section, Q, c, slope` | L |
| `FLUIDCHANNEL.SPECIFIC_ENERGY` | `section, depth, Q, g` | L |
| `FLUIDCHANNEL.ALTERNATE_DEPTH` | `section, depth, Q, g` | L |
| `FLUIDCHANNEL.SPECIFIC_FORCE` | `section, depth, Q, g` | L³ |
| `FLUIDCHANNEL.SEQUENT_DEPTH` | `section, depth, Q, g` | L |
| `FLUIDCHANNEL.JUMP_HEAD_LOSS` | `section, depth, Q, g` | L |
| `FLUIDCHANNEL.FRICTION_SLOPE` | `section, depth, Q, n, k` | dimensionless |
| `FLUIDCHANNEL.GVF_SLOPE` | `section, depth, Q, n, slope, k, g` | dimensionless |
| `FLUIDCHANNEL.DIRECT_STEP_LENGTH` | `section, Q, n, slope, k, g, depths, steps` | L |
| `FLUIDCHANNEL.STANDARD_STEP_DEPTH` | `section, Q, n, slope, k, g, depth, dx` | L |
| `FLUIDCHANNEL.STANDARD_STEP_PROFILE` | `section, reach (Q, n, slope, k, g), depth, stations` (a range of one column) | L, one value per station |
| `FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE` | `width, head, cd, g` | L³/T |
| `FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE` | `angle, head, cd, g` | L³/T |
| `FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE` | `width, head, cd, g` | L³/T |
| `FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD` | `width, Q, cd, g` | L |
| `FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS` | `culvert, Q, k, g` | L |
| `FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER` | `culvert, Q, k, g, outlet_depth, slope` | L |
| `FLUIDCHANNEL.CULVERT_FULL_FLOW_DISCHARGE` | `culvert, loss, k, g` | L³/T |
| `FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_DISCHARGE` | `culvert, headwater, k, g, outlet_depth, slope` | L³/T |
| `FLUIDCHANNEL.MINIMUM_SPECIFIC_ENERGY` | `section, Q, g` | L |
| `FLUIDCHANNEL.ENERGY_DISCHARGE` | `section, depth, energy, g` | L³/T |
| `FLUIDCHANNEL.MAX_DISCHARGE_AT_ENERGY` | `section, energy, g` | L³/T |
| `FLUIDCHANNEL.PROFILE_CLASS` | `section, depth, Q, n, slope, k, g` | class code 1 to 12 |
| `FLUIDCHANNEL.MANNING_ROUGHNESS` | `section, depth, Q, slope, k` | no unit |
| `FLUIDCHANNEL.CHEZY_COEFFICIENT` | `section, depth, Q, slope` | L^(1/2)/T |
| `FLUIDCHANNEL.MEAN_BOUNDARY_SHEAR_STRESS` | `section, depth, slope, density, g` | force/area |
| `FLUIDCHANNEL.TRAPEZOIDAL_WEIR_DISCHARGE` | `width, side_slope, head, cd, g` | L³/T |
| `FLUIDCHANNEL.TRAPEZOIDAL_WEIR_HEAD` | `width, side_slope, Q, cd, g` | L |
| `FLUIDCHANNEL.V_NOTCH_WEIR_HEAD` | `angle, Q, cd, g` | L |

Not in this language: abs, asin, cbrt, from_f64, hypot, is_finite, is_nan, max, min, powf, sqrt, tan, to_f64.

These functions are in the Rust library. This add-in does not have them. `FLUIDCHANNEL.STANDARD_STEP_PROFILE` gives one depth for each station in a range, and spills into a column of cells. It takes at most 256 stations. Use `FLUIDCHANNEL.STANDARD_STEP_DEPTH` for one step. The other names are Rust helpers, not hydraulic functions.

### The range inputs

`section` is a range of five cells with numbers, in this order: `width, bottom_width, side_slope, diameter, kind`. A row or a column works. Set the dimensions that the section does not use to zero. Depth is measured above the lowest point; side slope is horizontal/vertical.

| `kind` | Section | Dimensions used |
|---|---|---|
| 0 | Rectangle | width (L) |
| 1 | Symmetric trapezoid | bottom_width (L), side_slope |
| 2 | Triangle | side_slope |
| 3 | Part-full circle | diameter (L) |

`culvert` is a range of seven cells with numbers, in this order: `diameter, span, rise, length, n, entrance_loss, barrel`. Both barrels read length, n and entrance_loss. Set unused dimensions to zero. These calls assume a full barrel under outlet control.

| `barrel` | Shape | Dimensions used |
|---|---|---|
| 0 | Circle | diameter |
| 1 | Box | span, rise |

For the step functions, the reach is **separate scalar arguments**: `Q, n, slope, k, g`. For direct steps, `depths` is a range of two cells (`depth_start, depth_end`), and `steps` is a whole number from 1 to 4294967295. For standard steps, `dx` is positive upstream for slow flow and negative downstream for fast flow. Direct-step length is positive downstream. A circular normal depth returns the smaller root when there are two.

### `FLUIDCHANNEL.FLOW_AREA`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `=FLUIDCHANNEL.FLOW_AREA(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The area of the water, in length squared. One number in a cell, in L².
- **Errors:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.FLOW_AREA(A1:E1, 1)
```

```text
3
```

- **Method:** The library uses the area formula of the shape.

### `FLUIDCHANNEL.WETTED_PERIMETER`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `=FLUIDCHANNEL.WETTED_PERIMETER(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The length of the wet wall, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.WETTED_PERIMETER(A1:E1, 1)
```

```text
5
```

- **Method:** The library uses the perimeter formula of the shape.

### `FLUIDCHANNEL.TOP_WIDTH`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `=FLUIDCHANNEL.TOP_WIDTH(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The width of the surface, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.TOP_WIDTH(A1:E1, 1)
```

```text
3
```

- **Method:** The library uses the surface width formula of the shape.

### `FLUIDCHANNEL.HYDRAULIC_RADIUS`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `=FLUIDCHANNEL.HYDRAULIC_RADIUS(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The hydraulic radius, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.HYDRAULIC_RADIUS(A1:E1, 1)
```

```text
0.6
```

- **Method:** The library divides the flow area by the wetted perimeter.

### `FLUIDCHANNEL.CENTROID_DEPTH`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `=FLUIDCHANNEL.CENTROID_DEPTH(section, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** The depth of the centre of the water area below the surface, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, a size is out of range, or the depth is out of range. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.CENTROID_DEPTH(A1:E1, 1)
```

```text
0.5
```

- **Method:** The library uses the centroid formula of the shape.

### `FLUIDCHANNEL.FROUDE_NUMBER`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `=FLUIDCHANNEL.FROUDE_NUMBER(section, depth, Q, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume each unit of time, 0 or more |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The Froude number, a number without unit. One number in a cell, in dimensionless.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.FROUDE_NUMBER(A1:E1, 1, 2, 9.81)
```

```text
0.212850285605
```

- **Method:** The library divides the speed of the water by the speed of a small wave.

### `FLUIDCHANNEL.CRITICAL_DEPTH`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `=FLUIDCHANNEL.CRITICAL_DEPTH(section, Q, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume each unit of time, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The critical depth, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.CRITICAL_DEPTH(A1:E1, 2, 9.81)
```

```text
0.356491756341
```

- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `FLUIDCHANNEL.MANNING_DISCHARGE`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `=FLUIDCHANNEL.MANNING_DISCHARGE(section, depth, n, slope, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `n` | number (cell or value) | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `slope` | number (cell or value) | none | Bed slope. | bed slope, 0 or more |
| `k` | number (cell or value) | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0; 1 for SI |

- **Result:** The discharge, in volume each unit of time. One number in a cell, in L³/T.
- **Errors:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.MANNING_DISCHARGE(A1:E1, 1, 0.03, 0.001, 1)
```

```text
2.24957684728
```

- **Method:** The library uses the Manning equation.

### `FLUIDCHANNEL.CHEZY_DISCHARGE`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `=FLUIDCHANNEL.CHEZY_DISCHARGE(section, depth, c, slope)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `c` | number (cell or value) | m^(1/2)/s in SI | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | number (cell or value) | none | Bed slope. | bed slope, 0 or more |

- **Result:** The discharge, in volume each unit of time. One number in a cell, in L³/T.
- **Errors:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.CHEZY_DISCHARGE(A1:E1, 1, 40, 0.001)
```

```text
2.93938769134
```

- **Method:** The library uses the Chezy equation.

### `FLUIDCHANNEL.CRITICAL_SLOPE`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `=FLUIDCHANNEL.CRITICAL_SLOPE(section, Q, n, k, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | number (cell or value) | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `k` | number (cell or value) | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The critical slope, a number without unit. One number in a cell, in dimensionless.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.CRITICAL_SLOPE(A1:E1, 2, 0.03, 1, 9.81)
```

```text
0.0165461658969
```

- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `FLUIDCHANNEL.NORMAL_DEPTH`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `=FLUIDCHANNEL.NORMAL_DEPTH(section, Q, n, slope, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | number (cell or value) | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `slope` | number (cell or value) | none | Bed slope. | no unit, above 0 |
| `k` | number (cell or value) | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. One number in a cell, in L.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.NORMAL_DEPTH(A1:E1, 2, 0.03, 0.001, 1)
```

```text
0.919799694021
```

- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `FLUIDCHANNEL.CHEZY_NORMAL_DEPTH`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `=FLUIDCHANNEL.CHEZY_NORMAL_DEPTH(section, Q, c, slope)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `c` | number (cell or value) | m^(1/2)/s in SI | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | number (cell or value) | none | Bed slope. | no unit, above 0 |

- **Result:** The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge. One number in a cell, in L.
- **Errors:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.CHEZY_NORMAL_DEPTH(A1:E1, 2, 40, 0.001)
```

```text
0.746514965941
```

- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `FLUIDCHANNEL.SPECIFIC_ENERGY`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `=FLUIDCHANNEL.SPECIFIC_ENERGY(section, depth, Q, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The specific energy, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.SPECIFIC_ENERGY(A1:E1, 1, 2, 9.81)
```

```text
1.02265262204
```

- **Method:** The library adds the depth and the speed head.

### `FLUIDCHANNEL.ALTERNATE_DEPTH`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `=FLUIDCHANNEL.ALTERNATE_DEPTH(section, depth, Q, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The alternate depth, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.ALTERNATE_DEPTH(A1:E1, 1, 2, 9.81)
```

```text
0.162259764444
```

- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `FLUIDCHANNEL.SPECIFIC_FORCE`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `=FLUIDCHANNEL.SPECIFIC_FORCE(section, depth, Q, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The specific force, in length cubed. One number in a cell, in L³.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.SPECIFIC_FORCE(A1:E1, 1, 2, 9.81)
```

```text
1.63591573225
```

- **Method:** The library adds the momentum term and the pressure term.

### `FLUIDCHANNEL.SEQUENT_DEPTH`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `=FLUIDCHANNEL.SEQUENT_DEPTH(section, depth, Q, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The sequent depth, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.SEQUENT_DEPTH(A1:E1, 1, 2, 9.81)
```

```text
0.0836184439889
```

- **Method:** The library finds the other depth that has the same specific force.

### `FLUIDCHANNEL.JUMP_HEAD_LOSS`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `=FLUIDCHANNEL.JUMP_HEAD_LOSS(section, depth, Q, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The energy loss, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.JUMP_HEAD_LOSS(A1:E1, 1, 2, 9.81)
```

```text
2.30073683507
```

- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `FLUIDCHANNEL.FRICTION_SLOPE`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `=FLUIDCHANNEL.FRICTION_SLOPE(section, depth, Q, n, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `n` | number (cell or value) | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `k` | number (cell or value) | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** The friction slope, a number without unit. One number in a cell, in dimensionless.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.FRICTION_SLOPE(A1:E1, 1, 2, 0.03, 1)
```

```text
0.000790420734331
```

- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `FLUIDCHANNEL.GVF_SLOPE`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `=FLUIDCHANNEL.GVF_SLOPE(section, depth, Q, n, slope, k, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | length, above 0 |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `n` | number (cell or value) | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `slope` | number (cell or value) | none | Bed slope. | bed slope, any finite number |
| `k` | number (cell or value) | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The change of depth for each unit of length, a number without unit. One number in a cell, in dimensionless.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.GVF_SLOPE(A1:E1, 1, 2, 0.03, 0.001, 1, 9.81)
```

```text
0.000219524894601
```

- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `FLUIDCHANNEL.DIRECT_STEP_LENGTH`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `=FLUIDCHANNEL.DIRECT_STEP_LENGTH(section, Q, n, slope, k, g, depths, steps)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | number (cell or value) | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `slope` | number (cell or value) | none | Bed slope. | bed slope, any finite number |
| `k` | number (cell or value) | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |
| `depths` | range of 2 cells (numbers) | L | The start depth and the end depth. | the start depth and the end depth, each above 0 |
| `steps` | whole number | none | Number of equal depth steps. | number of equal depth steps, an integer from 1 to 4294967295; no unit |

- **Result:** The distance along the channel, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
A3:B3 = 1.2, 1
=FLUIDCHANNEL.DIRECT_STEP_LENGTH(A1:E1, 2, 0.03, 0.001, 1, 9.81, A3:B3, 10)
```

```text
-533.502708134
```

- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `FLUIDCHANNEL.STANDARD_STEP_DEPTH`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `=FLUIDCHANNEL.STANDARD_STEP_DEPTH(section, Q, n, slope, k, g, depth, dx)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | range of 5 cells (numbers) | none | The shape of the channel. | Order: width, bottom_width, side_slope, diameter, kind. kind is 0, 1, 2 or 3. as for `flow_area` |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | number (cell or value) | s/m^(1/3) in SI | Manning roughness. | Manning roughness, above 0 |
| `slope` | number (cell or value) | none | Bed slope. | bed slope, any finite number |
| `k` | number (cell or value) | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |
| `depth` | number (cell or value) | L | Water depth above the lowest point of the section. | known depth, above 0 |
| `dx` | number (cell or value) | L | Distance to the next section; positive upstream, negative downstream. | distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow |

- **Result:** The depth at the new place, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A1:E1 = 3, 0, 0, 0, 0
=FLUIDCHANNEL.STANDARD_STEP_DEPTH(A1:E1, 2, 0.03, 0.001, 1, 9.81, 1, 10)
```

```text
0.997829678282
```

- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(width, head, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | number (cell or value) | L | Width of the weir. | length, above 0 |
| `head` | number (cell or value) | L | Height of the water above the weir top. | length, 0 or more |
| `cd` | number (cell or value) | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The discharge, in volume each unit of time. One number in a cell, in L³/T.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(2, 0.5, 0.62, 9.81)
```

```text
1.2945980071
```

- **Method:** The library uses the weir equation with the head to the power 3/2.

### `FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `=FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE(angle, head, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | number (cell or value) | radian | Full angle of the V notch. | the full angle of the notch, in radians, above 0 and below pi |
| `head` | number (cell or value) | L | Height of the water above the weir top. | length, 0 or more |
| `cd` | number (cell or value) | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The discharge, in volume each unit of time. One number in a cell, in L³/T.
- **Errors:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
=FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE(1.5708, 0.5, 0.62, 9.81)
```

```text
0.258920552488
```

- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `=FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE(width, head, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | number (cell or value) | L | Width of the weir. | length, above 0 |
| `head` | number (cell or value) | L | Height of the water above the weir top. | length, 0 or more |
| `cd` | number (cell or value) | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The discharge, in volume each unit of time. One number in a cell, in L³/T.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
=FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE(2, 0.5, 0.62, 9.81)
```

```text
0.747436507894
```

- **Method:** The library uses the equation for critical flow over the weir crest.

### `FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `=FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD(width, Q, cd, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | number (cell or value) | L | Width of the weir. | length, above 0 |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `cd` | number (cell or value) | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The head, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
=FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD(2, 1.2, 0.62, 9.81)
```

```text
0.47533618795
```

- **Method:** The library turns the rectangular weir equation around.

### `FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `=FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS(culvert, Q, k, g)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | range of 7 cells (numbers) | none | The culvert. | Order: diameter, span, rise, length, n, entrance_loss, barrel. barrel is 0 or 1. |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `k` | number (cell or value) | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |

- **Result:** The head loss, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A2:G2 = 1, 0, 0, 20, 0.012, 0.5, 0
=FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS(A2:G2, 1.5, 1, 9.81)
```

```text
0.345568110296
```

- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

### `FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `=FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER(culvert, Q, k, g, outlet_depth, slope)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | range of 7 cells (numbers) | none | The culvert. | Order: diameter, span, rise, length, n, entrance_loss, barrel. barrel is 0 or 1. |
| `Q` | number (cell or value) | L³/T | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `k` | number (cell or value) | none | Unit factor: 1 for SI, 1.486 for US customary units. | unit factor, above 0 |
| `g` | number (cell or value) | L/T² | Gravity. | gravity, above 0 |
| `outlet_depth` | number (cell or value) | L | Water depth at the culvert outlet. | water depth above the outlet floor, length, 0 or more |
| `slope` | number (cell or value) | none | Bed slope. | barrel slope, any finite number |

- **Result:** The headwater level, in length units. One number in a cell, in L.
- **Errors:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative. The cell shows `#NUM!` for an invalid input or when no finite result exists. It shows `#VALUE!` for an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers. Correct the argument that is wrong (see [Errors](#errors)).
- **Example:**

```text
A2:G2 = 1, 0, 0, 20, 0.012, 0.5, 0
=FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER(A2:G2, 1.5, 1, 9.81, 0.6, 0.001)
```

```text
0.925568110296
```

- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `FLUIDCHANNEL.CULVERT_FULL_FLOW_DISCHARGE`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `=FLUIDCHANNEL.CULVERT_FULL_FLOW_DISCHARGE(culvert, loss, k, g)`
- **Inputs:** `culvert` (a `Culvert` value); `loss` (head loss, length, 0 or more); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.
- **Method:** The library turns the full flow loss equation around.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** with `culvert: 1.2, 0, 0, 20, 0.013, 0.5, 0` the cell `=FLUIDCHANNEL.CULVERT_FULL_FLOW_DISCHARGE(culvert, 0.3, 1, 9.81)` shows 2.0282.

### `FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_DISCHARGE`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `=FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_DISCHARGE(culvert, headwater, k, g, outlet_depth, slope)`
- **Inputs:** `culvert` (a `Culvert` value); `headwater` (water level above the inlet floor, length, any finite number); `k` (unit factor, above 0); `g` (gravity, above 0); `outlet_depth` (length, 0 or more); `slope` (barrel slope, any finite number).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.
- **Method:** The library finds the available head and turns the loss equation around.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** with `culvert: 1.2, 0, 0, 20, 0.013, 0.5, 0` the cell `=FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_DISCHARGE(culvert, 1.5, 1, 9.81, 0.4, 0.001)` shows 3.9189.

### `FLUIDCHANNEL.MINIMUM_SPECIFIC_ENERGY`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `=FLUIDCHANNEL.MINIMUM_SPECIFIC_ENERGY(section, Q, g)`
- **Inputs:** `section` (as for `flow_area`); `discharge` (volume per time, above 0); `g` (gravity, above 0).
- **Result:** The minimum specific energy, in length units.
- **It fails when:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.
- **Method:** The library finds the critical depth and gives the energy there.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** with `section: 3, 0, 0, 0, 0` the cell `=FLUIDCHANNEL.MINIMUM_SPECIFIC_ENERGY(section, 2, 9.81)` shows 0.534738.

### `FLUIDCHANNEL.STANDARD_STEP_PROFILE`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `=FLUIDCHANNEL.STANDARD_STEP_PROFILE(section, reach, depth, stations)`
- **Inputs:** `section` (as for `flow_area`, five cells); `reach` (discharge, n, slope, k, g, five cells as for `STANDARD_STEP_DEPTH`); `depth` (the depth at the first station); `stations` (a range of one column with 1 to 256 numbers, in order).
- **Result:** A column of depths, one for each station. The cells spill down from the formula cell.
- **It fails when:** An input is not finite, a station is not a number, the range is empty or has more than 256 cells, or the C library gives an error for the step.
- **Method:** The library runs the standard step method for each station.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.

### `FLUIDCHANNEL.ENERGY_DISCHARGE`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `=FLUIDCHANNEL.ENERGY_DISCHARGE(section, depth, energy, g)`
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `energy` (length, above 0, and not below the depth); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** with `section: 3, 0, 0, 0, 0` the cell `=FLUIDCHANNEL.ENERGY_DISCHARGE(section, 1, 2, 9.81)` shows 13.2883.

### `FLUIDCHANNEL.MAX_DISCHARGE_AT_ENERGY`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `=FLUIDCHANNEL.MAX_DISCHARGE_AT_ENERGY(section, energy, g)`
- **Inputs:** `section` (as for `flow_area`); `energy` (length, above 0); `g` (gravity, above 0).
- **Result:** The largest discharge, in volume each unit of time.
- **It fails when:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.
- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** with `section: 3, 0, 0, 0, 0` the cell `=FLUIDCHANNEL.MAX_DISCHARGE_AT_ENERGY(section, 2, 9.81)` shows 14.4665.

### `FLUIDCHANNEL.PROFILE_CLASS`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `=FLUIDCHANNEL.PROFILE_CLASS(section, depth, Q, n, slope, k, g)`
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `n` (Manning roughness, above 0); `slope` (bed slope, any finite number, negative for an adverse bed); `k` (unit factor, above 0); `g` (gravity, above 0).
- **Result:** A number from 1 to 12 for one of the 12 classes (the class names are in the list): M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.
- **Method:** The library compares the depth with the normal depth and the critical depth.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** with `section: 3, 0, 0, 0, 0` the cell `=FLUIDCHANNEL.PROFILE_CLASS(section, 1.2, 5, 0.013, 0.001, 1, 9.81)` shows 1 (the class code of the C library).

### `FLUIDCHANNEL.MANNING_ROUGHNESS`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `=FLUIDCHANNEL.MANNING_ROUGHNESS(section, depth, Q, slope, k)`
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0); `k` (unit factor, above 0).
- **Result:** The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.
- **Method:** The library turns the Manning equation around to give `n`.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** with `section: 3, 0, 0, 0, 0` the cell `=FLUIDCHANNEL.MANNING_ROUGHNESS(section, 1, 2, 0.001, 1)` shows 0.0337437.

### `FLUIDCHANNEL.CHEZY_COEFFICIENT`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `=FLUIDCHANNEL.CHEZY_COEFFICIENT(section, depth, Q, slope)`
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `discharge` (volume per time, above 0); `slope` (no unit, above 0).
- **Result:** The Chezy coefficient, in square root of length per time.
- **It fails when:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.
- **Method:** The library turns the Chezy equation around to give the coefficient.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** with `section: 3, 0, 0, 0, 0` the cell `=FLUIDCHANNEL.CHEZY_COEFFICIENT(section, 1, 2, 0.001)` shows 27.2166.

### `FLUIDCHANNEL.MEAN_BOUNDARY_SHEAR_STRESS`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `=FLUIDCHANNEL.MEAN_BOUNDARY_SHEAR_STRESS(section, depth, slope, density, g)`
- **Inputs:** `section` (as for `flow_area`); `depth` (length, above 0); `slope` (no unit, 0 or more); `density` (mass of water for each unit of volume, above 0); `g` (gravity, above 0).
- **Result:** The shear stress, in force for each unit of area.
- **It fails when:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.
- **Method:** The library multiplies density, gravity, hydraulic radius and slope.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** with `section: 3, 0, 0, 0, 0` the cell `=FLUIDCHANNEL.MEAN_BOUNDARY_SHEAR_STRESS(section, 1, 0.001, 1000, 9.81)` shows 5.886.

### `FLUIDCHANNEL.TRAPEZOIDAL_WEIR_DISCHARGE`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `=FLUIDCHANNEL.TRAPEZOIDAL_WEIR_DISCHARGE(width, side_slope, head, cd, g)`
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (horizontal over vertical, 0 or more); `head` (length, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The discharge, in volume each unit of time.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.
- **Method:** The library adds the flow of the rectangle and of the two side triangles.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** the cell `=FLUIDCHANNEL.TRAPEZOIDAL_WEIR_DISCHARGE(2, 1, 0.5, 0.62, 9.81)` shows 1.55352.

### `FLUIDCHANNEL.TRAPEZOIDAL_WEIR_HEAD`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `=FLUIDCHANNEL.TRAPEZOIDAL_WEIR_HEAD(width, side_slope, Q, cd, g)`
- **Inputs:** `width` (bottom width, length, above 0); `side_slope` (0 or more); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.
- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** the cell `=FLUIDCHANNEL.TRAPEZOIDAL_WEIR_HEAD(2, 1, 1, 0.62, 9.81)` shows 0.382793.

### `FLUIDCHANNEL.V_NOTCH_WEIR_HEAD`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `=FLUIDCHANNEL.V_NOTCH_WEIR_HEAD(angle, Q, cd, g)`
- **Inputs:** `angle` (in radians, above 0 and below pi); `discharge` (volume per time, 0 or more); `cd` (weir coefficient, above 0); `g` (gravity, above 0).
- **Result:** The head, in length units.
- **It fails when:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.
- **Method:** The library turns the V-notch equation around.
- **Errors in the cell:** a bad input gives `#NUM!`; a cell that is not a number gives `#VALUE!`.
- **Example:** the cell `=FLUIDCHANNEL.V_NOTCH_WEIR_HEAD(1.5707963267948966, 0.5, 0.6, 9.81)` shows 0.659156.

## Errors

- `#NUM!` means an invalid number or no finite hydraulic result (`invalid_input` or `no_value` in the C library). Examples: a negative depth, an unknown `kind`, a section range that is not valid, a step count that is not a whole number, a discharge that a circle cannot carry.
- `#VALUE!` means any other C error: an out-of-range request, a search that does not converge, or a range that Excel cannot read as numbers.
- Excel can reject a scalar argument before the function runs.
- The add-in returns only the Excel error. It gives no field name or reason. Use the C library when you need them.

## Number types

- Every number argument is a number in a cell or a typed value. Text, empty cells and booleans in a range are not numbers and give an error.
- The add-in uses double precision (`f64`) only. It has no single-precision form.
- `steps` must be a whole number from 1 to 4294967295. `kind` and `barrel` must be whole numbers.
- The result is one number.

## Accuracy

The add-in calls the C library, which calls the Rust core. The project tests replayed every test row of the 27 functions through the add-in and compared the results and the error codes with the results of the Rust core. The tests did not run in desktop Excel. They ran the add-in file under Wine. The results are the same as the Rust results on the test inputs. Single-precision rows are not run, because the add-in uses `f64`. The page examples print 12 significant digits. Excel shows the digits that the cell format allows.

## Release notes

### 0.1.1 (2026-12-08)

- The Excel XLL add-in is in this repository. It is in no package registry. Build it from a checkout.

### 0.1.0 (2026-12-08)

- The first release of the Rust core, which the add-in calls.

The full list of releases is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).


## Technical notes

### Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not published. The add-in is never code-signed (owner decision D55). The owner builds and distributes it. Calculations use the f64 C library over the Rust core. Each C function takes the f64 inputs followed by `out, detail`; see [the C API](https://github.com/ricemath/ricemath-fluid-channel/blob/main/c-api.md).

### Build

Run from the repository root with mingw-w64, the Rust
`x86_64-pc-windows-gnu` target and wine installed. The full gate also requires
the other language toolchains it checks. Run the declared project gate:

```sh
nice -n 10 tools/gate.sh
```

The last line of a successful run is `GATE GREEN`. The XLL steps build the C
static library offline with Cargo `--locked -j 2 --release`, cross-compile the
XLL and harness, run static analysis, generate fixture results, and run the
harness. The add-in output is `target/xll/ricemath_fluidchannel.xll`.
The Windows C library is built with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-fluid-channel-capi
```

The gate asks `cargo rustc -- --print native-static-libs` for the target's
native link dependencies, then links `excel-xll/src/xll.c` with the static
library using `x86_64-w64-mingw32-gcc -static-libgcc -shared`.
There is no signing step or certificate placeholder in the build.

### The declarations

[excel-xll/src/xll_abi.h](https://github.com/ricemath/ricemath-fluid-channel/blob/main/excel-xll/src/xll_abi.h) contains our own small
Excel C API declarations, written from interoperability facts in the public
reference recorded in [PROVENANCE.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/PROVENANCE.md). No Microsoft SDK file
is in the tree or fetched by the build, and no SDK text or code was copied.
The declarations are repository code under **MIT OR Apache-2.0**; this does
not relicense Microsoft's reference documentation.

Compile-time size checks pin 64-bit pointers, the 32-byte `XLOPER12` size and
the type field at byte offset 24. The harness supplies the Excel callback and
checks registration names, types, help text and released Excel allocations.
These layout and harness checks do not replace a test in desktop Excel.

### Lint and tests

The gate uses GCC C11 with `-O2 -Wall -Wextra -Wpedantic -Werror`, plus:

```text
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

It runs clang-tidy with `excel-xll/.clang-tidy`, the Windows target and MinGW
headers, and cppcheck with `--platform=win64`, C11 and
`--enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr`.
An exception must be local, explain its reason and use
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
The document tests are included from the harness so the fixed gate build links
and analyzes them without a separate build step.

The harness runs under wine with prefix `target/xll/wine`, debug output disabled,
and the DLL overrides `mscoree,mshtml=`. From the repository root, after building
and generating `target/xll/fixture_results.tsv`, its command is:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_fluidchannel.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The replay checks every fixture row for the 27 registered f64 functions,
including errors, against the generated results and C calls. Other API functions
are unregistered and reported as skipped; f32 rows are skipped because this XLL
uses f64. The harness checks invalid structured inputs and integer step bounds.
[excel-xll/tests/docs.c](https://github.com/ricemath/ricemath-fluid-channel/blob/main/excel-xll/tests/docs.c) also requires each registered
Excel id exactly once in the function table and compares the following example
block line by line, printing the first differing line on failure. A missing
file, marker, text fence or incomplete example fails the document check.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
