# Methods: uniform

## manning_discharge

Equation: `Q = (k / n) A R^(2/3) sqrt(S)`. Steps: `c = cbrt(A / P)`; the result is `k / n * A * c^2 * sqrt(S)`. `n`, `k` above 0, slope 0 or more.

Source: Manning's equation; the textbook was not read (gap).

## chezy_discharge

Equation: `Q = C A sqrt(R S)`. Steps: `C * A * sqrt(A / P * S)`. `C` above 0, slope 0 or more.

Source: Chezy's equation; the textbook was not read (gap).

## critical_slope

Calculates: the bed slope at which uniform flow of a discharge has the critical depth. Equation: `Sc = (n Q / (k A R^(2/3)))^2` at `yc`. Steps: `yc = critical_depth`; the geometry at `yc`; `c = cbrt(A / P)`; `u = n Q / (k A c^2)`; the result is `u^2`.

Source: Manning's equation solved for the slope (gap).

## manning_roughness

Calculates: `n = k A R^(2/3) sqrt(S) / Q`. Steps: `k * A * c^2 * sqrt(S) / Q`, `c = cbrt(A / P)`. Manning's equation solved for `n` (gap).

## chezy_coefficient

Calculates: `C = Q / (A sqrt(R S))`. Steps: `Q / (A * sqrt(A / P * S))`. Chezy's equation solved for `C` (gap).

## mean_boundary_shear_stress

Calculates: the mean shear stress on the wet boundary, `tau = rho g R S` (force per area).

Steps: the geometry gives `A` and `P`; the result is `density * g * (A / P) * slope`.

Derivation: in steady uniform flow over a reach of length `L` the water in the reach has weight component along the bed `rho g A L S` (for a small slope). The flow does not accelerate, so the wall friction balances it: `tau P L = rho g A L S`. So `tau = rho g (A / P) S = rho g R S`.
