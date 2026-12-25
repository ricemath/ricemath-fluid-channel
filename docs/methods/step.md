# Methods: step

## standard_step_depth

Calculates: the depth at the next station, `dx` away from a known depth.

Equation: `E2 - dx Sf2 / 2 = E1 + dx Sf1 / 2 - S0 dx`, with `E = y + V^2 / (2 g)` and `Sf` from Manning's equation.

Steps: `dx` must be finite and not 0. `yc = critical_depth`; the flow is subcritical when the depth is above `yc`; subcritical flow needs `dx > 0`, supercritical `dx < 0` (else `OutOfRange` for `dx`). The right side `rhs = E1 + dx Sf1 / 2 - S0 dx` is found; `f(y) = E(y) - dx Sf(y) / 2` is solved for `f(y) = rhs` on the same side of `yc`. If `f(yc) > rhs` there is no root (`NoValue`). Subcritical: bracket `[yc, 2 yc]` growing up, or `[yc, D]` for a circle (`NoValue` when `f(D) < rhs`); supercritical: `[yc / 2, yc]` growing down.

Source: the energy equation of the standard step method; the textbook was not read (gap).

## standard_step_profile

Calculates: the depth at each of a list of stations.

Steps: the stations must be finite, not empty, not 0, of one sign, and growing in absolute value (else `InvalidInput` for `stations`); the output slice must have the same length (else `InvalidInput` for `depths`). For each station the depth is `standard_step_depth` from the previous depth with `dx = x - previous`, starting at station 0 with the given depth.

Source: repeated use of the standard step method; the textbook was not read (gap).
