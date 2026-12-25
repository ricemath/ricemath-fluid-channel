# pyrmathfluidchannel: notes for Python users

## Number types

Give numbers as `float` or `int` values.
Each scalar function returns a Python `float`.
A string or `None` is not a number and raises an exception.

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3, kind=channel.SectionKind.RECTANGULAR)
assert channel.flow_area(section, 1) == 3.0
```

## The binary32 forms

Each function has a second form with the suffix `_f32`, such as `flow_area_f32`.
It rounds the inputs to binary32 and calculates in binary32.
It returns the binary32 result as a Python `float`.

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0)
assert channel.flow_area(section, 0.1) != channel.flow_area_f32(section, 0.1)
```

## Sequences and buffers

`direct_step_length` takes `depths` as a pair: the start depth and the end depth.
`standard_step_profile` takes `stations` as a sequence, such as a list, a tuple or an `array`.
It writes the results into `depths`, so give a list of the same length.
An `array`, a `memoryview` or a tuple as `depths` raises an exception.
On an error, `depths` does not change.
Do not give `stations` as `bytes`, because the two backends read bytes differently.
The package does not need NumPy.

```python
import array

import pyrmathfluidchannel as channel

section = channel.Section(width=3.0)
reach = channel.Reach(discharge=2.0, n=0.03, slope=0.001, k=1.0, g=9.80665)
stations = array.array("d", [10.0, 20.0])
depths = [0.0] * len(stations)
assert channel.standard_step_profile(section, reach, 1.2, stations, depths) is None
assert all(depth > 0.0 for depth in depths)
```

## Step counts

Give `steps` as an `int` from 1 to 4294967295.
The `ctypes` layer does not check this range.
There, a negative value can become a very large count.
The call can then run for a very long time.
Check the value before the call.

## NaN and infinity

A NaN or infinite input raises `InvalidInputError`.
In an `_f32` form, a value too large for binary32 becomes infinite and raises the same error.
A result that is not finite raises `NoValueError`.

```python
import math

import pyrmathfluidchannel as channel

try:
    channel.flow_area(channel.Section(width=3.0), math.nan)
except channel.InvalidInputError as error:
    assert error.name == "depth"
else:
    raise AssertionError("no exception")
```

## Exceptions

A failed calculation raises a subclass of `FluidChannelError`.
The error has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`status` is the status code of the C library.
`kind` is the low byte of `status`.
`position` counts the C parameters from zero, or is `None`.

| Exception | `kind` | Rust `Error` variant | Also a subclass of |
|---|---|---|---|
| `InvalidInputError` | 1 | `InvalidInput` | `ValueError` |
| `OutOfRangeError` | 2 | `OutOfRange` | `ValueError` |
| `NoValueError` | 3 | `NoValue` | `ArithmeticError` |
| `NoConvergenceError` | 4 | `NoConvergence` | `ArithmeticError` |
| `NullPointerError` | 5 | none (C library) | `ValueError` |
| `PanicError` | 6 | none (C library) | `ArithmeticError` |
| `UnknownError` | 7 or more | none | `Exception` |

An argument of the wrong type or size can raise an exception that is not a `FluidChannelError`.
The class of that exception depends on the backend.
The pyo3 module can raise `TypeError` or `OverflowError`.
The `ctypes` layer can raise `ctypes.ArgumentError`, which is not a `TypeError`.

```python
import pyrmathfluidchannel as channel

try:
    channel.flow_area(channel.Section(width=3.0), -1.0)
except ValueError as error:
    assert isinstance(error, channel.FluidChannelError)
    assert error.kind_name == "invalid_input"
else:
    raise AssertionError("no exception")
```

## Arguments and records

You can give each function argument by position or by name.
Function arguments have no defaults.
`Section`, `Reach` and `Culvert` are frozen dataclasses, and each field has the default zero.
A zero `kind` is `SectionKind.RECTANGULAR`, and a zero `barrel` is `Barrel.CIRCULAR`.

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0)
assert section.kind == channel.SectionKind.RECTANGULAR
assert channel.flow_area(depth=1.0, section=section) == 3.0
```

## Threads and the GIL

Both backends release the GIL during the calculation.
Thus threads can run calculations at the same time.
Give each concurrent `standard_step_profile` call its own `depths` list.

## Which backend is in use

The package uses the compiled pyo3 module when it can import it.
If not, it uses the `ctypes` layer over the C library.
`BACKEND` is `"pyo3"` or `"ctypes"`.
`__version__` comes from the C library.

```python
import pyrmathfluidchannel as channel

assert channel.BACKEND in ("pyo3", "ctypes")
print(channel.BACKEND, channel.__version__)
```

## Differences from the Rust API

- A Python `Section` is one record with a `kind` field. The Rust `Section` is an enum.
- A Python `Culvert` holds all dimensions and a `barrel` code. The Rust `Culvert` holds a `Barrel` enum.
- Rust selects `f32` or `f64` by type. Python uses the `_f32` suffix.
- Rust returns a `Result`. Python raises an exception.
- `profile_class` returns a `float` index from 0 to 11, not a Rust enum.
- The index order is M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3.

The package does not convert units.
Use one consistent system of units in each call.
The [Python document](python.md) lists the arguments of each function.

## Uncertain numbers
- Give your own number type (with `nominal` and `std_dev` attributes) in place of a scalar argument.
- Plain calls do not change.
- The [Python document](python.md) shows plain and uncertain calls side by side.

## Source package and free-threaded Python

The source package holds the Rust sources, and `pip` builds it with Rust and maturin; it holds no built C library, because the pyo3 module file keeps every C function and the ctypes layer loads that file as its last choice.
The wheel for free-threaded Python 3.14t is built with `--no-default-features --features free-threaded`, which turns off the abi3 feature and declares that the module does not need the GIL.
Both are built by `.github/workflows/wheels.yml` as the jobs `sdist` and `freethreaded`; their artifacts are named `extra-...`, so the `publish` job does not upload them.
