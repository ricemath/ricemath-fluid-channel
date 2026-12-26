# Methods: shapes

## Parabola

The channel wall is `x = c sqrt(y)` on each side of the axis, `c > 0`, depth `y`. Inputs `c` and depth finite, `c > 0`, depth 0 or more (the hydraulic radius needs depth above 0).

## parabola_area

Calculates: `A = 4/3 c y^(3/2)`. Steps: `(4/3) * c * y * sqrt(y)`.

Derivation: the width at height `t` above the vertex is `2 c sqrt(t)`; `A = integral from 0 to y of 2 c t^(1/2) dt = (4/3) c y^(3/2)`.

## parabola_top_width

Calculates: `T = 2 c sqrt(y)`. Steps: `2 * c * sqrt(y)`. This is the definition of the wall curve at the water level.

## parabola_wetted_perimeter

Calculates: the arc length of both walls up to `y`.

Steps: `half = c sqrt(y)`, `k = 2 / c^2`, `u = k half = 2 sqrt(y) / c`; the result is `half sqrt(1 + u^2) + asinh(u) / k` (`asinh` from `libm`).

Derivation: `x = c sqrt(t)` gives `dx/dt = c / (2 sqrt(t))`; `P = 2 integral from 0 to y of sqrt(1 + c^2 / (4 t)) dt`. Put `t = (c^2 / 4) sinh^2 theta`; then `sqrt(1 + c^2 / (4t)) = cosh / sinh` and `dt = (c^2 / 2) sinh cosh dtheta`, so the integrand is `(c^2 / 2) cosh^2 theta dtheta`. Its integral is `(c^2 / 4)(theta + sinh theta cosh theta)`. At the end `sinh theta = u`, `cosh theta = sqrt(1 + u^2)`, `theta = asinh u`; doubling gives `P = (c^2 / 2) asinh u + (c^2 / 2) u sqrt(1 + u^2)`, and `(c^2 / 2) u = c sqrt(y) = half`.

## parabola_hydraulic_radius

Calculates: `R = A / P` of the parabola. Steps: `parabola_area / parabola_wetted_perimeter`. Definition of the hydraulic radius.

## Compound section

A trapezoidal main channel (bottom width `b`, side slope `z`, bank height `h`) with a flood plain of width `left_width` and `right_width` on each side. The parts, for depth `y`: `low = min(y, h)`, `over = max(y - h, 0)`, `wide = b + 2 z h`.

- Main channel: area `(b + z low) low + wide over`, perimeter `b + 2 low sqrt(1 + z^2)`. Above the bank the main channel keeps the width `wide`; the vertical interface to the flood plain is not counted in the perimeter.
- Flood plains (only when `over > 0`): area `(left + right) over`; perimeter `w + over` for each side with `w > 0` (the plain bed and the outer wall).
- Top width: `b + 2 z low` when `over = 0`; else `wide + left + right`.

Inputs: widths 0 or more, bottom width and bank height above 0, side slope 0 or more, depth finite and above 0.

## compound_flow_area

Calculates: main area plus flood-plain area. Definition: the sum of the areas of the parts.

## compound_wetted_perimeter

Calculates: main perimeter plus flood-plain perimeter. Definition: the sum of the wet boundaries, without the interface walls.

## compound_top_width

Calculates: the top width of the parts above. Definition as listed.

## compound_hydraulic_radius

Calculates: `compound_flow_area / compound_wetted_perimeter`. Definition of the hydraulic radius.

## compound_conveyance_dcm

Calculates: the divided-channel conveyance `K = sum of (k / n_i) A_i R_i^(2/3)` over the main part (roughness `n_main`) and the flood plains taken as one part (`n_plain`). A part with area 0 adds 0. Steps: `parts`, then `manning_part` for each; `R^(2/3)` is `powf(A / P, 2/3)`.

Source: `hecras2020`, Chapter 2, Eqs. (2-4), (2-5), p. 2-4 (PDF page 26), and divided-channel conveyance, p. 2-9 (PDF page 31), supplied by the planner on 2026-12-26 (indirect reading). Apply `K_i = (k/n_i) A_i (A_i/P_i)^(2/3)` to each selected subdivision and sum the conveyances. The code selects two subdivisions: the main channel and both flood plains combined. It does not compute a separate conveyance for each plain. The combined plain area and perimeter include only wet plains of positive width; artificial interfaces are excluded as described above.

All dimensions and arguments are finite; depth, `n_main`, `n_plain`, `k` are positive. Dry subdivisions add zero without evaluating their hydraulic radius. Invalid inputs give `InvalidInput`, nonfinite results `NoValue`. With consistent units the conveyance times `sqrt(Sf)` has units volume/time.

## compound_conveyance_scm

Calculates: the single-channel conveyance `K = (k / n_e) A R^(2/3)` for the whole section with the equivalent roughness `n_e = (sum of P_i n_i^1.5 / P)^(2/3)`. Steps: the total area and perimeter; `n_e` from the main and plain perimeters; `manning_part`.

Derivation: assume the parts of the wetted perimeter experience a common mean speed `V`, common friction slope `S`, and common unit factor `k`. This closure introduces effective areas `A_i = P_i R_i`; these are not the fixed geometric subdivision areas used by DCM. For each part, start with `V = (k/n_i) R_i^(2/3) sqrt(S)`.

1. Rearrange and raise to the power `3/2`: `R_i = [V/(k sqrt(S))]^(3/2) n_i^(3/2)`.
2. Write `B = [V/(k sqrt(S))]^(3/2)`. Summing effective areas gives `A = B sum(P_i n_i^(3/2))`.
3. For the total perimeter `P`, define `n_e` by the same uniform-flow law: `R = A/P = B n_e^(3/2)`.
4. Substitute the sum for `A`, cancel the common positive `B`, and obtain `n_e^(3/2) = sum(P_i n_i^(3/2))/P`.
5. Hence `n_e = [sum(P_i n_i^(3/2))/P]^(2/3)` and the whole-section conveyance is `K = (k/n_e) A (A/P)^(2/3)`, exactly the implementation.

The code combines the plain perimeters because their roughness is the same. A dry plain contributes zero perimeter; below the bank this reduces to main-channel roughness. Equal roughnesses give that same roughness for the whole channel. Inputs and errors match DCM. The derivation assumes positive flow slope; the resulting conveyance itself is independent of slope.
