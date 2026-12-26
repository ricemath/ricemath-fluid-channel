# Methods: normal

## normal_depth

Calculates: the depth of uniform flow by Manning's equation.

Equation: `A R^(2/3) = Q n / (k sqrt(S))`.

Steps: the target is `Q n / (k sqrt(S))`; the conveyance `A c^2` with `c = cbrt(A / P)` rises with depth. A circle first tests the depth of the largest discharge (`0.9381812161606071 D`; if the conveyance there is below the target the result is `NoValue`) and then brackets below it. Other sections test depth 1: above the target, bracket `[0.5, 1]` growing down; else `[1, 2]` growing up. The private bracketing solver finds the root.

Range and errors: all inputs above 0 and finite.

Source: Manning's equation; the textbook was not read (gap).

## chezy_normal_depth

Calculates: the depth of uniform flow by Chezy's equation.

Equation: `A R^(1/2) = Q / (C sqrt(S))`.

Steps: as in `normal_depth` with the conveyance `A sqrt(A / P)`, the target `Q / (C sqrt(S))` and the circle peak ratio `0.9497138452372379`.

Source: Chezy's equation; the textbook was not read (gap).
