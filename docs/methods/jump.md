# Methods: jump

## specific_force

Calculates: the momentum function `M = Q^2 / (g A) + A ybar` (length cubed).

Steps: `A` and the first moment `A ybar` (the area times the depth of the centroid) from the geometry; the result is `Q / A * Q / g + A ybar`.

Definition: the specific force (momentum function) is defined by this sum.

## sequent_depth

Calculates: the depth on the other side of a hydraulic jump.

Steps: a rectangle uses `F^2 = V^2 / (g y)` and `y2 = 4 F^2 y / (sqrt(1 + 8 F^2) + 1)`. Other sections find `yc`, then the root of `M(y) = M(depth)`: above `yc` in `[yc / 2, yc]` growing down; at or below `yc` in `[yc, D]` for a circle (`NoValue` when `M(D) < M(depth)`) or in `[yc, 2 yc]` growing up.

Derivation: take the momentum balance of a control volume across the jump, with hydrostatic pressure, no wall friction and the same discharge: `rho Q (V2 - V1) = rho g (A1 ybar1 - A2 ybar2)`. With `V = Q / A` this is `M1 = M2`. For a rectangle `M = q^2 / (g y) + y^2 / 2`; then `M1 = M2` gives `y2^2 + y1 y2 - 2 y1^2 F1^2 = 0` with `F1^2 = q^2 / (g y1^3)`, so `y2 = y1 (sqrt(1 + 8 F1^2) - 1) / 2`; multiplying by `sqrt(1 + 8 F1^2) + 1` gives the code's form without a loss of digits. Other sections: `M` has one minimum at `yc`, so one depth on each side shares a value of `M`.

## jump_head_loss

Calculates: the energy lost in the jump, `E(lower) - E(upper)`.

Steps: `y2 = sequent_depth`; a rectangle uses `(hi - lo)^3 / (4 lo hi)`; other sections use the absolute difference of the specific energies at the two depths.

Derivation: for a rectangle `dE = (y1 - y2) + (q^2 / (2 g)) (1 / y1^2 - 1 / y2^2)`. From `M1 = M2`, `q^2 / g = y1 y2 (y1 + y2) / 2`. Substituting, `dE = (y1 - y2) + (y1 + y2)(y2^2 - y1^2) / (4 y1 y2) = (y2 - y1)((y1 + y2)^2 / (4 y1 y2) - 1) = (y2 - y1)^3 / (4 y1 y2)`.
