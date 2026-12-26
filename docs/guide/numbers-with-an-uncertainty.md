# Numbers with an uncertainty

Use this page when an input is a measurement and you know how far it can be wrong. Every call in the other guides stays as it is. This page adds a second way to call the same functions.

## When to use it

Use it when you can give a standard deviation (`std_dev`) for an input, for example a depth read from a gauge. The result then has its own `std_dev`. If you have no such number, use the plain call and ignore this page.

`std_dev` has the unit of its input. For a temperature it is a difference. A `std_dev` of 0 means the input is exact. A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`.

The library finds the result `std_dev` from the slope of the result with respect to each input. It is a first order method: it is good when the `std_dev` values are small against the size of the input. It is not a Monte Carlo run and it does not give a range with a probability.

## Without uncertainty nothing changes

The plain call keeps its name, arguments, types, error messages and result bits. It is not slower. It has no new argument. You install nothing more. A program that never uses uncertainty needs no change.

## The same call, plain and uncertain

To move from plain to uncertain, give one measured number (value, `std_dev`) for each input, in the order of the plain function. The value of the uncertain result has the same bits as the plain result.

**Rust: plain call**

```rust
use ricemath_fluid_channel::section::{Section, flow_area};

fn main() {
    let area = flow_area(Section::Rectangular { width: 3.0_f64 }, 0.5).unwrap();
    println!("plain: {area:.4}");
}
```

**Rust: uncertain call**

```rust
use ricemath_fluid_channel::section::{Section, flow_area_u};
use ricemath_fluid_channel::uncertain::Measured;

fn main() {
    let width = Measured::exact(3.0_f64);
    let depth = Measured::new(0.5, 0.01).unwrap();
    let r = flow_area_u(Section::Rectangular { width }, depth).unwrap();
    println!("uncertain: {:.4} +/- {:.4}", r.value, r.std_dev);
}
```

Output of the two programs:

```text
plain: 1.5000
uncertain: 1.5000 +/- 0.0300
```

**Python: plain call**

```python
plain = channel.flow_area(section, 0.5)  # 1.5, a float
```

**Python: uncertain call**

```python
measured = channel.flow_area(section, Depth(0.5, 0.01))  # Depth is your number type
```

**Java: plain call and measured call**

```java
// Plain call.
double area = FluidChannel.flowArea(Section.rectangle(3.0), 0.5);
// Measured call: same method name, same argument order.
UncertainResult r = FluidChannel.flowArea(
        MeasuredSection.rectangle(Measured.exact(3.0)), new Measured(0.5, 0.01));
```

Output:

```text
plain: 1.5000 m^2
measured: 1.5000 m^2, std dev 0.0300 m^2
```

**C#: plain call and measured call**

```csharp
// Plain call.
double area = FluidChannel.FlowArea(Section.Rectangle(3.0), 0.5);
// Measured call: same method name, same argument order.
MeasuredResult r = FluidChannel.FlowArea(
    MeasuredSection.Rectangle(Measured.Exact(3.0)), new Measured(0.5, 0.01));
// r.Value, r.StdDev, r.Gradient, r.Warnings
```

In JavaScript, Perl and MATLAB the library treats the inputs as independent. In the other languages you can give correlations (see below).

## How a warning looks

An input gives the warning `near_limit` when its nominal value plus or minus 2 `std_dev` leaves its range. You get the full result and a warning that names the input. It is not a failure and it is never silent. A nominal value outside the range is an error, as in the plain call.

```rust
use ricemath_fluid_channel::section::{Section, flow_area_u};
use ricemath_fluid_channel::uncertain::Measured;

fn main() {
    let diameter = Measured::exact(1.0_f64);
    let depth = Measured::new(0.99, 0.01).unwrap();
    let r = flow_area_u(Section::Circular { diameter }, depth).unwrap();
    let w = r.warning.unwrap();
    println!("{:.4} +/- {:.4}", r.value, r.std_dev);
    println!("warning: near_limit on {}", w.input);
}
```

```text
0.7841 +/- 0.0020
warning: near_limit on depth
```

Python gives a `NearLimitWarning`. Java returns the warning in `warnings()`. C# returns it in `Warnings`. Other languages give the warning in their own warning field or message.

Some functions change their formula at a point, called a seam. If your nominal value is within 2 `std_dev` of a seam, the library compares the two sides. When the value step across the seam is small (a corner), you get the result with the `near_limit` warning, and the larger `std_dev` of the two sides is given. The result is never smaller than the safe value.

## When an output is unavailable

When the value jumps across a seam, the result of that output is unavailable. You get the reason. Other outputs of the same call stay normal. A function with one output gives an error with the reason.

What to do: move the input away from the seam, measure it more precisely, or use the plain call at the nominal value and judge the risk yourself. The library never gives a wrong `+/-`.

## Inputs that depend on each other

By default the inputs count as independent. If two inputs share a cause, for example two lengths read with the same tape, give a correlation matrix (identity when none is given). The variance of the result is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. Here g is the slope of the result with respect to input i, u is the `std_dev` of that input and r is the correlation matrix. The `_propagate` forms take arrays of values and `std_dev` values and an optional correlation matrix.

## Limits of the method

- The method is first order. A large `std_dev` against the size of the input can make the result `std_dev` too small or too large.
- The result is a `std_dev`, not a confidence interval.
- Each function page in [the function list](../pages/functions.md) names the limits that give a warning and the jumps where an output is unavailable. A function that is not in that list takes plain numbers only.

Go back to the [guide index](index.md).

## Shared type

The measured number, the result with its warning and the unavailable output are types of the ricemath-core crate that all ricemath libraries share. A `Measured` value from one ricemath library goes into a `_u` function of this library with no conversion. `Measured::from_fraction` makes an input with no uncertainty from an exact fraction.
