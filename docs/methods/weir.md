# Methods: weir

Each function takes the discharge coefficient `cd` from the caller; the crate has no table of coefficients. `g` is the gravitational acceleration of the caller. Any consistent unit set works. The checks run first, in the order of the arguments (`InvalidInput` with the name of the argument), and the result goes through `value` (`NoValue` when it is not finite).

## rectangular_weir_discharge

Calculates: the discharge `Q` over a sharp-crested rectangular weir (volume per time).

Equation: `Q = cd (2/3) sqrt(2 g) b H^(3/2)`; `b` crest width (length), `H` head above the crest (length), `cd` dimensionless, `g` length per time squared.

Steps: `width`, `cd`, `g` must be above 0 and `head` at least 0. The code computes `2/3 * cd * width * sqrt(g + g) * (head * sqrt(head))`.

Range and errors: `InvalidInput` for a bad argument; `NoValue` for a result that is not finite. Zero head gives zero.

Source: `usbr2001`, Chapter 2, Section 9, Eqs. (2-17), (2-18), pp. 2-6 and 2-7, as supplied by the planner on 2026-12-26 (indirect reading). For a strip at depth `z` below the surface, the ideal speed is `sqrt(2 g z)`. Integrating `cd b sqrt(2 g z) dz` from zero to `H` gives the factor `2/3`. This agrees in sign, powers and units with the implementation. `cd` remains a caller input.

## v_notch_weir_discharge

Calculates: the discharge over a sharp-crested V-notch.

Equation: `Q = cd (8/15) sqrt(2 g) tan(angle / 2) H^(5/2)`; `angle` the full notch angle (radians), `H` head above the vertex (length).

Steps: `angle` must be finite with `0 < angle < pi`; `head >= 0`; `cd`, `g` above 0. The code computes `8/15 * cd * tan(angle / 2) * sqrt(g + g) * (head * head * sqrt(head))`.

Range and errors: `InvalidInput` (name `angle` for the angle) and `NoValue`. Zero head gives zero.

Derivation: assume horizontal strips discharge independently with ideal speed `sqrt(2 g z)` at depth `z` below the surface, multiplied by the caller's constant `cd`. The full notch angle is `angle`; at that strip the height above the vertex is `H-z`, so the width is `2 (H-z) tan(angle/2)`. Therefore

1. `Q = 2 cd tan(angle/2) sqrt(2 g) integral_0^H (H-z) z^(1/2) dz`.
2. Split the integral into `H integral z^(1/2) dz - integral z^(3/2) dz`.
3. Evaluating the endpoints gives `H (2/3) H^(3/2) - (2/5) H^(5/2) = (4/15) H^(5/2)`.
4. Multiplying the outside factor gives `Q = cd (8/15) sqrt(2 g) tan(angle/2) H^(5/2)`, with `H^(5/2) = H H sqrt(H)` in the code.

The result has units volume/time, is nonnegative for the permitted angle and head, and vanishes at zero head. No coefficient is fitted here.

## broad_crested_weir_discharge

Calculates: the discharge over a broad-crested weir.

Equation: `Q = cd b sqrt(g) (2 H / 3)^(3/2)`; symbols as for the rectangular weir.

Steps: the same checks as the rectangular weir. `w = head * 2 / 3`, then `cd * width * sqrt(g) * (w * sqrt(w))`.

Range and errors: `InvalidInput` and `NoValue`. Zero head gives zero.

Source: `usbr2001`, Chapter 2, part "Discharge Equation for Broad-Crested Rectangular Weirs", Eq. (2-40), p. 21 of the chapter PDF, as supplied by the planner on 2026-12-26 (indirect reading). Set the approach-velocity factor `Cv = 1`. Then `cd Cv (2/3) sqrt(2 g/3) b H^(3/2)` equals `cd b sqrt(g) (2 H/3)^(3/2)`, the code's expression. This assumes critical crest flow without a separate approach-velocity correction; it does not select a discharge coefficient.

## trapezoidal_weir_discharge

Calculates: the discharge over a sharp-crested trapezoidal notch.

Equation: `Q = cd sqrt(2 g) H^(3/2) (2 b / 3 + 8 z H / 15)`; `z` side slope (horizontal per vertical, each side), `b` bottom width.

Steps: `width`, `cd`, `g` above 0; `side_slope` and `head` at least 0. The code computes `cd * sqrt(g + g) * (head * sqrt(head)) * (2/3 * width + 8/15 * side_slope * head)`. With `z = 0` this is the rectangular weir.

Range and errors: `InvalidInput` and `NoValue`.

Derivation: use independent strips with speed `sqrt(2 g z)` and the same caller coefficient `cd` throughout the notch. A strip `z` below the surface is `H-z` above the bottom, so its width is `b + 2 side_slope (H-z)`.

1. Substitute that width into `Q = cd integral_0^H width(z) sqrt(2 g z) dz`.
2. The constant-width contribution is `b integral_0^H z^(1/2) dz = (2 b/3) H^(3/2)`.
3. The sloping-side contribution is `2 side_slope [H (2/3) H^(3/2) - (2/5) H^(5/2)] = (8 side_slope/15) H^(5/2)`.
4. Factor out `cd sqrt(2 g) H^(3/2)` to obtain `Q = cd sqrt(2 g) H^(3/2) (2 b/3 + 8 side_slope H/15)`, the implemented expression.

Both contributions have units volume/time. Zero slope recovers the rectangular formula; zero head gives zero. The API requires positive bottom width, so a zero-width triangle is handled by the V-notch API instead.

## rectangular_weir_head

Calculates: the head `H` above a sharp-crested rectangular crest for a given discharge.

Equation: `H = (3 Q / (2 cd b sqrt(2 g)))^(2/3)`.

Steps: `width`, `cd`, `g` above 0, `discharge >= 0`. The code computes `u = discharge * 3 / (cd * 2 * width * sqrt(g + g))`, `c = cbrt(u)`, result `c * c`.

Range and errors: `InvalidInput` and `NoValue`. Zero discharge gives zero.

Derivation: start from `Q = cd (2/3) sqrt(2 g) b H^(3/2)` (the forward function). Solve for `H^(3/2) = 3 Q / (2 cd b sqrt(2 g)) = u`. Raise both sides to the power 2/3: `H = u^(2/3) = (cbrt(u))^2`.

## trapezoidal_weir_head

Calculates: the head for a given discharge over a trapezoidal crest.

Equation: the root `H` of `Q = cd sqrt(2 g) H^(3/2) (2 b / 3 + 8 z H / 15)`.

Steps: the checks of the forward function (`discharge >= 0`). Zero discharge returns zero. Otherwise `h0 = rectangular_weir_head(...) * (1 + 4 eps)`; `solve_monotone` finds the root in `[h0 / 2, h0]`, growing the bracket downwards, with `trapezoidal_weir_discharge` as the function.

Range and errors: `InvalidInput`; `NoValue` for an arithmetic or bracketing failure; `NoConvergence` when the solver limit is reached.

Derivation: start from the forward equation. For `z >= 0` the discharge is not smaller than the rectangular discharge `Q_r(H)` of the same width, and it increases with `H` (each factor is non-decreasing and positive). So the root `H` is at most the rectangular head `H_r` for the same `Q`, and it is unique; the factor `4 eps` rounds `H_r` outwards. The root has no closed form for `z > 0`, so the code finds it numerically.

## v_notch_weir_head

Calculates: the head above the vertex of a V-notch for a given discharge.

Equation: `H = (15 Q / (8 cd tan(angle / 2) sqrt(2 g)))^(2/5)`.

Steps: the checks of the forward function (`discharge >= 0`). The code computes `u = 15 * discharge / (8 * cd * tan(angle / 2) * sqrt(g + g))` and the result `powf(u, 0.4)`.

Range and errors: `InvalidInput` and `NoValue`. Zero discharge gives zero.

Derivation: start from `Q = cd (8/15) sqrt(2 g) tan(angle / 2) H^(5/2)`. Solve for `H^(5/2) = u`, then `H = u^(2/5)`.
