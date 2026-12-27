# Methods: uniform

## manning_discharge

Equation: `Q = (k / n) A R^(2/3) sqrt(S)`. Steps: `c = cbrt(A / P)`; the result is `k / n * A * c^2 * sqrt(S)`. `n`, `k` above 0, slope 0 or more.

Source: `hecras2020`, Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), as supplied by the planner on 2026-12-26 (indirect reading). The source gives `Q = K sqrt(Sf)` and `K = (k/n) A R^(2/3)`, with `k = 1` in SI and `1.486` in US customary units. Uniform flow sets `Sf = slope`. The code accepts `k` and `n` as inputs, uses `cbrt(R)^2` for the same power, and returns volume/time. All inputs are finite; geometry requires positive depth, and circular depth must not exceed the diameter. Invalid inputs give `InvalidInput`; nonfinite arithmetic gives `NoValue`. Zero slope gives zero discharge.

## chezy_discharge

Equation: `Q = C A sqrt(R S)`. Steps: `C * A * sqrt(A / P * S)`. `C` above 0, slope 0 or more.

Derivation: assume steady uniform flow, a small bed slope `S`, and mean wall shear `tau` over a reach of length `L`. The downslope weight is `rho g A L S`, and the resisting force is `tau P L`. Equating them and dividing by `P L` gives `tau = rho g (A/P) S = rho g R S`. Assume a quadratic resistance law `tau = rho g V^2 / C^2`, which defines the positive Chezy coefficient `C`. Equating the two expressions gives `V^2 = C^2 R S`; selecting the nonnegative speed gives `V = C sqrt(R S)`. Continuity `Q = A V` gives `Q = C A sqrt(R S)`, the implementation with `c = C`.

`C` has units length^(1/2)/time, so the output is volume/time. Geometry requires valid dimensions and positive depth; `c > 0`, `slope >= 0`, all finite. Zero slope gives zero. Invalid inputs give `InvalidInput`; nonfinite results give `NoValue`.

## critical_slope

Calculates: the bed slope at which uniform flow of a discharge has the critical depth. Equation: `Sc = (n Q / (k A R^(2/3)))^2` at `yc`. Steps: `yc = critical_depth`; the geometry at `yc`; `c = cbrt(A / P)`; `u = n Q / (k A c^2)`; the result is `u^2`.

Source: `hecras2020`, Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), supplied by the planner on 2026-12-26 (indirect reading). From `Q = (k/n) A R^(2/3) sqrt(Sf)`, divide by the positive conveyance and square: `Sf = (n Q / (k A R^(2/3)))^2`. Evaluate the geometry at `critical_depth(section, Q, g)` and set uniform-flow bed slope equal to `Sf`. The result is dimensionless and positive. Section dimensions, discharge, `n`, `k`, `g` must be valid and positive; critical-depth errors propagate, and nonfinite slope gives `NoValue`.

## manning_roughness

Calculates: `n = k A R^(2/3) sqrt(S) / Q`. Steps: `k * A * c^2 * sqrt(S) / Q`, `c = cbrt(A / P)`.

Source: `hecras2020`, Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), supplied by the planner on 2026-12-26 (indirect reading). Multiply `Q = (k/n) A R^(2/3) sqrt(S)` by `n/Q` to obtain the implemented inverse. Positive discharge and slope are required; geometry checks the section and positive depth. Invalid arguments give `InvalidInput`, nonfinite arithmetic `NoValue`. The units of `n` match the caller's `k` and length/time system.

## chezy_coefficient

Calculates: `C = Q / (A sqrt(R S))`. Steps: `Q / (A * sqrt(A / P * S))`.

Derivation: start with the force balance `tau P L = rho g A L S` and resistance definition `tau = rho g V^2/C^2`. After cancelling `rho g L`, these give `V^2 = C^2 (A/P) S`. For positive speed and slope, `V = C sqrt(R S)`. Substitute `V = Q/A` and divide by the positive `sqrt(R S)` to obtain `C = Q / (A sqrt(R S))`. This is exactly the implemented inverse, with units length^(1/2)/time.

Geometry requires valid dimensions and positive depth; discharge and slope must be positive and finite. A zero slope or discharge gives `InvalidInput`, rather than a coefficient inferred from an indeterminate or stationary flow. Nonfinite arithmetic gives `NoValue`.

## mean_boundary_shear_stress

Calculates: the mean shear stress on the wet boundary, `tau = rho g R S` (force per area).

Steps: the geometry gives `A` and `P`; the result is `density * g * (A / P) * slope`.

Derivation: in steady uniform flow over a reach of length `L` the water in the reach has weight component along the bed `rho g A L S` (for a small slope). The flow does not accelerate, so the wall friction balances it: `tau P L = rho g A L S`. So `tau = rho g (A / P) S = rho g R S`.
