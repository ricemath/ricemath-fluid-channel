# Methods: critical

## froude_number

Calculates: the Froude number `Fr = V / sqrt(g A / T)` of a section at a depth (no unit).

Equation: `V = Q / A`, `Fr = V sqrt(T / (g A))`. `Q` is the discharge (volume per time), `A` the flow area (length squared), `T` the top width (length), `g` the gravity (length per time squared).

Steps: the geometry of the section at the depth gives `A` and `T`; then `V = Q / A`; the result is `V * sqrt(T / (g A))`.

Range and errors: the section and the depth as in `flow_area`; the discharge must be finite and 0 or more; `g` finite and above 0. A wrong input gives `InvalidInput`; a result that is not finite gives `NoValue`.

Definition: this is the definition of the Froude number of open-channel flow, with the mean depth `A / T`.

## critical_depth

Calculates: the depth at which `Fr = 1` for a discharge (length).

Equation: `Q^2 T = g A^3`.

Steps: the discharge and `g` must be above 0. A rectangle uses `c = cbrt(q / sqrt(g))` with `q = Q / b`, and the depth is `c^2`. A triangle uses `u = Q / (z sqrt(g / 2))` and the depth is `u^0.4`. A trapezoid starts from the rectangle depth of its bottom width: if `Fr^2 < 1` there, the bracket is `[y0 / 2, y0]` and grows down, else `[y0, 2 y0]` and grows up; the private bracketing solver finds the root of `Fr^2 = 1` (the Froude number falls as depth grows, so the root is single). A circle starts at half the diameter: below it the bracket is `[D / 4, D / 2]` and grows down, else `[D / 2, D]`. A depth that is not above 0 gives `NoValue`.

Range and errors: the section must be valid; discharge and `g` above 0; `InvalidInput` for a bad input, `NoValue` when the solver finds no root.

Derivation: start from `Fr = V sqrt(T / (g A))` with `V = Q / A` (see `froude_number`) and set `Fr = 1`; squaring gives `Q^2 T / (g A^3) = 1`, that is `Q^2 T = g A^3`. Rectangle: `A = b y`, `T = b`, so `q^2 = g y^3` and `y = (q^2 / g)^(1/3)`; the code writes this as `c^2` with `c^3 = q / sqrt(g)`. Triangle: `A = z y^2`, `T = 2 z y`, so `2 z y Q^2 = g z^3 y^6`, `y^5 = 2 Q^2 / (g z^2)`, and `y = (u^2)^(1/5) = u^0.4` with `u^2 = 2 Q^2 / (g z^2)`. Trapezoid and circle have no closed form; the code solves the same equation by bracketing.
