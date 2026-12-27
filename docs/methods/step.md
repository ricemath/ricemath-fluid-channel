# Methods: step

## standard_step_depth

Calculates: the depth at the next station, `dx` away from a known depth.

Equation: `E2 - dx Sf2 / 2 = E1 + dx Sf1 / 2 - S0 dx`, with `E = y + V^2 / (2 g)` and `Sf` from Manning's equation.

Steps: `dx` must be finite and not 0. `yc = critical_depth`; the flow is subcritical when the depth is above `yc`; subcritical flow needs `dx > 0`, supercritical `dx < 0` (else `OutOfRange` for `dx`). The right side `rhs = E1 + dx Sf1 / 2 - S0 dx` is found; `f(y) = E(y) - dx Sf(y) / 2` is solved for `f(y) = rhs` on the same side of `yc`. If `f(yc) > rhs` there is no root (`NoValue`). Subcritical: bracket `[yc, 2 yc]` growing up, or `[yc, D]` for a circle (`NoValue` when `f(D) < rhs`); supercritical: `[yc / 2, yc]` growing down.

Source: `hecras2020`, Chapter 2, energy equation, p. 2-2, and friction loss, p. 2-9 (PDF page 31), supplied by the planner on 2026-12-26 (indirect reading). The implementation uses unit velocity-head coefficients, a prismatic section, and the arithmetic mean of the endpoint Manning friction slopes.

The sign convention is distance positive upstream. Then `z2-z1 = S0 dx`, and the signed energy balance is `z2+E2 = z1+E1 + dx (Sf1+Sf2)/2`. Substitution and rearrangement give `E2 - dx Sf2/2 = E1 + dx Sf1/2 - S0 dx`, matching the code. Negative `dx` reverses the energy-loss direction. Every energy term has length units; both slopes are dimensionless.

The caller selects the branch through the starting depth. Positive `dx` is required for subcritical flow and negative `dx` for supercritical flow; zero `dx` is invalid. At exactly critical starting depth the code selects the supercritical branch. All inputs are finite, discharge, `n`, `k`, `g` and depth are positive, and the section must be valid. The solve stays between the critical depth and the circle diameter on the subcritical circular branch. An unavailable branch root gives `NoValue`; invalid inputs, a wrong step direction, and exhausted refinement give the documented `InvalidInput`, `OutOfRange`, and `NoConvergence` errors.

## standard_step_profile

Calculates: the depth at each of a list of stations.

Steps: the stations must be finite, not empty, not 0, of one sign, and growing in absolute value (else `InvalidInput` for `stations`); the output slice must have the same length (else `InvalidInput` for `depths`). For each station the depth is `standard_step_depth` from the previous depth with `dx = x - previous`, starting at station 0 with the given depth.

Source: repeated use of the signed energy equation in `standard_step_depth`, from `hecras2020`, Chapter 2, p. 2-2 and friction loss p. 2-9 (PDF page 31), supplied by the planner on 2026-12-26 (indirect reading). Starting at station zero, each interval is `dx = current_station - previous_station`; its starting depth is the previous solved depth. Thus every adjacent pair satisfies the same endpoint energy balance and arithmetic-mean friction loss. Stations are measured positive upstream, and their values are cumulative, not step lengths.

Definition: validate the reach and starting geometry, then require a nonempty finite station slice, nonzero stations of one sign with strictly increasing absolute values, and an output slice of equal length. Iterate stations in order, write each solved depth, and use it as the next starting depth. A later step failure propagates its error; earlier written depths remain. A station or length error is `InvalidInput`. Step direction and branch errors are those of `standard_step_depth`. The method allocates no memory.
