# ricemathfluidchannel (R)

Open-channel water depth, flow and surface profiles in R. Every function calls the ricemath fluid
channel C library; the package computes no number itself.

## Install

Build the C library first, then install the package from this folder:

```sh
cargo build --release -p ricemath-fluid-channel-capi
R CMD INSTALL r
```

## Functions

A section comes from a `section_` helper; a call takes plain numbers and returns a plain number.

```r
library(ricemathfluidchannel)
section <- section_rectangular(width = 3)
flow_area(section, 0.5)                         # 1.5
manning_discharge(section, 1, 0.013, 0.001, 1)  # flow in m^3/s
flow_area(section, 0.5, single = TRUE)          # single precision
```

The C library rejects a bad input. The function then stops with an error of class
`fluidchannel_error`; the message names the input.

## Uncertain numbers

A number type of your own can go in place of any plain scalar, or in a field of a section,
culvert or reach, with no change to the other arguments. The package imports no number package.
The type is an S3 class with three small methods and the operators `+`, `-` and `*`:

- `fc_nominal(x)` returns the nominal value.
- `fc_std_dev(x)` returns the standard deviation.
- `fc_covariance(x, y)` (optional) returns the covariance of two objects.

```r
flow_area(section, 0.5)        # plain call: 1.5, a plain number
flow_area(section, depth)      # uncertain call: depth is an object of your class
```

The first call is the plain call. The second gives an object of your class. Its nominal value
equals the plain result bit for bit. Its deviation uses the derivative of the C library, and the
same object in two calls keeps its correlation, so `a - b` has the deviation of the combined
derivative. The plain calls above do not change: no signature, error message, return type or
result bit differs, and plain numbers never reach the uncertain code.

- A deviation that is negative, infinite or NaN stops with an error that names `std_dev`.
- An uncertain element in a vector (such as `stations`) is a type error of class
  `fluidchannel_type_error`.
- An input at a limit or a corner gives a warning of class `near_limit`; its field `input` names
  the input and the result keeps its uncertainty.
- A function with one result that the C library cannot give at that point stops with a
  `fluidchannel_error` that names the input.
- `direct_step_length`, `profile_class` and `standard_step_profile` take plain numbers only.

## Tests

```sh
Rscript -e 'library(testthat); library(ricemathfluidchannel); test_dir("r/tests/testthat")'
```
