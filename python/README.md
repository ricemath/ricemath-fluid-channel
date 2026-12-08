# pyrmathfluidchannel

This package calculates open-channel hydraulics in Python: discharge, depth, water surface profiles, hydraulic jumps, weirs and culverts.
It is for engineers and scientists who design or check channels, weirs and culverts.
It uses the Manning, Chezy, Froude and Belanger relations, and the direct step and standard step methods.
You supply the roughness and weir coefficients, because the package contains no design-code factors or coefficient tables.

## Install

```sh
pip install pyrmathfluidchannel
```

- Python: CPython 3.11 and later.
- Wheels for Linux: x86_64 and aarch64, for both manylinux and musllinux.
- Wheels for macOS: x86_64 and arm64.
- Wheels for Windows: x86-64 (amd64).

A wheel has no runtime dependency on other Python packages.
For more data, read the [install guide](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/python-notes.md).

## Example

This example calculates the uniform discharge of a rectangular channel with Manning's equation.
Then it calculates the normal depth and the critical depth for that discharge.

```python
import pyrmathfluidchannel as channel

# SI units: width and depth in m, discharge in m^3/s, g in m/s^2.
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

## What you can calculate

Use one consistent system of units in each call.
Depth is above the invert. Side slope is horizontal/vertical.
The V-notch angle is the full angle in radians.
The Manning unit factor `k` is 1 for SI and 1.486 for US customary units.

The sections are rectangles, symmetric trapezoids, triangles and part-full circles (`Section`, `SectionKind`).
Culverts are circles or boxes (`Culvert`, `Barrel`).
Each function below also has a binary32 form with the suffix `_f32`.

- Section geometry: `flow_area`, `wetted_perimeter`, `top_width`, `hydraulic_radius`, `centroid_depth`.
- Critical flow: `froude_number`, `critical_depth`, `critical_slope`.
- Uniform flow: `manning_discharge`, `chezy_discharge`, `normal_depth`, `chezy_normal_depth`.
- Roughness and shear: `manning_roughness`, `chezy_coefficient`, `mean_boundary_shear_stress`.
- Specific energy: `specific_energy`, `alternate_depth`, `minimum_specific_energy`, `energy_discharge`, `max_discharge_at_energy`.
- Hydraulic jumps: `specific_force`, `sequent_depth`, `jump_head_loss`.
- Gradually varied flow: `friction_slope`, `gvf_slope`, `profile_class`.
- Water surface profiles: `direct_step_length`, `standard_step_depth`, `standard_step_profile` (`Reach`).
- Weir discharge: `rectangular_weir_discharge`, `v_notch_weir_discharge`, `broad_crested_weir_discharge`, `trapezoidal_weir_discharge`.
- Weir head: `rectangular_weir_head`, `trapezoidal_weir_head`, `v_notch_weir_head`.
- Culverts with a full barrel: `culvert_full_flow_loss`, `culvert_outlet_control_headwater`, `culvert_full_flow_discharge`, `culvert_outlet_control_discharge`.

The [Python document](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/python.md) gives the arguments of each function.

## Errors and number types

Functions accept positional or named arguments.
Give numbers as Python `float` or `int` values.
Each scalar function returns a Python `float` (binary64).
An `_f32` function rounds the inputs to binary32 and returns the binary32 result as a `float`.
`profile_class` returns an index from 0 to 11 as a `float`.
The index order is M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3.
`standard_step_profile` returns `None` and writes the depths into your mutable sequence.
Step counts must fit an unsigned 32-bit integer.

A failed calculation raises an exception.
Catch `FluidChannelError` to catch all calculation failures, or catch one of its subclasses:

- `InvalidInputError` (also a `ValueError`): an input is invalid.
- `OutOfRangeError` (also a `ValueError`): the inputs are outside the range of the method.
- `NoValueError` (also an `ArithmeticError`): there is no finite result.
- `NoConvergenceError` (also an `ArithmeticError`): a solver does not converge.
- `NullPointerError` (also a `ValueError`): the core receives a null pointer.
- `PanicError` (also an `ArithmeticError`): the core stops unexpectedly.
- `UnknownError`: the error kind is unknown.

`LibraryNotFoundError` (an `OSError`) means that the package cannot load its library at import.
It is not a subclass of `FluidChannelError`.
An argument of the wrong Python type or form can raise `TypeError`, `ValueError` or a conversion error.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/validation-report.json) records 27 functions of the Rust core, with 2,342 rows for each number type.
The rows compare the values with mpmath at 100 digits.
Tests replay the fixture rows through Python and require the same result bits as Rust.
These checks apply to the tested rows only, not to all inputs or to measured data.

## Rust core

The package calls the Rust crate [ricemath-fluid-channel](https://crates.io/crates/ricemath-fluid-channel).
A wheel holds a compiled pyo3 module, `pyrmathfluidchannel._native_pyo3`.
It also holds the C library of the crate with a `ctypes` layer as the fallback.
`pyrmathfluidchannel.BACKEND` is `"pyo3"` or `"ctypes"`.

## Licence

`MIT OR Apache-2.0`
