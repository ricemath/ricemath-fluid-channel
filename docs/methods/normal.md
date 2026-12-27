# Methods: normal

## normal_depth

Calculates: the depth of uniform flow by Manning's equation.

Equation: `A R^(2/3) = Q n / (k sqrt(S))`.

Steps: the target is `Q n / (k sqrt(S))`; the conveyance `A c^2` with `c = cbrt(A / P)` rises with depth. A circle first tests the depth of the largest discharge (`0.9381812161606071 D`; if the conveyance there is below the target the result is `NoValue`) and then brackets below it. Other sections test depth 1: above the target, bracket `[0.5, 1]` growing down; else `[1, 2]` growing up. The private bracketing solver finds the root.

Range and errors: all inputs above 0 and finite.

Derivation: uniform flow has friction slope equal to bed slope. Start from the supplied Manning equation `Q = (k/n) A R^(2/3) sqrt(S)`, with `R=A/P`. Multiplying by `n/(k sqrt(S))` gives the positive target `t = Q n/(k sqrt(S))`. The root equation is `h(y) = A^(5/3)/P^(2/3) = t`, implemented as `A cbrt(A/P)^2`. No new roughness law is inferred: Manning's relation is the stated starting assumption.

For a rectangle, triangle or trapezoid, write `A = y (b+z y)` and `P = b+2 l y`, where `l = sqrt(1+z^2)`. A rectangle has `z=0`; a triangle has `b=0`. For `h = A^(1+p)/P^p`, the sign of its derivative is the sign of `(1+p) A' P - p A P'`. Expansion gives `(1+p)b^2 + 2 l b y + 2(1+p)b z y + (4+2p)l z y^2`, positive for valid dimensions and `y>0`. Also `h` tends to zero at zero depth and grows without bound, so every positive target has exactly one root.

A circle is different: with full wet angle `theta`, `A = D^2 (theta-sin(theta))/8`, `P = D theta/2`, and `y/D = (1-cos(theta/2))/2`. Logarithmic differentiation gives the peak equation `(1+p) theta (1-cos(theta)) = p (theta-sin(theta))`. The code restricts the root to the rising interval ending at the corresponding peak; it returns the shallower depth when two depths carry the same discharge. A target above the peak gives `NoValue`. The peak ratios used by the code are numerical roots of these equations, not coefficients of a fitted flow law.

Here `p=2/3`, so the circular peak equation is `5 theta (1-cos(theta)) = 2 (theta-sin(theta))`. The solver grows a bracket on open sections and grows it downward from the peak bracket on circles. Input discharge, `n`, slope, `k` and section dimensions must be finite and positive (a trapezoid side slope may be zero). Zero or adverse slope is invalid rather than a finite normal depth. Invalid inputs give `InvalidInput`; unavailable or nonfinite roots give `NoValue`; refinement exhaustion gives `NoConvergence`. Depth is a length and the target has units length^(8/3).

## chezy_normal_depth

Calculates: the depth of uniform flow by Chezy's equation.

Equation: `A R^(1/2) = Q / (C sqrt(S))`.

Steps: as in `normal_depth` with the conveyance `A sqrt(A / P)`, the target `Q / (C sqrt(S))` and the circle peak ratio `0.9497138452372379`.

Derivation: the steady reach force balance `rho g A L S = tau P L` gives `tau = rho g R S`. Define the Chezy coefficient through `tau = rho g V^2/C^2`. Equating the two and selecting the positive speed gives `V = C sqrt(R S)`. By continuity `Q=A V`, hence `A sqrt(R) = Q/(C sqrt(S))`. This is the implemented root equation with `c=C` and positive target.

For a rectangle, triangle or trapezoid, write `A = y (b+z y)` and `P = b+2 l y`, where `l = sqrt(1+z^2)`. A rectangle has `z=0`; a triangle has `b=0`. For `h = A^(1+p)/P^p`, the sign of its derivative is the sign of `(1+p) A' P - p A P'`. Expansion gives `(1+p)b^2 + 2 l b y + 2(1+p)b z y + (4+2p)l z y^2`, positive for valid dimensions and `y>0`. Also `h` tends to zero at zero depth and grows without bound, so every positive target has exactly one root.

A circle is different: with full wet angle `theta`, `A = D^2 (theta-sin(theta))/8`, `P = D theta/2`, and `y/D = (1-cos(theta/2))/2`. Logarithmic differentiation gives the peak equation `(1+p) theta (1-cos(theta)) = p (theta-sin(theta))`. The code restricts the root to the rising interval ending at the corresponding peak; it returns the shallower depth when two depths carry the same discharge. A target above the peak gives `NoValue`. The peak ratios used by the code are numerical roots of these equations, not coefficients of a fitted flow law.

Here `p=1/2`, so the circular peak equation is `3 theta (1-cos(theta)) = theta-sin(theta)`. The same bracketing method applies with `h=A sqrt(A/P)`. Discharge, `c`, slope and valid section dimensions must be positive and finite; zero slope is invalid. The errors and rising-branch selection are those of `normal_depth`. `C` has units length^(1/2)/time, and `h` and the target have units length^(5/2).
