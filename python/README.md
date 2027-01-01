# pyrmathfluidchannel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

This package is the Python form of the library. You do not need to know Rust to use it.

## Install

```sh
pip install pyrmathfluidchannel
```

- Python: CPython 3.11 and later.
- Wheels for Linux: x86_64 and aarch64, for both manylinux and musllinux.
- Wheels for macOS: x86_64 and arm64.
- Wheels for Windows: x86-64 (amd64).
- A wheel needs no other Python package.

| Platform | Package | State |
|---|---|---|
| Linux, macOS and Windows (CPython 3.11 and later) | wheel (abi3) | on PyPI |
| Any other system that has Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | wheel for 3.14t | built by the release workflow, not on PyPI yet |

Import the package in your program with this line:

```python
import pyrmathfluidchannel as channel
```

For more data, read the [install guide](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/python-wheels.md), the [Python notes](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/python-notes.md) and the [Python document](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/python.md).

## Quick start

This program finds the discharge of a rectangular channel with Manning's equation.
Then it finds the normal depth and the critical depth for that discharge.
Use one consistent set of units. This page uses SI units: metres and seconds.

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
discharge = channel.manning_discharge(section, depth=1.0, n=0.03, slope=0.001, k=1.0)
normal = channel.normal_depth(section, discharge, n=0.03, slope=0.001, k=1.0)
critical = channel.critical_depth(section, discharge, g=9.80665)
print(f"discharge: {discharge:.4f} m^3/s")
print(f"normal depth: {normal:.4f} m")
print(f"critical depth: {critical:.4f} m")
```

Output:

```text
discharge: 2.2496 m^3/s
normal depth: 1.0000 m
critical depth: 0.3856 m
```

This program shows an error.
A depth of 0 is not allowed, so the call raises an exception.

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
try:
    channel.flow_area(section, depth=0.0)
except channel.FluidChannelError as error:
    print(type(error).__name__, error.kind_name, error.name)
    print(error.reason)
    print(error.position)
```

Output:

```text
InvalidInputError invalid_input depth
must be greater than 0
1
```

The batch functions are available in the Rust library only.
Not in this language: rectangular_weir_discharge_batch, broad_crested_weir_discharge_batch, batch_kernel.

## Functions

Each function also has a binary32 form with the suffix `_f32`.
Functions accept positional or named arguments.
The examples print results with four decimals.
The Manning unit factor `k` is 1 for SI and 1.486 for US customary units.
The V-notch angle is the full angle in radians.
Click a name to go to its section.
Not in this language: from_f64, to_f64, abs, min, max, sqrt, cbrt, powf, asin, tan, hypot, is_nan, is_finite.

- Section geometry: [`flow_area`](#flow_area), [`wetted_perimeter`](#wetted_perimeter), [`top_width`](#top_width), [`hydraulic_radius`](#hydraulic_radius), [`centroid_depth`](#centroid_depth)
- Critical flow: [`froude_number`](#froude_number), [`critical_depth`](#critical_depth), [`critical_slope`](#critical_slope)
- Uniform flow: [`manning_discharge`](#manning_discharge), [`chezy_discharge`](#chezy_discharge), [`normal_depth`](#normal_depth), [`chezy_normal_depth`](#chezy_normal_depth)
- Roughness and shear: [`manning_roughness`](#manning_roughness), [`chezy_coefficient`](#chezy_coefficient), [`mean_boundary_shear_stress`](#mean_boundary_shear_stress)
- Specific energy: [`specific_energy`](#specific_energy), [`alternate_depth`](#alternate_depth), [`minimum_specific_energy`](#minimum_specific_energy), [`energy_discharge`](#energy_discharge), [`max_discharge_at_energy`](#max_discharge_at_energy)
- Hydraulic jumps: [`specific_force`](#specific_force), [`sequent_depth`](#sequent_depth), [`jump_head_loss`](#jump_head_loss)
- Gradually varied flow: [`friction_slope`](#friction_slope), [`gvf_slope`](#gvf_slope), [`profile_class`](#profile_class)
- Water surface profiles: [`direct_step_length`](#direct_step_length), [`standard_step_depth`](#standard_step_depth), [`standard_step_profile`](#standard_step_profile)
- Weir discharge: [`rectangular_weir_discharge`](#rectangular_weir_discharge), [`v_notch_weir_discharge`](#v_notch_weir_discharge), [`broad_crested_weir_discharge`](#broad_crested_weir_discharge), [`trapezoidal_weir_discharge`](#trapezoidal_weir_discharge)
- Weir head: [`rectangular_weir_head`](#rectangular_weir_head), [`trapezoidal_weir_head`](#trapezoidal_weir_head), [`v_notch_weir_head`](#v_notch_weir_head)
- Culverts with a full barrel: [`culvert_full_flow_loss`](#culvert_full_flow_loss), [`culvert_outlet_control_headwater`](#culvert_outlet_control_headwater), [`culvert_full_flow_discharge`](#culvert_full_flow_discharge), [`culvert_outlet_control_discharge`](#culvert_outlet_control_discharge)

### `flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

- **Call:** `flow_area(section: Section, depth: float) -> float`. The function `flow_area_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** `float`. The area of the water, in length squared.
- **Errors:**
  - Cause: An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.flow_area(section=section, depth=1.0)
print(f"{result:.4f}")
```

Output:

```text
3.0000
```

- **Method:** The library uses the area formula of the shape.

**Section fields.** `Section` is a frozen dataclass. Set the fields that the `kind` needs.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `kind` | `SectionKind` | - | `RECTANGULAR` (0), `TRAPEZOIDAL` (1), `TRIANGULAR` (2) or `CIRCULAR` (3). |
| `width` | `float` | m | Width of a rectangle. |
| `bottom_width` | `float` | m | Bottom width of a trapezoid. |
| `side_slope` | `float` | none | Horizontal distance per vertical distance. Trapezoid and triangle. |
| `diameter` | `float` | m | Diameter of a circle. |

### `wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

- **Call:** `wetted_perimeter(section: Section, depth: float) -> float`. The function `wetted_perimeter_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** `float`. The length of the wet wall, in length units.
- **Errors:**
  - Cause: An input is not finite, a size is out of range, or the depth is out of range.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.wetted_perimeter(section=section, depth=1.0)
print(f"{result:.4f}")
```

Output:

```text
5.0000
```

- **Method:** The library uses the perimeter formula of the shape.

### `top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

- **Call:** `top_width(section: Section, depth: float) -> float`. The function `top_width_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** `float`. The width of the surface, in length units.
- **Errors:**
  - Cause: An input is not finite, a size is out of range, or the depth is out of range.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.top_width(section=section, depth=1.0)
print(f"{result:.4f}")
```

Output:

```text
3.0000
```

- **Method:** The library uses the surface width formula of the shape.

### `hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

- **Call:** `hydraulic_radius(section: Section, depth: float) -> float`. The function `hydraulic_radius_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** `float`. The hydraulic radius, in length units.
- **Errors:**
  - Cause: An input is not finite, a size is out of range, or the depth is out of range.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.hydraulic_radius(section=section, depth=1.0)
print(f"{result:.4f}")
```

Output:

```text
0.6000
```

- **Method:** The library divides the flow area by the wetted perimeter.

### `centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

- **Call:** `centroid_depth(section: Section, depth: float) -> float`. The function `centroid_depth_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0; for a circle at most the diameter |

- **Result:** `float`. The depth of the centre of the water area below the surface, in length units.
- **Errors:**
  - Cause: An input is not finite, a size is out of range, or the depth is out of range.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.centroid_depth(section=section, depth=1.0)
print(f"{result:.4f}")
```

Output:

```text
0.5000
```

- **Method:** The library uses the centroid formula of the shape.

### `froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

- **Call:** `froude_number(section: Section, depth: float, discharge: float, g: float) -> float`. The function `froude_number_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume each unit of time, 0 or more |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The Froude number, a number without unit.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.froude_number(section=section, depth=1.0, discharge=2.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.2129
```

- **Method:** The library divides the speed of the water by the speed of a small wave.

### `critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

- **Call:** `critical_depth(section: Section, discharge: float, g: float) -> float`. The function `critical_depth_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume each unit of time, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The critical depth, in length units.
- **Errors:**
  - Cause: An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.critical_depth(section=section, discharge=2.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.3565
```

- **Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

- **Call:** `manning_discharge(section: Section, depth: float, n: float, slope: float, k: float) -> float`. The function `manning_discharge_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `n` | `float` | s/m^(1/3) | Manning roughness. | Manning roughness, above 0 |
| `slope` | `float` | none | Bed slope. | bed slope, 0 or more |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0; 1 for SI |

- **Result:** `float`. The discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.manning_discharge(section=section, depth=1.0, n=0.03, slope=0.001, k=1.0)
print(f"{result:.4f}")
```

Output:

```text
2.2496
```

- **Method:** The library uses the Manning equation.

### `chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

- **Call:** `chezy_discharge(section: Section, depth: float, c: float, slope: float) -> float`. The function `chezy_discharge_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `c` | `float` | m^(1/2)/s | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `float` | none | Bed slope. | bed slope, 0 or more |

- **Result:** `float`. The discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.chezy_discharge(section=section, depth=1.0, c=40.0, slope=0.001)
print(f"{result:.4f}")
```

Output:

```text
2.9394
```

- **Method:** The library uses the Chezy equation.

### `critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

- **Call:** `critical_slope(section: Section, discharge: float, n: float, k: float, g: float) -> float`. The function `critical_slope_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | `float` | s/m^(1/3) | Manning roughness. | Manning roughness, above 0 |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The critical slope, a number without unit.
- **Errors:**
  - Cause: An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.critical_slope(section=section, discharge=2.0, n=0.03, k=1.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.0165
```

- **Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `manning_roughness(section: Section, depth: float, discharge: float, slope: float, k: float) -> float`. The function `manning_roughness_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `slope` | `float` | none | Bed slope. | no unit, above 0 |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** `float`. The Manning roughness `n`, in s/m^(1/3) with SI inputs.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.manning_roughness(section=section, depth=1.0, discharge=2.0, slope=0.001, k=1.0)
print(f"{result:.4f}")
```

Output:

```text
0.0337
```

- **Method:** The library turns the Manning equation around to give `n`.

### `chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

- **Call:** `chezy_coefficient(section: Section, depth: float, discharge: float, slope: float) -> float`. The function `chezy_coefficient_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `slope` | `float` | none | Bed slope. | no unit, above 0 |

- **Result:** `float`. The Chezy coefficient, in square root of length per time.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.chezy_coefficient(section=section, depth=1.0, discharge=2.0, slope=0.001)
print(f"{result:.4f}")
```

Output:

```text
27.2166
```

- **Method:** The library turns the Chezy equation around to give the coefficient.

### `mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

- **Call:** `mean_boundary_shear_stress(section: Section, depth: float, slope: float, density: float, g: float) -> float`. The function `mean_boundary_shear_stress_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `slope` | `float` | none | Bed slope. | no unit, 0 or more |
| `density` | `float` | kg/m³ | Density of the water. | mass of water for each unit of volume, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The shear stress, in force for each unit of area.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.mean_boundary_shear_stress(
    section=section, depth=1.0, slope=0.001, density=1000.0, g=9.80665
)
print(f"{result:.4f}")
```

Output:

```text
5.8840
```

- **Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

- **Call:** `normal_depth(section: Section, discharge: float, n: float, slope: float, k: float) -> float`. The function `normal_depth_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | `float` | s/m^(1/3) | Manning roughness. | Manning roughness, above 0 |
| `slope` | `float` | none | Bed slope. | no unit, above 0 |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** `float`. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:**
  - Cause: An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.normal_depth(section=section, discharge=2.0, n=0.03, slope=0.001, k=1.0)
print(f"{result:.4f}")
```

Output:

```text
0.9198
```

- **Method:** The library solves the Manning equation for the depth with a bracketing search.

### `chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

- **Call:** `chezy_normal_depth(section: Section, discharge: float, c: float, slope: float) -> float`. The function `chezy_normal_depth_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `c` | `float` | m^(1/2)/s | Chezy coefficient. | Chezy coefficient, square root of length per time, above 0 |
| `slope` | `float` | none | Bed slope. | no unit, above 0 |

- **Result:** `float`. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.
- **Errors:**
  - Cause: An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.chezy_normal_depth(section=section, discharge=2.0, c=40.0, slope=0.001)
print(f"{result:.4f}")
```

Output:

```text
0.7465
```

- **Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

- **Call:** `specific_energy(section: Section, depth: float, discharge: float, g: float) -> float`. The function `specific_energy_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The specific energy, in length units.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.specific_energy(section=section, depth=1.0, discharge=2.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
1.0227
```

- **Method:** The library adds the depth and the speed head.

### `alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

- **Call:** `alternate_depth(section: Section, depth: float, discharge: float, g: float) -> float`. The function `alternate_depth_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The alternate depth, in length units.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.alternate_depth(section=section, depth=1.0, discharge=2.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.1623
```

- **Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

- **Call:** `minimum_specific_energy(section: Section, discharge: float, g: float) -> float`. The function `minimum_specific_energy_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The minimum specific energy, in length units.
- **Errors:**
  - Cause: An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.minimum_specific_energy(section=section, discharge=2.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.5348
```

- **Method:** The library finds the critical depth and gives the energy there.

### `energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

- **Call:** `energy_discharge(section: Section, depth: float, energy: float, g: float) -> float`. The function `energy_discharge_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `energy` | `float` | m | Specific energy of the water. | length, above 0, and not below the depth |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.energy_discharge(section=section, depth=0.5, energy=1.5, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
6.6430
```

- **Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

- **Call:** `max_discharge_at_energy(section: Section, energy: float, g: float) -> float`. The function `max_discharge_at_energy_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `energy` | `float` | m | Specific energy of the water. | length, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The largest discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.max_discharge_at_energy(section=section, energy=1.5, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
9.3947
```

- **Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

- **Call:** `specific_force(section: Section, depth: float, discharge: float, g: float) -> float`. The function `specific_force_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The specific force, in length cubed.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.specific_force(section=section, depth=1.0, discharge=2.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
1.6360
```

- **Method:** The library adds the momentum term and the pressure term.

### `sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

- **Call:** `sequent_depth(section: Section, depth: float, discharge: float, g: float) -> float`. The function `sequent_depth_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The sequent depth, in length units.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.sequent_depth(section=section, depth=0.2, discharge=2.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.5806
```

- **Method:** The library finds the other depth that has the same specific force.

### `jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

- **Call:** `jump_head_loss(section: Section, depth: float, discharge: float, g: float) -> float`. The function `jump_head_loss_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The energy loss, in length units.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.jump_head_loss(section=section, depth=0.2, discharge=2.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.1187
```

- **Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

- **Call:** `friction_slope(section: Section, depth: float, discharge: float, n: float, k: float) -> float`. The function `friction_slope_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `n` | `float` | s/m^(1/3) | Manning roughness. | Manning roughness, above 0 |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |

- **Result:** `float`. The friction slope, a number without unit.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.friction_slope(section=section, depth=1.0, discharge=2.0, n=0.03, k=1.0)
print(f"{result:.4f}")
```

Output:

```text
0.0008
```

- **Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

- **Call:** `gvf_slope(section: Section, depth: float, discharge: float, n: float, slope: float, k: float, g: float) -> float`. The function `gvf_slope_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `n` | `float` | s/m^(1/3) | Manning roughness. | Manning roughness, above 0 |
| `slope` | `float` | none | Bed slope. | bed slope, any finite number |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The change of depth for each unit of length, a number without unit.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.gvf_slope(
    section=section, depth=1.0, discharge=2.0, n=0.03, slope=0.001, k=1.0, g=9.80665
)
print(f"{result:.4f}")
```

Output:

```text
0.0002
```

- **Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

- **Call:** `direct_step_length(section: Section, discharge: float, n: float, slope: float, k: float, g: float, depths: tuple[float, float], steps: int) -> float`. The function `direct_step_length_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | `float` | s/m^(1/3) | Manning roughness. | Manning roughness, above 0 |
| `slope` | `float` | none | Bed slope. | bed slope, any finite number |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |
| `depths` | `tuple[float, float]` | m | The two depths: start and end of the profile. | the start depth and the end depth, each above 0 |
| `steps` | `int` | count | Number of steps between the two depths. | number of equal depth steps, an integer from 1 to 4294967295; no unit |

- **Result:** `float`. The distance along the channel, in length units.
- **Errors:**
  - Cause: An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.direct_step_length(
    section=section,
    discharge=2.0,
    n=0.03,
    slope=0.001,
    k=1.0,
    g=9.80665,
    depths=(0.8, 0.6),
    steps=4,
)
print(f"{result:.4f}")
```

Output:

```text
163.8873
```

- **Method:** The library adds up the length of each equal depth step with the direct step method.

### `profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

- **Call:** `profile_class(section: Section, depth: float, discharge: float, n: float, slope: float, k: float, g: float) -> float`. The function `profile_class_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `depth` | `float` | m | Water depth above the lowest point of the section. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | `float` | s/m^(1/3) | Manning roughness. | Manning roughness, above 0 |
| `slope` | `float` | none | Bed slope. | bed slope, any finite number, negative for an adverse bed |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it. The result is an index from 0 to 11. The order is M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.profile_class(
    section=section, depth=1.0, discharge=2.0, n=0.03, slope=0.001, k=1.0, g=9.80665
)
print(f"{result:.4f}")
```

Output:

```text
0.0000
```

- **Method:** The library compares the depth with the normal depth and the critical depth.

### `standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

- **Call:** `standard_step_depth(section: Section, discharge: float, n: float, slope: float, k: float, g: float, depth: float, dx: float) -> float`. The function `standard_step_depth_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, above 0 |
| `n` | `float` | s/m^(1/3) | Manning roughness. | Manning roughness, above 0 |
| `slope` | `float` | none | Bed slope. | bed slope, any finite number |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |
| `depth` | `float` | m | Water depth above the lowest point of the section. | known depth, above 0 |
| `dx` | `float` | m | Distance to the next station. | distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow |

- **Result:** `float`. The depth at the new place, in length units.
- **Errors:**
  - Cause: An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
result = channel.standard_step_depth(
    section=section, discharge=2.0, n=0.03, slope=0.001, k=1.0, g=9.80665, depth=0.8, dx=20.0
)
print(f"{result:.4f}")
```

Output:

```text
0.8101
```

- **Method:** The library solves the energy balance between the two places with a bracketing search.

### `standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

- **Call:** `standard_step_profile(section: Section, reach: Reach, depth: float, stations: Sequence[float], depths: MutableSequence[float]) -> None`. The function `standard_step_profile_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `section` | `Section` | - | The channel shape. | Fields set by `kind` (see Section fields in `flow_area`). |
| `reach` | `Reach` | - | The reach description: discharge, roughness, slope, unit factor and gravity. | See Reach fields in `standard_step_profile`. |
| `depth` | `float` | m | Water depth above the lowest point of the section. | start depth, above 0 |
| `stations` | `Sequence[float]` | m | Distances from the start of the reach to each station. | distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow |
| `depths` | `MutableSequence[float]` | m | The two depths: start and end of the profile. | a writable output list as long as `stations`; initial values are unused; output values use length units |

- **Result:** `None`. Nothing is returned. The function writes one depth for each station into `depths`. The function writes the depths into `depths`, a mutable sequence with one slot for each station.
- **Errors:**
  - Cause: A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
- **Example:**

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
reach = channel.Reach(discharge=2.0, n=0.03, slope=0.001, k=1.0, g=9.80665)
depths = [0.0, 0.0, 0.0]
channel.standard_step_profile(section, reach, 0.8, [20.0, 40.0, 60.0], depths)
print([f"{d:.4f}" for d in depths])
```

Output:

```text
['0.8101', '0.8191', '0.8272']
```

- **Method:** The library calls `standard_step_depth` for each station, one after the other.

**Reach fields.** `Reach` is a frozen dataclass. A reach is a length of channel with fixed shape, discharge, roughness and slope.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. |
| `n` | `float` | s/m^(1/3) | Manning roughness. |
| `slope` | `float` | none | Bed slope. |
| `k` | `float` | none | Manning unit factor: 1 for SI units. |
| `g` | `float` | m/s² | Acceleration of gravity. |

### `rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

- **Call:** `rectangular_weir_discharge(width: float, head: float, cd: float, g: float) -> float`. The function `rectangular_weir_discharge_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | m | Width of the weir or its bottom. | length, above 0 |
| `head` | `float` | m | Height of the water above the weir crest. | length, 0 or more |
| `cd` | `float` | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

result = channel.rectangular_weir_discharge(width=2.0, head=0.3, cd=0.6, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.5822
```

- **Method:** The library uses the weir equation with the head to the power 3/2.

### `v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

- **Call:** `v_notch_weir_discharge(angle: float, head: float, cd: float, g: float) -> float`. The function `v_notch_weir_discharge_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `float` | rad | Full angle of the V notch. | the full angle of the notch, in radians, above 0 and below pi |
| `head` | `float` | m | Height of the water above the weir crest. | length, 0 or more |
| `cd` | `float` | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

result = channel.v_notch_weir_discharge(angle=1.5707963267948966, head=0.3, cd=0.6, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.0699
```

- **Method:** The library uses the V-notch equation with the head to the power 5/2.

### `broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

- **Call:** `broad_crested_weir_discharge(width: float, head: float, cd: float, g: float) -> float`. The function `broad_crested_weir_discharge_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | m | Width of the weir or its bottom. | length, above 0 |
| `head` | `float` | m | Height of the water above the weir crest. | length, 0 or more |
| `cd` | `float` | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

result = channel.broad_crested_weir_discharge(width=2.0, head=0.3, cd=0.6, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.3361
```

- **Method:** The library uses the equation for critical flow over the weir crest.

### `trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

- **Call:** `trapezoidal_weir_discharge(width: float, side_slope: float, head: float, cd: float, g: float) -> float`. The function `trapezoidal_weir_discharge_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | m | Width of the weir or its bottom. | bottom width, length, above 0 |
| `side_slope` | `float` | none | Side slope: horizontal distance per vertical distance. | horizontal over vertical, 0 or more |
| `head` | `float` | m | Height of the water above the weir crest. | length, 0 or more |
| `cd` | `float` | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

result = channel.trapezoidal_weir_discharge(width=2.0, side_slope=0.5, head=0.3, cd=0.6, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.6171
```

- **Method:** The library adds the flow of the rectangle and of the two side triangles.

### `rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

- **Call:** `rectangular_weir_head(width: float, discharge: float, cd: float, g: float) -> float`. The function `rectangular_weir_head_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | m | Width of the weir or its bottom. | length, above 0 |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `cd` | `float` | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The head, in length units.
- **Errors:**
  - Cause: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

result = channel.rectangular_weir_head(width=2.0, discharge=0.5, cd=0.6, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.2711
```

- **Method:** The library turns the rectangular weir equation around.

### `v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

- **Call:** `v_notch_weir_head(angle: float, discharge: float, cd: float, g: float) -> float`. The function `v_notch_weir_head_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `float` | rad | Full angle of the V notch. | in radians, above 0 and below pi |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `cd` | `float` | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The head, in length units.
- **Errors:**
  - Cause: An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `OutOfRangeError` (also a `ValueError`): a size or depth is outside the range of the method. Give values inside the range.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

result = channel.v_notch_weir_head(angle=1.5707963267948966, discharge=0.1, cd=0.6, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.3463
```

- **Method:** The library turns the V-notch equation around.

### `trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

- **Call:** `trapezoidal_weir_head(width: float, side_slope: float, discharge: float, cd: float, g: float) -> float`. The function `trapezoidal_weir_head_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | `float` | m | Width of the weir or its bottom. | bottom width, length, above 0 |
| `side_slope` | `float` | none | Side slope: horizontal distance per vertical distance. | 0 or more |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `cd` | `float` | none | Weir coefficient. | weir coefficient, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The head, in length units.
- **Errors:**
  - Cause: An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

result = channel.trapezoidal_weir_head(width=2.0, side_slope=0.5, discharge=0.5, cd=0.6, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.2620
```

- **Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

- **Call:** `culvert_full_flow_loss(culvert: Culvert, discharge: float, k: float, g: float) -> float`. The function `culvert_full_flow_loss_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `Culvert` | - | The culvert description. | Fields set by `barrel` (see Culvert fields in `culvert_full_flow_loss`). |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The head loss, in length units.
- **Errors:**
  - Cause: An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

culvert = channel.Culvert(
    diameter=0.9, length=30.0, n=0.013, entrance_loss=0.5, barrel=channel.Barrel.CIRCULAR
)
result = channel.culvert_full_flow_loss(culvert=culvert, discharge=0.5, k=1.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
0.0701
```

- **Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

**Culvert fields.** `Culvert` is a frozen dataclass. A culvert is a pipe or box that carries water under a road.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `barrel` | `Barrel` | - | `CIRCULAR` (0) or `BOX` (1). |
| `diameter` | `float` | m | Diameter of a circular barrel. |
| `span` | `float` | m | Width of a box barrel. |
| `rise` | `float` | m | Height of a box barrel. |
| `length` | `float` | m | Length of the barrel. 0 or more. |
| `n` | `float` | s/m^(1/3) | Manning roughness. Above 0. |
| `entrance_loss` | `float` | none | Entrance loss coefficient. 0 or more. |

### `culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

- **Call:** `culvert_outlet_control_headwater(culvert: Culvert, discharge: float, k: float, g: float, outlet_depth: float, slope: float) -> float`. The function `culvert_outlet_control_headwater_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `Culvert` | - | The culvert description. | Fields set by `barrel` (see Culvert fields in `culvert_full_flow_loss`). |
| `discharge` | `float` | m³/s | Volume of water that passes in one unit of time. | volume per time, 0 or more |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |
| `outlet_depth` | `float` | m | Water depth above the outlet floor. | water depth above the outlet floor, length, 0 or more |
| `slope` | `float` | none | Bed slope. | barrel slope, any finite number |

- **Result:** `float`. The headwater level, in length units.
- **Errors:**
  - Cause: An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

culvert = channel.Culvert(
    diameter=0.9, length=30.0, n=0.013, entrance_loss=0.5, barrel=channel.Barrel.CIRCULAR
)
result = channel.culvert_outlet_control_headwater(
    culvert=culvert, discharge=0.5, k=1.0, g=9.80665, outlet_depth=0.5, slope=0.01
)
print(f"{result:.4f}")
```

Output:

```text
0.2701
```

- **Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

- **Call:** `culvert_full_flow_discharge(culvert: Culvert, loss: float, k: float, g: float) -> float`. The function `culvert_full_flow_discharge_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `Culvert` | - | The culvert description. | Fields set by `barrel` (see Culvert fields in `culvert_full_flow_loss`). |
| `loss` | `float` | m | Head loss through the barrel. | head loss, length, 0 or more |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |

- **Result:** `float`. The discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

culvert = channel.Culvert(
    diameter=0.9, length=30.0, n=0.013, entrance_loss=0.5, barrel=channel.Barrel.CIRCULAR
)
result = channel.culvert_full_flow_discharge(culvert=culvert, loss=0.8, k=1.0, g=9.80665)
print(f"{result:.4f}")
```

Output:

```text
1.6888
```

- **Method:** The library turns the full flow loss equation around.

### `culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

- **Call:** `culvert_outlet_control_discharge(culvert: Culvert, headwater: float, k: float, g: float, outlet_depth: float, slope: float) -> float`. The function `culvert_outlet_control_discharge_f32` takes the same arguments and uses binary32 numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `culvert` | `Culvert` | - | The culvert description. | Fields set by `barrel` (see Culvert fields in `culvert_full_flow_loss`). |
| `headwater` | `float` | m | Water level above the inlet floor. | water level above the inlet floor, length, any finite number |
| `k` | `float` | none | Manning unit factor: 1 for SI units, 1.486 for US customary units. | unit factor, above 0 |
| `g` | `float` | m/s² | Acceleration of gravity. | gravity, above 0 |
| `outlet_depth` | `float` | m | Water depth above the outlet floor. | length, 0 or more |
| `slope` | `float` | none | Bed slope. | barrel slope, any finite number |

- **Result:** `float`. The discharge, in volume each unit of time.
- **Errors:**
  - Cause: An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is not allowed. Correct the input as the Inputs table says.
  - `NoValueError` (also an `ArithmeticError`): the result is not finite. Change the inputs so that a finite result exists.
- **Example:**

```python
import pyrmathfluidchannel as channel

culvert = channel.Culvert(
    diameter=0.9, length=30.0, n=0.013, entrance_loss=0.5, barrel=channel.Barrel.CIRCULAR
)
result = channel.culvert_outlet_control_discharge(
    culvert=culvert, headwater=1.5, k=1.0, g=9.80665, outlet_depth=0.5, slope=0.01
)
print(f"{result:.4f}")
```

Output:

```text
2.1528
```

- **Method:** The library finds the available head and turns the loss equation around.

## Errors

A failed calculation raises an exception.
Catch `FluidChannelError` to catch all calculation failures, or catch one of its subclasses:

- `InvalidInputError` (also a `ValueError`): an input is invalid. Correct the input.
- `OutOfRangeError` (also a `ValueError`): the inputs are outside the range of the method.
- `NoValueError` (also an `ArithmeticError`): there is no finite result.
- `NoConvergenceError` (also an `ArithmeticError`): a solver does not converge.
- `NullPointerError` (also a `ValueError`): the core receives a null pointer.
- `PanicError` (also an `ArithmeticError`): the core stops unexpectedly.
- `UnknownError`: the error kind is unknown.

An exception has these attributes:

- `kind_name`: the kind of the error, as text.
- `name`: the name of the input that failed.
- `reason`: the cause, as text.
- `position`: the position of the argument that failed (the first is 0), or `None`.
- `status` and `kind`: the numbers of the error.
- `expected`, `found`, `index`, `expected_value` and `found_value`: extra data, or `None`.

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
try:
    channel.flow_area(section, depth=0.0)
except channel.FluidChannelError as error:
    print(type(error).__name__, error.kind_name, error.name)
    print(error.reason)
    print(error.position)
```

Output:

```text
InvalidInputError invalid_input depth
must be greater than 0
1
```

`LibraryNotFoundError` (an `OSError`) means that the package cannot load its library at import.
It is not a subclass of `FluidChannelError`.
An argument of the wrong Python type can raise `TypeError`.

## Number types

A plain function selects its number form from its real inputs, including the active fields
of a section, reach or culvert. Python `float` inputs use binary64 with the same result bits.
All `numpy.float32` inputs select binary32; the package never imports numpy itself.
The existing `_f32` names also select binary32 and return a Python `float`.
A finite input above the binary32 range raises `OverflowError`.

An `int` or `fractions.Fraction` selects the ratio form when every real input is exact.
Rounded ratio forms return a `float`; exact forms in the sediment module return a `Fraction`.
If a `float` is mixed with an exact input, the binary64 form runs after checking each integer.
An integer that binary64 cannot represent exactly raises `ValueError`, including `2**53 + 1`.
The ratio ABI accepts signed 64-bit numerators and positive signed 64-bit denominators;
larger parts raise `OverflowError`. A zero denominator raises `ZeroDivisionError` when the
`Fraction` is constructed. `bool` is refused with `TypeError`.

```python
from fractions import Fraction
import pyrmathfluidchannel as channel

print(channel.flow_area(channel.Section(width=3.0), 2.0))
print(channel.flow_area(channel.Section(width=3), 2))
print(channel.flow_area(channel.Section(width=Fraction(3)), Fraction(1, 2)))
print(channel.flow_area_f32(channel.Section(width=3.0), 0.5))
```

```text
6.0
6.0
1.5
1.5
```

With numpy already imported, `channel.flow_area(channel.Section(width=numpy.float32(3)),
numpy.float32(0.5))` returns `1.5`. For an exact result,
`from pyrmathfluidchannel import _expansion` followed by
`_expansion.shields_parameter(1, 2, 1, 1, 1)` returns `Fraction(1, 1)`.
These expansion functions retain their current module location.

`profile_class` returns an index from 0 to 11 as a `float`.
`standard_step_profile` has only float and float32 forms: its present binding writes a mutable
output sequence, and the shared list provides no ratio or integer form for that output buffer.
`direct_step_length` carries its two-element depth list through the existing scalar C arguments.
No allocation by the core library is needed for records or these inputs.
`rectangular_weir_discharge_batch` and `broad_crested_weir_discharge_batch` have no Python forms:
the present binding has no batch buffer interface. Step counts remain unsigned 32-bit integers.

### Uncertain numbers

Pass a number with a standard deviation in place of any scalar argument. The number type
is yours. It needs numeric `nominal` and `std_dev` attributes and the operators `+`, `-` and `*`.
The package does not import a number package.

```python
section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
plain = channel.flow_area(section, 0.5)  # 1.5, a float
measured = channel.flow_area(section, Depth(0.5, 0.01))  # Depth is your number type
```

Each result is `value + sum(g[i] * (x[i] - x[i].nominal))`, built with your operators, so your
type carries the correlations between calls. If your type has a `covariance(other)` method, the
call passes the correlations of the inputs to the C library. An input that is the same object
twice has correlation 1. The `nominal` of the result has the bits of the plain call.

- A bad `std_dev` (negative, infinite or NaN) raises `InvalidInputError` that names `std_dev`.
- A failed call raises the usual `FluidChannelError` subclass that names the input.
- An input at a limit gives a `NearLimitWarning` (a `UserWarning`) that names the input.
- An uncertain number in a list for `standard_step_profile` or `direct_step_length` raises `TypeError`.
- A function with no uncertain call raises `TypeError` when given an uncertain number.

Plain calls do not change: their signatures, errors, return types and result bits stay the same.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/validation-report.json) records each function of the Rust core that has reference rows, with the number of rows for each function and number type.
The rows compare the values with mpmath at 100 digits.
Tests replay the same rows through Python and require the same result bits as Rust.
These checks apply to the tested rows only, not to all inputs or to measured data.

## Release notes

The newest release is first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-08)

- The package `pyrmathfluidchannel` is on PyPI (2026-12-11). It has a native module and type hints for the functions.
- It has the same functions as 0.1.0.

### 0.1.0 (2026-12-08)

- The first release of the library, as the Rust crate `ricemath-fluid-channel`. It has the functions that this page lists.
- The functions work with binary64 numbers and with binary32 numbers (the `_f32` forms).
- You give the roughness and weir coefficients. The library has no table of values.

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
