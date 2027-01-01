# ricemath-fluid-channel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-channel/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-channel/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-channel/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-channel/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-channel/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-channel/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-channel/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-channel/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-channel/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-fluid-channel/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-channel/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-channel/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-channel/blob/main/cobol/README.md)

This library helps you calculate how water moves through a ditch, a stream or a pipe.
It finds the water depth, the water speed and the amount of water that can pass.
It also checks water that flows over a wall or through a pipe under a road.
Engineers and scientists can use it when they check drains and channels.
For example, you can find how much water a roadside ditch carries when it is one metre deep.
You give the shape, the slope and a measure of how rough the wall is.
The library gives a result that your program can use.

- `no_std`: the crate works without the standard library.
- No allocation: the crate allocates no memory.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- Every function works with `f32` and `f64`.
- Same bits on every platform: all transcendental math goes through `libm`.
- Two dependencies: `libm` for elementary functions and `ricemath-core` for shared measured-number types and traits.
- The Rust crate exposes the 54 functions of its 18 specs; the other languages offer the first 40.
- It contains pure mechanics only. You supply the roughness and weir coefficients. It has no design-code factors and no coefficient tables.

## Install

Run this command in your project:

```sh
cargo add ricemath-fluid-channel
```

Or add this line under `[dependencies]` in your Cargo.toml:

```toml
ricemath-fluid-channel = "0.1"
```

- Versions: 0.1.0 and 0.1.1 (both released on 2026-12-08) and 0.1.2 (released on 2026-12-14) are on crates.io. The crate uses Rust edition 2024.
- Platforms: the crate has no platform code. It gives the same results on every platform that Rust supports.
- For `no_std`, set `default-features = false` on the dependency. This disables the `std` feature.

Import what you need from the crate root:

```rust
use ricemath_fluid_channel::{Error, Section, manning_discharge};
```

### The feature `simd`

The feature `simd` is off by default. Without it, the crate has no `unsafe` code: the crate forbids it. With it, the crate denies `unsafe` code except in `src/simd/`, where the processor instructions need it. Turn it on in your Cargo.toml:

```toml
ricemath-fluid-channel = { version = "0.1", features = ["simd"] }
```

- What it gives: SIMD kernels (AVX2 on x86-64, NEON on ARM64) for the batch weir functions. `batch_kernel()` names the kernel in use.
- Results do not change. A batch result has the same bits as the scalar function for that element.
- Speed: the gain depends on the processor. On the processor that we measured, the SIMD kernel was slower. See [docs/benchmarks.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/benchmarks.md) and measure on your own system.

### The same library in other languages

- Python: package `pyrmathfluidchannel` on PyPI (0.1.1, released 2026-12-11).
- JavaScript and TypeScript: package `@ricemath/fluid-channel` on npm (0.1.1, released 2026-12-10). Use Node 22 or later. Run `npm install @ricemath/fluid-channel`.
- Go: install with `go get ricemath.com/fluid-channel@v0.1.2` (on proxy.golang.org). To build from a checkout, as [docs/go.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/go.md) shows.
- Perl: install with `cpanm Math::RiceMath::FluidChannel`. See the [Perl guide](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/perl.md).
- C, MATLAB and Octave, and Excel: these are in the repository. Build them from a checkout. See [C](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/c-api.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/matlab.md) and [Excel](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel-xll.md).
- [Excel add-in](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/excel.md)

## Quick start

This program calculates the uniform discharge with Manning's equation. Then it recovers the normal depth from that discharge. Depth and width are in metres. The slope is the rise over the run. The unit factor `k` is 1 for SI units.

```rust
use ricemath_fluid_channel::{
    Error, Section, manning_discharge, normal_depth,
};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let depth = 1.0;
    let discharge = manning_discharge(
        section,
        depth,
        0.03,
        0.001,
        1.0,
    )?;
    let recovered = normal_depth(section, discharge, 0.03, 0.001, 1.0)?;
    println!("discharge = {discharge} m^3/s");
    println!("normal depth = {recovered} m");
    Ok(())
}
```

```text
discharge = 2.249576847278282 m^3/s
normal depth = 1 m
```

This program gives an error. The slope is 0, so the water does not flow and there is no normal depth. The error names the input that is wrong.

```rust
use ricemath_fluid_channel::{Error, Section, normal_depth};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    match normal_depth(section, 3.0, 0.03, 0.0, 1.0) {
        Ok(depth) => println!("normal depth = {depth} m"),
        Err(error) => println!("error: {error}"),
    }
    Ok(())
}
```

```text
error: invalid input slope: must be greater than 0
```

A copy of each example in this page runs as a test in [tests/doc_examples.rs](https://github.com/ricemath/ricemath-fluid-channel/blob/main/tests/doc_examples.rs).

## Worked examples

See [worked examples](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/pages/examples.md) for channel geometry, critical flow and specific energy.

## Functions

Every function works with `f32` and `f64`. In each call below, `T` stands for `f32` or `f64`. Use the same type for all inputs of one call. A call returns `Result<T, Error>`, unless the section says another type.

The units in the tables are SI units. The crate accepts any consistent system of units. A length is in metres, a time is in seconds and a mass is in kilograms. Manning calls use the roughness `n` and the unit factor `k`: 1 in SI, 1.486 in US customary units. Slopes, `cd` and entrance-loss coefficients have no unit. Angles are in radians.

These guides help you choose a calculation:

- [Channel area, wetted perimeter and hydraulic radius](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/channel-section-geometry.md) for rectangles, symmetric trapezoids, triangles and part-full circles.
- [Froude number and critical depth](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/froude-number-and-critical-depth.md).
- [Manning and Chezy discharge and normal depth](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/manning-chezy-discharge-and-normal-depth.md).
- [Specific energy and alternate depth](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/specific-energy-and-alternate-depth.md).
- [Hydraulic jump sequent depth and head loss](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/hydraulic-jump-sequent-depth-and-head-loss.md), with the momentum function and the rectangular Belanger relation.
- [Gradually varied flow with direct and standard steps](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/gradually-varied-flow-direct-and-standard-step.md).
- [Rectangular, V-notch and broad-crested weir flow](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/weir-discharge-and-head.md), with a discharge coefficient that you supply.
- [Full-barrel culvert outlet-control headwater](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/culvert-outlet-control-headwater.md).
- The [guide index and function map](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/index.md).

The index below lists every calculation. Each name links to its section.

| Function | What it does |
|---|---|
| [`flow_area`](#flow_area) | Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water. |
| [`wetted_perimeter`](#wetted_perimeter) | Tells you how much of the channel wall the water touches, when you know the shape and the depth. |
| [`top_width`](#top_width) | Tells you how wide the water surface is, when you know the shape and the depth. |
| [`hydraulic_radius`](#hydraulic_radius) | Tells you how well the channel shape carries water at a given depth. |
| [`centroid_depth`](#centroid_depth) | Tells you how far below the water surface the centre of the water area lies. |
| [`froude_number`](#froude_number) | Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. |
| [`critical_depth`](#critical_depth) | Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge. |
| [`manning_discharge`](#manning_discharge) | Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness. |
| [`chezy_discharge`](#chezy_discharge) | Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag. |
| [`critical_slope`](#critical_slope) | Tells you the bed slope at which the water flows at the critical depth for a given discharge. |
| [`manning_roughness`](#manning_roughness) | Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope. |
| [`chezy_coefficient`](#chezy_coefficient) | Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope. |
| [`mean_boundary_shear_stress`](#mean_boundary_shear_stress) | Tells you the average drag force of the water on the channel wall, for each unit of wall area. |
| [`normal_depth`](#normal_depth) | Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness. |
| [`chezy_normal_depth`](#chezy_normal_depth) | Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag. |
| [`specific_energy`](#specific_energy) | Tells you how much energy the water has, as a height, when you know the depth and the discharge. |
| [`alternate_depth`](#alternate_depth) | Tells you the second depth at which the water has the same energy. |
| [`minimum_specific_energy`](#minimum_specific_energy) | Tells you the smallest energy at which a given discharge can flow in the channel. |
| [`energy_discharge`](#energy_discharge) | Tells you how much water flows at a given depth, when the water has a given energy. |
| [`max_discharge_at_energy`](#max_discharge_at_energy) | Tells you the largest discharge that a channel can pass at a given energy. |
| [`specific_force`](#specific_force) | Tells you how hard the water pushes, at a given depth and discharge. |
| [`sequent_depth`](#sequent_depth) | Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump. |
| [`jump_head_loss`](#jump_head_loss) | Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump. |
| [`friction_slope`](#friction_slope) | Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge. |
| [`gvf_slope`](#gvf_slope) | Tells you how fast the depth of the water changes along the channel, at one place. |
| [`direct_step_length`](#direct_step_length) | Tells you how far along the channel the water goes from one depth to another depth. |
| [`profile_class`](#profile_class) | Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. |
| [`standard_step_depth`](#standard_step_depth) | Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them. |
| [`standard_step_profile`](#standard_step_profile) | Tells you the depth of the water at a list of places along the channel, when you know the depth at the start. |
| [`rectangular_weir_discharge`](#rectangular_weir_discharge) | Tells you how much water flows over a rectangular weir, when you know its width and the water head. |
| [`v_notch_weir_discharge`](#v_notch_weir_discharge) | Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head. |
| [`rectangular_weir_discharge_batch`](#rectangular_weir_discharge_batch) | Tells you how much water flows over each sharp-crested rectangular weir in a list. |
| [`broad_crested_weir_discharge_batch`](#broad_crested_weir_discharge_batch) | Tells you how much water flows over each broad-crested weir in a list. |
| [`batch_kernel`](#batch_kernel) | Tells you which method the batch functions use. |
| [`broad_crested_weir_discharge`](#broad_crested_weir_discharge) | Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head. |
| [`trapezoidal_weir_discharge`](#trapezoidal_weir_discharge) | Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head. |
| [`rectangular_weir_head`](#rectangular_weir_head) | Tells you how high the water rises over a rectangular weir, when you know the discharge and the width. |
| [`v_notch_weir_head`](#v_notch_weir_head) | Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle. |
| [`trapezoidal_weir_head`](#trapezoidal_weir_head) | Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope. |
| [`culvert_full_flow_loss`](#culvert_full_flow_loss) | Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. |
| [`culvert_outlet_control_headwater`](#culvert_outlet_control_headwater) | Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge. |
| [`culvert_full_flow_discharge`](#culvert_full_flow_discharge) | Tells you how much water a full culvert carries, when you know how much head it loses. |
| [`culvert_outlet_control_discharge`](#culvert_outlet_control_discharge) | Tells you how much water a culvert carries, when you know the headwater level and the outlet depth. |

The crate root also exports the types `Section`, `Barrel`, `Culvert`, `Reach` (in `step`), `Profile` (in `gvf`), `Float` and `Error`, the text constant `VERSION`, and the two numbers `MANNING_MAX_DISCHARGE_DEPTH_RATIO` and `CHEZY_MAX_DISCHARGE_DEPTH_RATIO`. The two ratios mark the maximum discharge of a circular section. The sections below describe each type with the first function that uses it.

### `flow_area`

**In plain words:** Tells you how big the cross section of the water is, when you know the shape of the channel and the depth of the water.

**Call:**

```rust
pub fn flow_area<T: Float>(
    section: Section<T>,
    depth: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0; for a circle at most the diameter.

**Result:** `Result<T, Error>`. The area of the water, in length squared.

**Errors:**

- **When:** An input is not a finite number, a size is out of range, or the depth is 0, negative or above the diameter of a circle. It also fails when the result is too large for the number type.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.
- `Error::NoValue { reason }`: the result is not a finite number, or no answer exists. Change the inputs, or use `f64`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, flow_area};

fn main() -> Result<(), Error> {
    let section = Section::Trapezoidal {
        bottom_width: 2.0_f64,
        side_slope: 1.5,
    };
    let area = flow_area(section, 1.2)?;
    println!("{area}");
    Ok(())
}
```

```text
4.56
```

**Method:** The library uses the area formula of the shape.

**The `Section` type.** `Section<T>` is the shape of the channel. It is a non-exhaustive enum with these variants:

- `Section::Rectangular { width }`: a rectangle. `width` is a length above 0.
- `Section::Trapezoidal { bottom_width, side_slope }`: a symmetric trapezoid. `bottom_width` is a length above 0. `side_slope` is horizontal over vertical, 0 or more. A value of 0 gives a rectangle.
- `Section::Triangular { side_slope }`: a symmetric V with the point down. `side_slope` is horizontal over vertical, above 0.
- `Section::Circular { diameter }`: a pipe that flows part full. `diameter` is a length above 0. The depth is at most the diameter.

### `wetted_perimeter`

**In plain words:** Tells you how much of the channel wall the water touches, when you know the shape and the depth.

**Call:**

```rust
pub fn wetted_perimeter<T: Float>(
    section: Section<T>,
    depth: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0; for a circle at most the diameter.

**Result:** `Result<T, Error>`. The length of the wet wall, in length units.

**Errors:**

- **When:** An input is not finite, a size is out of range, or the depth is out of range.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, wetted_perimeter};

fn main() -> Result<(), Error> {
    let section = Section::Trapezoidal {
        bottom_width: 2.0_f64,
        side_slope: 1.5,
    };
    let perimeter = wetted_perimeter(section, 1.2)?;
    println!("{perimeter}");
    Ok(())
}
```

```text
6.326661530556787
```

**Method:** The library uses the perimeter formula of the shape.

### `top_width`

**In plain words:** Tells you how wide the water surface is, when you know the shape and the depth.

**Call:**

```rust
pub fn top_width<T: Float>(
    section: Section<T>,
    depth: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0; for a circle at most the diameter.

**Result:** `Result<T, Error>`. The width of the surface, in length units.

**Errors:**

- **When:** An input is not finite, a size is out of range, or the depth is out of range.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, top_width};

fn main() -> Result<(), Error> {
    let section = Section::Trapezoidal {
        bottom_width: 2.0_f64,
        side_slope: 1.5,
    };
    let width = top_width(section, 1.2)?;
    println!("{width}");
    Ok(())
}
```

```text
5.6
```

**Method:** The library uses the surface width formula of the shape.

### `hydraulic_radius`

**In plain words:** Tells you how well the channel shape carries water at a given depth. You need it for flow calculations.

**Call:**

```rust
pub fn hydraulic_radius<T: Float>(
    section: Section<T>,
    depth: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0; for a circle at most the diameter.

**Result:** `Result<T, Error>`. The hydraulic radius, in length units.

**Errors:**

- **When:** An input is not finite, a size is out of range, or the depth is out of range.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, hydraulic_radius};

fn main() -> Result<(), Error> {
    let section = Section::Trapezoidal {
        bottom_width: 2.0_f64,
        side_slope: 1.5,
    };
    let radius = hydraulic_radius(section, 1.2)?;
    println!("{radius}");
    Ok(())
}
```

```text
0.7207592784877004
```

**Method:** The library divides the flow area by the wetted perimeter.

### `centroid_depth`

**In plain words:** Tells you how far below the water surface the centre of the water area lies. You need it to find the push of the water.

**Call:**

```rust
pub fn centroid_depth<T: Float>(
    section: Section<T>,
    depth: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0; for a circle at most the diameter.

**Result:** `Result<T, Error>`. The depth of the centre of the water area below the surface, in length units.

**Errors:**

- **When:** An input is not finite, a size is out of range, or the depth is out of range.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, centroid_depth};

fn main() -> Result<(), Error> {
    let section = Section::Trapezoidal {
        bottom_width: 2.0_f64,
        side_slope: 1.5,
    };
    let centroid = centroid_depth(section, 1.2)?;
    println!("{centroid}");
    Ok(())
}
```

```text
0.5052631578947369
```

**Method:** The library uses the centroid formula of the shape.

### `froude_number`

**In plain words:** Tells you how fast the water moves compared with a small surface wave, when you know the depth and the discharge. A result below 1 means slow flow. A result above 1 means fast flow.

**Call:**

```rust
pub fn froude_number<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume each unit of time, 0 or more.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The Froude number, a number without unit.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, froude_number};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let froude = froude_number(section, 1.0, 3.0, g)?;
    println!("{froude}");
    Ok(())
}
```

```text
0.31932995678105874
```

**Method:** The library divides the speed of the water by the speed of a small wave.

### `critical_depth`

**In plain words:** Tells you the depth at which the water is at the limit between slow and fast flow, when you know the discharge.

**Call:**

```rust
pub fn critical_depth<T: Float>(
    section: Section<T>,
    discharge: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume each unit of time, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The critical depth, in length units.

**Errors:**

- **When:** An input is not finite, the section is out of range, the discharge or `g` is 0 or negative, or the solver does not find an answer.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, critical_depth};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let depth = critical_depth(section, 3.0, g)?;
    println!("{depth}");
    Ok(())
}
```

```text
0.467189537239305
```

**Method:** The library solves the critical flow equation, with a closed form for a rectangle and a triangle and a search for other shapes.

### `manning_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you know its shape, slope and wall roughness.

**Call:**

```rust
pub fn manning_discharge<T: Float>(
    section: Section<T>,
    depth: T,
    n: T,
    slope: T,
    k: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `n`: type `T`; unit s/m^(1/3) in SI. The Manning roughness. Limits: Manning roughness, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: bed slope, 0 or more.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0; 1 for SI.

**Result:** `Result<T, Error>`. The discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, `n` or `k` is 0 or negative, or the slope is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, manning_discharge};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let discharge = manning_discharge(section, 1.0, 0.03, 0.001, 1.0)?;
    println!("{discharge}");
    Ok(())
}
```

```text
2.249576847278282
```

**Method:** The library uses the Manning equation.

### `chezy_discharge`

**In plain words:** Tells you how much water a channel carries at a steady depth, when you give the Chezy coefficient for the wall drag.

**Call:**

```rust
pub fn chezy_discharge<T: Float>(
    section: Section<T>,
    depth: T,
    c: T,
    slope: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `c`: type `T`; unit m^(1/2)/s in SI. The Chezy coefficient. Limits: Chezy coefficient, square root of length per time, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: bed slope, 0 or more.

**Result:** `Result<T, Error>`. The discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, `c` is 0 or negative, or the slope is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, chezy_discharge};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let discharge = chezy_discharge(section, 1.0, 40.0, 0.001)?;
    println!("{discharge}");
    Ok(())
}
```

```text
2.9393876913398134
```

**Method:** The library uses the Chezy equation.

### `critical_slope`

**In plain words:** Tells you the bed slope at which the water flows at the critical depth for a given discharge. Use it to compare the bed slope with the slope for critical flow.

**Call:**

```rust
pub fn critical_slope<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    k: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `n`: type `T`; unit s/m^(1/3) in SI. The Manning roughness. Limits: Manning roughness, above 0.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The critical slope, a number without unit.

**Errors:**

- **When:** An input is not finite, the section is out of range, or the discharge, `n`, `k` or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, critical_slope};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let slope = critical_slope(section, 3.0, 0.03, 1.0, g)?;
    println!("{slope}");
    Ok(())
}
```

```text
0.01632821629593126
```

**Method:** The library finds the critical depth and puts it in the Manning equation to find the slope.

### `manning_roughness`

**In plain words:** Tells you the Manning roughness of a channel, when you measured the discharge, the depth and the slope.

**Call:**

```rust
pub fn manning_roughness<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    slope: T,
    k: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: no unit, above 0.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.

**Result:** `Result<T, Error>`. The Manning roughness `n`, in s/m^(1/3) with SI inputs.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, or the discharge, the slope or `k` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, manning_roughness};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let n = manning_roughness(section, 1.0, 2.25, 0.001, 1.0)?;
    println!("{n}");
    Ok(())
}
```

```text
0.029994357963710423
```

**Method:** The library turns the Manning equation around to give `n`.

### `chezy_coefficient`

**In plain words:** Tells you the Chezy coefficient of a channel, when you measured the discharge, the depth and the slope.

**Call:**

```rust
pub fn chezy_coefficient<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    slope: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: no unit, above 0.

**Result:** `Result<T, Error>`. The Chezy coefficient, in square root of length per time.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, or the discharge or the slope is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, chezy_coefficient};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let c = chezy_coefficient(section, 1.0, 3.0, 0.001)?;
    println!("{c}");
    Ok(())
}
```

```text
40.82482904638631
```

**Method:** The library turns the Chezy equation around to give the coefficient.

### `mean_boundary_shear_stress`

**In plain words:** Tells you the average drag force of the water on the channel wall, for each unit of wall area. You need it to check if the wall will wear away.

**Call:**

```rust
pub fn mean_boundary_shear_stress<T: Float>(
    section: Section<T>,
    depth: T,
    slope: T,
    density: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: no unit, 0 or more.
- `density`: type `T`; unit mass per volume (kg/m³). The density of the water. Limits: mass of water for each unit of volume, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The shear stress, in force for each unit of area.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, the slope is negative, or the density or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{
    Error, Section, mean_boundary_shear_stress,
};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let stress = mean_boundary_shear_stress(
        section,
        1.0,
        0.001,
        1000.0,
        g,
    )?;
    println!("{stress}");
    Ok(())
}
```

```text
5.88399
```

**Method:** The library multiplies density, gravity, hydraulic radius and slope.

### `normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed down a channel, when you know the discharge, the slope and the roughness.

**Call:**

```rust
pub fn normal_depth<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    slope: T,
    k: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `n`: type `T`; unit s/m^(1/3) in SI. The Manning roughness. Limits: Manning roughness, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: no unit, above 0.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.

**Result:** `Result<T, Error>`. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.

**Errors:**

- **When:** An input is not finite, the section is out of range, or the discharge, `n`, `slope` or `k` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry. It fails when the solver does not find an answer.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.
- `Error::NoConvergence { reason }`: the search did not finish in its step limit. Change the inputs.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, normal_depth};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let depth = normal_depth(section, 3.0, 0.03, 0.001, 1.0)?;
    println!("{depth}");
    Ok(())
}
```

```text
1.2313696354049701
```

**Method:** The library solves the Manning equation for the depth with a bracketing search.

### `chezy_normal_depth`

**In plain words:** Tells you how deep the water is when it flows at a steady speed, when you use the Chezy coefficient for the wall drag.

**Call:**

```rust
pub fn chezy_normal_depth<T: Float>(
    section: Section<T>,
    discharge: T,
    c: T,
    slope: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `c`: type `T`; unit m^(1/2)/s in SI. The Chezy coefficient. Limits: Chezy coefficient, square root of length per time, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: no unit, above 0.

**Result:** `Result<T, Error>`. The normal depth, in length units. For a circle, it gives the shallower root, up to the depth of largest discharge.

**Errors:**

- **When:** An input is not finite, the section is out of range, or the discharge, `c` or `slope` is 0 or negative. For a circle, it also fails when the discharge is more than the pipe can carry.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.
- `Error::NoConvergence { reason }`: the search did not finish in its step limit. Change the inputs.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, chezy_normal_depth};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let depth = chezy_normal_depth(section, 3.0, 40.0, 0.001)?;
    println!("{depth}");
    Ok(())
}
```

```text
1.0158362582870248
```

**Method:** The library solves the Chezy equation for the depth with a bracketing search.

### `specific_energy`

**In plain words:** Tells you how much energy the water has, as a height, when you know the depth and the discharge.

**Call:**

```rust
pub fn specific_energy<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, 0 or more.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The specific energy, in length units.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, specific_energy};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let energy = specific_energy(section, 1.0, 3.0, g)?;
    println!("{energy}");
    Ok(())
}
```

```text
1.0509858106488965
```

**Method:** The library adds the depth and the speed head.

### `alternate_depth`

**In plain words:** Tells you the second depth at which the water has the same energy. Water can flow slowly and deep, or fast and shallow, with the same energy.

**Call:**

```rust
pub fn alternate_depth<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The alternate depth, in length units.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no other depth has this energy.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, alternate_depth};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let depth = alternate_depth(section, 0.5, 3.0, g)?;
    println!("{depth}");
    Ok(())
}
```

```text
0.4371877200279902
```

**Method:** The library searches for the second depth with the same specific energy, on the other side of the critical depth.

### `minimum_specific_energy`

**In plain words:** Tells you the smallest energy at which a given discharge can flow in the channel.

**Call:**

```rust
pub fn minimum_specific_energy<T: Float>(
    section: Section<T>,
    discharge: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The minimum specific energy, in length units.

**Errors:**

- **When:** An input is not finite, the section is out of range, or the discharge or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, minimum_specific_energy};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let energy = minimum_specific_energy(section, 3.0, g)?;
    println!("{energy}");
    Ok(())
}
```

```text
0.7007843058589573
```

**Method:** The library finds the critical depth and gives the energy there.

### `energy_discharge`

**In plain words:** Tells you how much water flows at a given depth, when the water has a given energy.

**Call:**

```rust
pub fn energy_discharge<T: Float>(
    section: Section<T>,
    depth: T,
    energy: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `energy`: type `T`; unit length (m). The specific energy. Limits: length, above 0, and not below the depth.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, the energy is below the depth, or `energy` or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, energy_discharge};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let discharge = energy_discharge(section, 1.0, 1.5, g)?;
    println!("{discharge}");
    Ok(())
}
```

```text
9.394671362000908
```

**Method:** The library finds the speed from the energy left after the depth, and multiplies it by the flow area.

### `max_discharge_at_energy`

**In plain words:** Tells you the largest discharge that a channel can pass at a given energy. A bigger discharge needs more energy.

**Call:**

```rust
pub fn max_discharge_at_energy<T: Float>(
    section: Section<T>,
    energy: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `energy`: type `T`; unit length (m). The specific energy. Limits: length, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The largest discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, the section is out of range, or `energy` or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, max_discharge_at_energy};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let discharge = max_discharge_at_energy(section, 1.5, g)?;
    println!("{discharge}");
    Ok(())
}
```

```text
9.394671362000908
```

**Method:** The library finds the depth where the discharge is largest and gives the discharge there.

### `specific_force`

**In plain words:** Tells you how hard the water pushes, at a given depth and discharge. You use it to study a hydraulic jump.

**Call:**

```rust
pub fn specific_force<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, 0 or more.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The specific force, in length cubed.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, specific_force};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let force = specific_force(section, 0.3, 3.0, g)?;
    println!("{force}");
    Ok(())
}
```

```text
1.1547162129779283
```

**Method:** The library adds the momentum term and the pressure term.

### `sequent_depth`

**In plain words:** Tells you how deep the water is after a hydraulic jump, when you know the depth before the jump.

**Call:**

```rust
pub fn sequent_depth<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The sequent depth, in length units.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, or the discharge or `g` is 0 or negative. For a circle, it fails when no depth has the same specific force.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.
- `Error::NoValue { reason }`: the result is not a finite number, or no answer exists. Change the inputs, or use `f64`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, sequent_depth};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let depth = sequent_depth(section, 0.3, 3.0, g)?;
    println!("{depth}");
    Ok(())
}
```

```text
0.6880398610161406
```

**Method:** The library finds the other depth that has the same specific force.

### `jump_head_loss`

**In plain words:** Tells you how much energy the water loses in a hydraulic jump, when you know the depth before the jump.

**Call:**

```rust
pub fn jump_head_loss<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The energy loss, in length units.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, the discharge or `g` is 0 or negative, or there is no sequent depth.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.
- `Error::NoValue { reason }`: the result is not a finite number, or no answer exists. Change the inputs, or use `f64`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, jump_head_loss};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let loss = jump_head_loss(section, 0.3, 3.0, g)?;
    println!("{loss}");
    Ok(())
}
```

```text
0.07076755247108009
```

**Method:** The library uses the rectangular jump loss relation or the energy difference between the shallow and deep sides.

### `friction_slope`

**In plain words:** Tells you how much energy the water loses to wall drag for each unit of channel length, at a given depth and discharge.

**Call:**

```rust
pub fn friction_slope<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    n: T,
    k: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, 0 or more.
- `n`: type `T`; unit s/m^(1/3) in SI. The Manning roughness. Limits: Manning roughness, above 0.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.

**Result:** `Result<T, Error>`. The friction slope, a number without unit.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n` or `k` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, friction_slope};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let slope = friction_slope(section, 1.0, 3.0, 0.03, 1.0)?;
    println!("{slope}");
    Ok(())
}
```

```text
0.0017784466522450318
```

**Method:** The library uses the Manning equation to find the slope that gives this discharge.

### `gvf_slope`

**In plain words:** Tells you how fast the depth of the water changes along the channel, at one place.

**Call:**

```rust
pub fn gvf_slope<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, 0 or more.
- `n`: type `T`; unit s/m^(1/3) in SI. The Manning roughness. Limits: Manning roughness, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: bed slope, any finite number.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The change of depth for each unit of length, a number without unit.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, the discharge is negative, or `n`, `k` or `g` is 0 or negative. It fails when the flow is exactly critical.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, gvf_slope};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let gradient = gvf_slope(section, 1.0, 3.0, 0.03, 0.001, 1.0, g)?;
    println!("{gradient}");
    Ok(())
}
```

```text
-0.0008668397020704514
```

**Method:** The library divides the difference between the bed slope and the friction slope by one minus the square of the Froude number.

### `direct_step_length`

**In plain words:** Tells you how far along the channel the water goes from one depth to another depth. Use it to draw the water surface.

**Call:**

```rust
pub fn direct_step_length<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
    depths: [T; 2],
    steps: u32,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `n`: type `T`; unit s/m^(1/3) in SI. The Manning roughness. Limits: Manning roughness, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: bed slope, any finite number.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.
- `depths`: type `[T; 2]`; unit length (m). The start depth and the end depth. Limits: the start depth and the end depth, each above 0.
- `steps`: type `u32`; unit count. The number of equal depth steps. Limits: number of equal depth steps, an integer from 1 to 4294967295; no unit.

**Result:** `Result<T, Error>`. The distance along the channel, in length units.

**Errors:**

- **When:** An input is not finite, the section or a depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, `steps` is 0, or the average friction slope equals the bed slope in a step.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.
- `Error::NoValue { reason }`: the result is not a finite number, or no answer exists. Change the inputs, or use `f64`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, direct_step_length};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let length = direct_step_length(
        section,
        3.0,
        0.03,
        0.001,
        1.0,
        g,
        [1.5, 1.4],
        5,
    )?;
    println!("{length}");
    Ok(())
}
```

```text
-273.9722229651774
```

**Method:** The library adds up the length of each equal depth step with the direct step method.

### `profile_class`

**In plain words:** Tells you the type of the water surface curve, for example M1 or S2, when you know the depth, the discharge and the bed. The type shows if the water rises or falls along the channel.

**Call:**

```rust
pub fn profile_class<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
) -> Result<Profile, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `n`: type `T`; unit s/m^(1/3) in SI. The Manning roughness. Limits: Manning roughness, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: bed slope, any finite number, negative for an adverse bed.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<Profile, Error>`. A `Profile` value, one of the 12 classes: M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2 and A3. M means a mild slope, S a steep slope, C a critical slope, H a level bed and A a bed that rises along the flow. Zone 1 is above both normal and critical depths, zone 2 is between them, and zone 3 is below both. For a level or rising bed, zone 2 is above critical depth and zone 3 is below it.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, or the discharge, `n`, `k` or `g` is 0 or negative. It fails when the depth equals the normal depth or the critical depth exactly.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.
- `Error::NoValue { reason }`: the result is not a finite number, or no answer exists. Change the inputs, or use `f64`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, profile_class};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let class = profile_class(section, 1.0, 3.0, 0.03, 0.001, 1.0, g)?;
    println!("{class:?}");
    Ok(())
}
```

```text
M2
```

**Method:** The library compares the depth with the normal depth and the critical depth.

**The `Profile` type.** `gvf::Profile` is a plain enum with 12 values: `M1`, `M2`, `M3`, `S1`, `S2`, `S3`, `C1`, `C3`, `H2`, `H3`, `A2` and `A3`. Print it with `{:?}`.

### `standard_step_depth`

**In plain words:** Tells you the depth of the water at the next place along the channel, when you know the depth at this place and the distance between them.

**Call:**

```rust
pub fn standard_step_depth<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
    depth: T,
    dx: T,
) -> Result<T, Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, above 0.
- `n`: type `T`; unit s/m^(1/3) in SI. The Manning roughness. Limits: Manning roughness, above 0.
- `slope`: type `T`; unit none. The bed slope. Limits: bed slope, any finite number.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: known depth, above 0.
- `dx`: type `T`; unit length (m). The distance to the next place. Limits: distance in length units; not 0; positive upstream for slow flow, negative downstream for fast flow.

**Result:** `Result<T, Error>`. The depth at the new place, in length units.

**Errors:**

- **When:** An input is not finite, the section or the depth is out of range, the discharge, `n`, `k` or `g` is 0 or negative, or `dx` is 0. It fails when `dx` has the wrong sign for the flow, or when no depth fits.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.
- `Error::OutOfRange { name, reason }`: the inputs are valid, but the step has the wrong direction. Change the sign of `dx` or of the stations.
- `Error::NoValue { reason }`: the result is not a finite number, or no answer exists. Change the inputs, or use `f64`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Section, standard_step_depth};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let g = 9.80665_f64;
    let depth = standard_step_depth(
        section,
        3.0,
        0.03,
        0.001,
        1.0,
        g,
        1.0,
        50.0,
    )?;
    println!("{depth}");
    Ok(())
}
```

```text
1.038184187271502
```

**Method:** The library solves the energy balance between the two places with a bracketing search.

### `standard_step_profile`

**In plain words:** Tells you the depth of the water at a list of places along the channel, when you know the depth at the start.

**Call:**

```rust
pub fn standard_step_profile<T: Float>(
    section: Section<T>,
    reach: Reach<T>,
    depth: T,
    stations: &[T],
    depths: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `section`: type `Section<T>`; unit see `Section`. The channel shape. Limits: the channel shape; each width or diameter is a length above 0, a side slope (horizontal distance per vertical distance, no unit) is 0 or more for a trapezoid and above 0 for a triangle.
- `reach`: type `Reach<T>`; unit see `Reach`. The constants of the reach. Limits: a `Reach` value with the discharge, `n`, slope, `k` and `g`, with the limits of `standard_step_depth`.
- `depth`: type `T`; unit length (m). The depth of the water. Limits: start depth, above 0.
- `stations`: type `&[T]`; unit length (m). The places along the channel. Limits: distances from the start in length units; a nonempty list of finite nonzero values of one sign and strictly growing size; positive upstream for slow flow, negative downstream for fast flow.
- `depths`: type `&mut [T]`; unit length (m), output. The output list of depths. Limits: a writable output list as long as `stations`; initial values are unused; output values use length units.

**Result:** `Result<(), Error>`. Nothing is returned. The function writes one depth for each station into `depths`.

**Errors:**

- **When:** A reach value or the start depth is out of range, `stations` is empty or has a bad value, or `depths` has a different length. A failed step stops the work. The depths written before it stay.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{
    Error, Section, standard_step_profile, step::Reach,
};

fn main() -> Result<(), Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let reach = Reach {
        discharge: 3.0,
        n: 0.03,
        slope: 0.001,
        k: 1.0,
        g: 9.80665,
    };
    let stations = [50.0, 100.0, 150.0];
    let mut depths = [0.0; 3];
    standard_step_profile(section, reach, 1.0, &stations, &mut depths)?;
    println!("{depths:?}");
    Ok(())
}
```

```text
[1.038184187271502, 1.0678390273472622, 1.0916156038783746]
```

**Method:** The library calls `standard_step_depth` for each station, one after the other.

**The `Reach` type.** `step::Reach<T>` holds the constants of a reach. All fields are public:

- `discharge`: the discharge, volume per time (m³/s).
- `n`: the Manning roughness.
- `slope`: the bed slope, no unit. It can be negative.
- `k`: the Manning unit factor, 1 in SI and 1.486 in US customary units.
- `g`: the acceleration of gravity (m/s²).

### `rectangular_weir_discharge`

**In plain words:** Tells you how much water flows over a rectangular weir, when you know its width and the water head.

**Call:**

```rust
pub fn rectangular_weir_discharge<T: Float>(
    width: T,
    head: T,
    cd: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `width`: type `T`; unit length (m). The width. Limits: length, above 0.
- `head`: type `T`; unit length (m). The head over the crest. Limits: length, 0 or more.
- `cd`: type `T`; unit none. The weir coefficient. Limits: weir coefficient, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, rectangular_weir_discharge};

fn main() -> Result<(), Error> {
    let g = 9.80665_f64;
    let discharge = rectangular_weir_discharge(2.0_f64, 0.3, 0.62, g)?;
    println!("{discharge}");
    Ok(())
}
```

```text
0.6015720413716048
```

**Method:** The library uses the weir equation with the head to the power 3/2.

### `v_notch_weir_discharge`

**In plain words:** Tells you how much water flows through a V-shaped notch in a weir, when you know the notch angle and the head.

**Call:**

```rust
pub fn v_notch_weir_discharge<T: Float>(
    angle: T,
    head: T,
    cd: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `angle`: type `T`; unit radians. The full angle of the notch. Limits: the full angle of the notch, in radians, above 0 and below pi.
- `head`: type `T`; unit length (m). The head over the crest. Limits: length, 0 or more.
- `cd`: type `T`; unit none. The weir coefficient. Limits: weir coefficient, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `head` is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, v_notch_weir_discharge};

fn main() -> Result<(), Error> {
    let angle = core::f64::consts::FRAC_PI_2;
    let g = 9.80665_f64;
    let discharge = v_notch_weir_discharge(angle, 0.25, 0.58, g)?;
    println!("{discharge}");
    Ok(())
}
```

```text
0.0428106753301349
```

**Method:** The library uses the V-notch equation with the head to the power 5/2.

### `broad_crested_weir_discharge`

**In plain words:** Tells you how much water flows over a wide, flat-topped weir, when you know its width and the head.

**Call:**

```rust
pub fn broad_crested_weir_discharge<T: Float>(
    width: T,
    head: T,
    cd: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `width`: type `T`; unit length (m). The width. Limits: length, above 0.
- `head`: type `T`; unit length (m). The head over the crest. Limits: length, 0 or more.
- `cd`: type `T`; unit none. The weir coefficient. Limits: weir coefficient, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `head` is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, broad_crested_weir_discharge};

fn main() -> Result<(), Error> {
    let g = 9.80665_f64;
    let discharge = broad_crested_weir_discharge(
        2.0_f64,
        0.4,
        0.85,
        g,
    )?;
    println!("{discharge}");
    Ok(())
}
```

```text
0.7330985450406654
```

**Method:** The library uses the equation for critical flow over the weir crest.

### `trapezoidal_weir_discharge`

**In plain words:** Tells you how much water flows over a weir with a trapezoid opening, when you know its width, side slope and head.

**Call:**

```rust
pub fn trapezoidal_weir_discharge<T: Float>(
    width: T,
    side_slope: T,
    head: T,
    cd: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `width`: type `T`; unit length (m). The width. Limits: bottom width, length, above 0.
- `side_slope`: type `T`; unit none. The side slope. Limits: horizontal over vertical, 0 or more.
- `head`: type `T`; unit length (m). The head over the crest. Limits: length, 0 or more.
- `cd`: type `T`; unit none. The weir coefficient. Limits: weir coefficient, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `head` is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, trapezoidal_weir_discharge};

fn main() -> Result<(), Error> {
    let g = 9.80665_f64;
    let discharge = trapezoidal_weir_discharge(
        2.0_f64,
        0.25,
        0.3,
        0.62,
        g,
    )?;
    println!("{discharge}");
    Ok(())
}
```

```text
0.6196192026127529
```

**Method:** The library adds the flow of the rectangle and of the two side triangles.

### `rectangular_weir_head`

**In plain words:** Tells you how high the water rises over a rectangular weir, when you know the discharge and the width.

**Call:**

```rust
pub fn rectangular_weir_head<T: Float>(
    width: T,
    discharge: T,
    cd: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `width`: type `T`; unit length (m). The width. Limits: length, above 0.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, 0 or more.
- `cd`: type `T`; unit none. The weir coefficient. Limits: weir coefficient, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The head, in length units.

**Errors:**

- **When:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `discharge` is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, rectangular_weir_head};

fn main() -> Result<(), Error> {
    let g = 9.80665_f64;
    let head = rectangular_weir_head(2.0_f64, 0.3, 0.62, g)?;
    println!("{head}");
    Ok(())
}
```

```text
0.1886587685618594
```

**Method:** The library turns the rectangular weir equation around.

### `v_notch_weir_head`

**In plain words:** Tells you how high the water rises in a V-notch, when you know the discharge and the notch angle.

**Call:**

```rust
pub fn v_notch_weir_head<T: Float>(
    angle: T,
    discharge: T,
    cd: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `angle`: type `T`; unit radians. The full angle of the notch. Limits: in radians, above 0 and below pi.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, 0 or more.
- `cd`: type `T`; unit none. The weir coefficient. Limits: weir coefficient, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The head, in length units.

**Errors:**

- **When:** An input is not finite, the angle is outside the range, `cd` or `g` is 0 or negative, or `discharge` is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, v_notch_weir_head};

fn main() -> Result<(), Error> {
    let angle = core::f64::consts::FRAC_PI_2;
    let g = 9.80665_f64;
    let head = v_notch_weir_head(angle, 0.05, 0.58, g)?;
    println!("{head}");
    Ok(())
}
```

```text
0.26601564477565764
```

**Method:** The library turns the V-notch equation around.

### `trapezoidal_weir_head`

**In plain words:** Tells you how high the water rises over a trapezoid weir, when you know the discharge, the width and the side slope.

**Call:**

```rust
pub fn trapezoidal_weir_head<T: Float>(
    width: T,
    side_slope: T,
    discharge: T,
    cd: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `width`: type `T`; unit length (m). The width. Limits: bottom width, length, above 0.
- `side_slope`: type `T`; unit none. The side slope. Limits: 0 or more.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, 0 or more.
- `cd`: type `T`; unit none. The weir coefficient. Limits: weir coefficient, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The head, in length units.

**Errors:**

- **When:** An input is not finite, `width`, `cd` or `g` is 0 or negative, or `side_slope` or `discharge` is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{Error, trapezoidal_weir_head};

fn main() -> Result<(), Error> {
    let g = 9.80665_f64;
    let head = trapezoidal_weir_head(2.0_f64, 0.25, 0.3, 0.62, g)?;
    println!("{head}");
    Ok(())
}
```

```text
0.186350792169021
```

**Method:** The library searches for the head that gives the discharge, starting from the rectangular head.

### `culvert_full_flow_loss`

**In plain words:** Tells you how much energy the water loses as it goes through a full culvert, when you know the discharge. The result gives this loss as a height.

**Call:**

```rust
pub fn culvert_full_flow_loss<T: Float>(
    culvert: Culvert<T>,
    discharge: T,
    k: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `culvert`: type `Culvert<T>`; unit see `Culvert`. The culvert. Limits: a `Culvert` value, as above.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, 0 or more.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The head loss, in length units.

**Errors:**

- **When:** An input is not finite, the culvert has a bad size, the discharge is negative, or `k` or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, culvert_full_flow_loss,
};

fn main() -> Result<(), Error> {
    let culvert = Culvert {
        barrel: Barrel::Circular { diameter: 1.2_f64 },
        length: 30.0,
        n: 0.013,
        entrance_loss: 0.5,
    };
    let g = 9.80665_f64;
    let loss = culvert_full_flow_loss(culvert, 1.5, 1.0, g)?;
    println!("{loss}");
    Ok(())
}
```

```text
0.17893736643745797
```

**Method:** The library adds the entrance loss, the wall friction loss and the exit loss as speed heads.

**The `Barrel` and `Culvert` types.** `Barrel<T>` is the pipe or box of a culvert. It is a non-exhaustive enum:

- `Barrel::Circular { diameter }`: a circular barrel. `diameter` is a length above 0.
- `Barrel::Box { span, rise }`: a rectangular box. `span` is the horizontal width and `rise` is the vertical height, both lengths above 0. The crown is wet, so the wetted perimeter is `2 (span + rise)`.

`Culvert<T>` is a barrel with one length and one roughness. All fields are public:

- `barrel`: a `Barrel<T>`.
- `length`: the barrel length, 0 or more.
- `n`: the Manning roughness, above 0.
- `entrance_loss`: the entrance loss coefficient `ke`, 0 or more. The exit coefficient is 1.

### `culvert_outlet_control_headwater`

**In plain words:** Tells you how high the water rises upstream of a culvert, when the outlet limits the flow and you know the discharge.

**Call:**

```rust
pub fn culvert_outlet_control_headwater<T: Float>(
    culvert: Culvert<T>,
    discharge: T,
    k: T,
    g: T,
    outlet_depth: T,
    slope: T,
) -> Result<T, Error>
```

**Inputs:**

- `culvert`: type `Culvert<T>`; unit see `Culvert`. The culvert. Limits: a `Culvert` value.
- `discharge`: type `T`; unit volume per time (m³/s). The discharge. Limits: volume per time, 0 or more.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.
- `outlet_depth`: type `T`; unit length (m). The water depth at the outlet. Limits: water depth above the outlet floor, length, 0 or more.
- `slope`: type `T`; unit none. The bed slope. Limits: barrel slope, any finite number.

**Result:** `Result<T, Error>`. The headwater level, in length units.

**Errors:**

- **When:** An input is not finite, the culvert has a bad size, the discharge or the outlet depth is negative, or `k` or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, culvert_outlet_control_headwater,
};

fn main() -> Result<(), Error> {
    let culvert = Culvert {
        barrel: Barrel::Circular { diameter: 1.2_f64 },
        length: 30.0,
        n: 0.013,
        entrance_loss: 0.5,
    };
    let g = 9.80665_f64;
    let headwater = culvert_outlet_control_headwater(
        culvert,
        1.5,
        1.0,
        g,
        0.6,
        0.01,
    )?;
    println!("{headwater}");
    Ok(())
}
```

```text
0.47893736643745793
```

**Method:** The library adds the outlet depth and the head loss, then subtracts the fall of the barrel.

### `culvert_full_flow_discharge`

**In plain words:** Tells you how much water a full culvert carries, when you know how much head it loses.

**Call:**

```rust
pub fn culvert_full_flow_discharge<T: Float>(
    culvert: Culvert<T>,
    loss: T,
    k: T,
    g: T,
) -> Result<T, Error>
```

**Inputs:**

- `culvert`: type `Culvert<T>`; unit see `Culvert`. The culvert. Limits: a `Culvert` value.
- `loss`: type `T`; unit length (m). The total head loss. Limits: head loss, length, 0 or more.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.

**Result:** `Result<T, Error>`. The discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, the culvert has a bad size, the loss is negative, or `k` or `g` is 0 or negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, culvert_full_flow_discharge,
};

fn main() -> Result<(), Error> {
    let culvert = Culvert {
        barrel: Barrel::Circular { diameter: 1.2_f64 },
        length: 30.0,
        n: 0.013,
        entrance_loss: 0.5,
    };
    let g = 9.80665_f64;
    let discharge = culvert_full_flow_discharge(culvert, 0.5, 1.0, g)?;
    println!("{discharge}");
    Ok(())
}
```

```text
2.507412234638618
```

**Method:** The library turns the full flow loss equation around.

### `culvert_outlet_control_discharge`

**In plain words:** Tells you how much water a culvert carries, when you know the headwater level and the outlet depth.

**Call:**

```rust
pub fn culvert_outlet_control_discharge<T: Float>(
    culvert: Culvert<T>,
    headwater: T,
    k: T,
    g: T,
    outlet_depth: T,
    slope: T,
) -> Result<T, Error>
```

**Inputs:**

- `culvert`: type `Culvert<T>`; unit see `Culvert`. The culvert. Limits: a `Culvert` value.
- `headwater`: type `T`; unit length (m). The headwater height. Limits: water level above the inlet floor, length, any finite number.
- `k`: type `T`; unit none. The Manning unit factor. Limits: unit factor, above 0.
- `g`: type `T`; unit length per time squared (m/s²). The acceleration of gravity. Limits: gravity, above 0.
- `outlet_depth`: type `T`; unit length (m). The water depth at the outlet. Limits: length, 0 or more.
- `slope`: type `T`; unit none. The bed slope. Limits: barrel slope, any finite number.

**Result:** `Result<T, Error>`. The discharge, in volume each unit of time.

**Errors:**

- **When:** An input is not finite, the culvert has a bad size, the outlet depth is negative, `k` or `g` is 0 or negative, or the available head is negative.
- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its limit. Correct the input that the error names.

**Example:**

```rust
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, culvert_outlet_control_discharge,
};

fn main() -> Result<(), Error> {
    let culvert = Culvert {
        barrel: Barrel::Circular { diameter: 1.2_f64 },
        length: 30.0,
        n: 0.013,
        entrance_loss: 0.5,
    };
    let g = 9.80665_f64;
    let discharge = culvert_outlet_control_discharge(
        culvert,
        2.0,
        1.0,
        g,
        0.6,
        0.01,
    )?;
    println!("{discharge}");
    Ok(())
}
```

```text
4.623439714002169
```

**Method:** The library finds the available head and turns the loss equation around.

### `rectangular_weir_discharge_batch`

**In plain words:** Tells you how much water flows over each sharp-crested rectangular weir in a list.

- **Inputs:** Equally sized lists of `width`, `head`, caller coefficient `cd`, gravity `g`, and output lanes. Use the units and ranges of the scalar function.
- **Result:** Each output lane holds its scalar discharge value or error, in the input number type.
- **Errors:** A list length differs from the output length. No output is written in this case. A scalar error affects only its own lane.
- **Method:** Calls the scalar function for each lane, in groups of at most 64. The result has the same bits as the scalar result. Empty lists succeed.
**Call:** `rectangular_weir_discharge_batch<T: Float>(width: &[T], head: &[T], cd: &[T], g: &[T], output: &mut [Result<T, Error>]) -> Result<(), BatchError>`
**Example:** `rectangular_weir_discharge_batch(&[2.0], &[0.5], &[0.62], &[9.81], &mut [Ok(0.0_f64)]).unwrap();`


### `broad_crested_weir_discharge_batch`

**In plain words:** Tells you how much water flows over each broad-crested weir in a list.

- **Inputs:** Equally sized lists of `width`, `head`, caller coefficient `cd`, gravity `g`, and output lanes. Use the units and ranges of the scalar function.
- **Result:** Each output lane holds its scalar discharge value or error, in the input number type.
- **Errors:** A list length differs from the output length. No output is written in this case. A scalar error affects only its own lane.
- **Method:** Calls the scalar function for each lane, in groups of at most 64. The result has the same bits as the scalar result. Empty lists succeed.
**Call:** `broad_crested_weir_discharge_batch<T: Float>(width: &[T], head: &[T], cd: &[T], g: &[T], output: &mut [Result<T, Error>]) -> Result<(), BatchError>`
**Example:** `broad_crested_weir_discharge_batch(&[2.0], &[0.5], &[0.62], &[9.81], &mut [Ok(0.0_f64)]).unwrap();`


### `batch_kernel`

**In plain words:** Tells you which method the batch functions use.

- **Inputs:** No inputs.
- **Result:** The text `scalar`.
- **Errors:** This function does not fail.
- **Method:** Returns the name of the current batch method.
**Call:** `batch_kernel() -> &'static str`
**Example:** `assert_eq!(ricemath_fluid_channel::batch_kernel(), "scalar");`

## Errors

All functions that can fail return `Result<_, Error>`. These are the input rules:

- All numeric inputs must be finite.
- Section widths and diameters must be positive.
- Trapezoid side slopes can be zero. Triangle side slopes must be positive.
- Depth must be positive. Depth must not be more than the diameter of a circle.
- Gravity, roughness, Chezy coefficients, Manning unit factors and weir discharge coefficients must be positive.
- Weir head and culvert discharge can be zero.
- V-notch angles must be between zero and π.
- Uniform discharge calls accept a zero bed slope. Normal-depth calls need a positive slope and a positive discharge.
- Energy, momentum, Froude, friction-slope and GVF-slope calls accept a zero discharge.
- Critical, alternate, sequent, jump-loss and step calculations need a positive discharge.
- GVF bed slopes and culvert bed slopes can be negative.
- Direct steps need at least one step.

The [specs](https://github.com/ricemath/ricemath-fluid-channel/blob/main/spec/) and the rustdoc of each function give the argument order and the full domains.

The `Error` type is non-exhaustive. It implements `Display` and `core::error::Error`. It has these variants:

- `InvalidInput { name, reason }`: a value is not finite, or an argument is outside its physical domain. The checks run before the calculation, in the documented order. The error names the first argument that fails.
- `OutOfRange { name, reason }`: the inputs are valid, but they are outside the range of the method. An example is a standard step in the wrong direction for its critical-flow branch.
- `NoValue { reason }`: there is no finite result. Examples are overflow, a circular discharge that cannot occur, no alternate, sequent or standard-step root, and a zero GVF or direct-step denominator.
- `NoConvergence { reason }`: an inverse solver gets to its iteration limit.

## Number types

Each function has four number forms. `name` takes `f64`; `name_f32` takes `f32` and rounds once when converting the result. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio result is exact when the function is made only from addition, subtraction, multiplication and division with no rounding step; other ratio forms return an `f64` result. A 64-bit integer that `f64` cannot hold exactly is an error. The complete list is in `docs/number-forms.tsv`.

For example, `manning_discharge(...)` returns `f64`, `manning_discharge_f32(...)` returns `f32`, `manning_discharge_u(...)` takes measured inputs, and `manning_discharge_ratio(...)` takes exact inputs.

The functions are generic over the sealed `Float` trait. `Float` is implemented for `f32` and `f64`. Select the type with a suffix, for example `3.0_f32`. Use the same type for all inputs of a call. The crate allocates no memory. All transcendental math goes through `libm`.

The public `Float` trait also gives the methods below, for `f32` and `f64`. These methods accept special number values and return values directly, without an `Error`.

### `from_f64`

**In plain words:** Changes a number stored as `f64` to the number type used by your calculation.

**Call:**

```rust
fn from_f64(v: f64) -> Self
```

**Inputs:**

- `v`: type `f64`; unit as given. An `f64` number. Limits: any value, including infinity and NaN; units stay the same.

**Result:** `Self`. The value as `f32` or `f64`; conversion to `f32` can round it.

**Errors:**

- None. This function returns no `Error`. A value too large for `f32` becomes infinity.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x: f32 = Float::from_f64(0.1);
    println!("{x}");
    Ok(())
}
```

```text
0.1
```

**Method:** The library uses a Rust number conversion.

### `to_f64`

**In plain words:** Changes your number to `f64` so you can use it with other calculations.

**Call:**

```rust
fn to_f64(self) -> f64
```

**Inputs:**

- `self`: type `Self`; unit same as the value. Any `f32` or `f64` value. Limits: units stay the same.

**Result:** `f64`. The same value as `f64`, with no rounding for finite input.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::to_f64(0.5_f32);
    println!("{x}");
    Ok(())
}
```

```text
0.5
```

**Method:** The library widens the number to `f64`.

### `abs`

**In plain words:** Gives the size of a number without its minus sign. Use it when only the distance from zero matters.

**Call:**

```rust
fn abs(self) -> Self
```

**Inputs:**

- `self`: type `Self`; unit same as the value. Any number. Limits: any unit.

**Result:** `Self`. The size without a sign, in the same units.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::abs(-2.5_f64);
    println!("{x}");
    Ok(())
}
```

```text
2.5
```

**Method:** The library clears the sign bit.

### `min`

**In plain words:** Chooses the smaller of two numbers.

**Call:**

```rust
fn min(self, other: Self) -> Self
```

**Inputs:**

- `other`: type `Self`; unit same as the value. Any numbers with the same units.

**Result:** `Self`. The smaller value; it returns `other` if the values compare equal or either is NaN.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::min(2.0_f64, 3.0);
    println!("{x}");
    Ok(())
}
```

```text
2
```

**Method:** The library compares the two numbers.

### `max`

**In plain words:** Chooses the larger of two numbers.

**Call:**

```rust
fn max(self, other: Self) -> Self
```

**Inputs:**

- `other`: type `Self`; unit same as the value. Any numbers with the same units.

**Result:** `Self`. The larger value; it returns `other` if the values compare equal or either is NaN.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::max(2.0_f64, 3.0);
    println!("{x}");
    Ok(())
}
```

```text
3
```

**Method:** The library compares the two numbers.

### `sqrt`

**In plain words:** Finds the positive side length of a square from its area. You can also use it with numbers that have no unit.

**Call:**

```rust
fn sqrt(self) -> Self
```

**Inputs:**

- `self`: type `Self`; unit same as the value. 0 or more for a real result. Limits: any number is accepted.

**Result:** `Self`. The square root; its unit is the square root of the input unit.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::sqrt(2.0_f64);
    println!("{x}");
    Ok(())
}
```

```text
1.4142135623730951
```

**Method:** The library calls the square root function in `libm`.

### `cbrt`

**In plain words:** Finds the side length of a cube from its volume. Negative numbers are allowed too.

**Call:**

```rust
fn cbrt(self) -> Self
```

**Inputs:**

- `self`: type `Self`; unit same as the value. Any number.

**Result:** `Self`. The cube root; its unit is the cube root of the input unit.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::cbrt(27.0_f64);
    println!("{x}");
    Ok(())
}
```

```text
3
```

**Method:** The library calls the cube root function in `libm`.

### `powf`

**In plain words:** Raises a number to a power. Use it when a relation needs a power that is not a whole number.

**Call:**

```rust
fn powf(self, p: Self) -> Self
```

**Inputs:**

- `self`: type `Self`; unit same as the value. The base. Limits: any number.
- `p`: type `Self`; unit none. The power. Limits: any number without unit.

**Result:** `Self`. The base raised to `p`; its unit is the input unit raised to `p`.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::powf(2.0_f64, 0.5);
    println!("{x}");
    Ok(())
}
```

```text
1.4142135623730951
```

**Method:** The library calls the power function in `libm`.

### `asin`

**In plain words:** Finds an angle when you know its sine. The sine is the opposite side divided by the longest side of a right triangle.

**Call:**

```rust
fn asin(self) -> Self
```

**Inputs:**

- `self`: type `Self`; unit same as the value. No unit. Limits: from -1 to 1 for a real angle; any number is accepted.

**Result:** `Self`. An angle in radians from -pi/2 to pi/2 for input in range.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::asin(0.5_f64);
    println!("{x}");
    Ok(())
}
```

```text
0.5235987755982989
```

**Method:** The library calls the inverse sine function in `libm`.

### `tan`

**In plain words:** Finds the rise divided by the horizontal reach for an angle.

**Call:**

```rust
fn tan(self) -> Self
```

**Inputs:**

- `self`: type `Self`; unit same as the value. Angle in radians. Limits: any number is accepted.

**Result:** `Self`. The tangent, a number without unit.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::tan(0.5_f64);
    println!("{x}");
    Ok(())
}
```

```text
0.5463024898437905
```

**Method:** The library calls the tangent function in `libm`.

### `hypot`

**In plain words:** Finds the length of the longest side of a right triangle from the other two sides.

**Call:**

```rust
fn hypot(self, other: Self) -> Self
```

**Inputs:**

- `other`: type `Self`; unit same as the value. Any numbers with the same units.

**Result:** `Self`. The longest side length, in the same units.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::hypot(3.0_f64, 4.0);
    println!("{x}");
    Ok(())
}
```

```text
5
```

**Method:** The library calls the hypotenuse function in `libm` without first squaring both inputs.

### `is_nan`

**In plain words:** Checks if a calculation gave a value that is not a number.

**Call:**

```rust
fn is_nan(self) -> bool
```

**Inputs:**

- `self`: type `Self`; unit same as the value. Any number. Limits: any unit.

**Result:** `bool`. `true` for NaN; `false` for all other values.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::is_nan(f64::NAN);
    println!("{x}");
    Ok(())
}
```

```text
true
```

**Method:** The library checks the number type for NaN.

### `is_finite`

**In plain words:** Checks if a number is usable as a finite value.

**Call:**

```rust
fn is_finite(self) -> bool
```

**Inputs:**

- `self`: type `Self`; unit same as the value. Any number. Limits: any unit.

**Result:** `bool`. `true` if the value is neither infinity nor NaN; otherwise `false`.

**Errors:**

- None. This function returns no `Error`.

**Example:**

```rust
use ricemath_fluid_channel::{Error, Float};

fn main() -> Result<(), Error> {
    let x = Float::is_finite(f64::INFINITY);
    println!("{x}");
    Ok(())
}
```

```text
false
```

**Method:** The library checks whether the value is finite.

## Numbers with an uncertainty

`uncertain_gvf::direct_step_length_u` accepts measured section dimensions, flow inputs
and two endpoint depths, with an exact step count. Its value and standard deviation
are lengths. Checked numerical slopes propagate independent input deviations; the
nominal value preserves the plain direct-step result's bits. See the
[method](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/methods/gvf.md#direct_step_length_u)
and the Rust API example. `profile_class` returns a discrete class, so it has no
standard-deviation form.

If an input has a known standard deviation, give a measured number (value, `std_dev`) for each input, in the order of the plain function. The value of the result has the same bits as the plain result. Without it, nothing changes.

```rust,ignore
// Plain call.
let area = flow_area(Section::Rectangular { width: 3.0 }, 0.5)?;
// Uncertain call: the result is 1.5 with std_dev 0.03.
let r = flow_area_u(Section::Rectangular { width: Measured::exact(3.0) }, Measured::new(0.5, 0.01)?)?;
```

The measured number type is shared by the ricemath libraries (crate ricemath-core), so a measured value of one library goes into another with no conversion. The [guide](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows warnings, unavailable outputs and correlated inputs.

## Accuracy

We compared the results of the crate with results from a slow, exact calculation. That calculation uses 100 digits. A second, independent calculation checked the first one.

- [The validation report](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/validation-report.json) lists each function that has reference rows. For each function and number type it gives the rows, the rows that must give an error, the rows that were also compared with a second method, and the largest error in units of the machine epsilon.
- We also compared 998 `f64` rows and 954 `f32` rows with the textbook forms in the numpy and scipy packages. Some functions have no such rows.
- Other tests check properties: scaling, steady growth, balances and inverse round trips. See [tests/](https://github.com/ricemath/ricemath-fluid-channel/blob/main/tests/).
- The error is measured in units of machine epsilon times a scale of the row. It is not a percentage and not a count of last-place units.
- The largest error in the report is 13.28 of these units.
- These checks show agreement on the test rows only. They do not show accuracy for all inputs. They do not show agreement with measured data or with another hydraulics package.

## Sources

The formulas are the standard forms of open-channel hydraulics: the geometry of the section, the Froude number, the Manning and Chezy equations, specific energy and specific force, the Belanger relation, the gradually varied flow equation with the direct step and standard step methods, the weir equations and the energy balance of a full culvert barrel. The code was written new from these relations. No code of another library was ported.

The crate has no design-code factor and no coefficient table. The inlet-control equations for culverts are not in this release. The text of V. T. Chow, *Open-Channel Hydraulics* (McGraw-Hill, 1959), and of the FHWA culvert manual HDS-5 was not read. Both are named as the sources of the relations only.

[PROVENANCE.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/PROVENANCE.d/_frame.md) gives the sources, their licences and the citation table, with the column that says whether each source was read.

## Release notes

The newest release is first. [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-channel/blob/main/CHANGELOG.md) has the full list.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `rectangular_weir_discharge_batch` and `broad_crested_weir_discharge_batch` compute many weirs in one call. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
- No change to the other functions or their results.

### 0.1.1 (2026-12-08)

- The Rust crate has the same functions as 0.1.0.
- The version number is now the same in the Rust, Python and JavaScript packages.

### 0.1.0 (2026-12-08)

The first release of the crate.

- Sections: rectangle, symmetric trapezoid, triangle and part-full circle, with `flow_area`, `wetted_perimeter`, `top_width`, `hydraulic_radius` and `centroid_depth`.
- Critical flow: `froude_number` and `critical_depth`.
- Uniform flow: `manning_discharge`, `chezy_discharge`, `critical_slope`, `normal_depth`, `chezy_normal_depth`, `manning_roughness`, `chezy_coefficient` and `mean_boundary_shear_stress`.
- Energy and hydraulic jump: `specific_energy`, `alternate_depth`, `minimum_specific_energy`, `energy_discharge`, `max_discharge_at_energy`, `specific_force`, `sequent_depth` and `jump_head_loss`.
- Gradually varied flow: `friction_slope`, `gvf_slope`, `direct_step_length`, `profile_class`, `standard_step_depth` and `standard_step_profile`.
- Weirs: rectangular, V-notch, broad-crested and trapezoidal discharge, and the head of each. You give the weir coefficient.
- Culverts under outlet control with a full barrel: `culvert_full_flow_loss`, `culvert_outlet_control_headwater`, `culvert_full_flow_discharge` and `culvert_outlet_control_discharge`. There are no inlet-control equations and no coefficient tables.
- The functions work in `f32` and `f64`. The crate runs without the standard library (`no_std`), allocates no memory, uses no `unsafe` code in the default build (the optional feature `simd` uses it in `src/simd/` only) and has `libm` as its only dependency.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-channel/issues).

The [bibliography](https://github.com/ricemath/ricemath-fluid-channel/blob/main/docs/bibliography/README.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-channel/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
