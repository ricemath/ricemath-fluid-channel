# Methods: gvf

## friction_slope

Calculates: the friction slope `Sf = (n Q / (k A R^(2/3)))^2` (no unit).

Steps: `c = cbrt(A / P)` so `c^2 = R^(2/3)`; `u = n Q / (k A c^2)`; the result is `u^2`. Discharge 0 or more; `n`, `k` above 0.

Source: Manning's equation solved for the slope; the textbook was not read (gap).

## gvf_slope

Calculates: `dy/dx = (S0 - Sf) / (1 - Fr^2)`.

Steps: `Sf` from `friction_slope`, `Fr` from `froude_number`; if `1 - Fr^2` is exactly 0 the result is `NoValue` (critical flow); else the quotient.

Derivation: the energy head is `H = z + y + V^2 / (2 g)`, and `dH/dx = -Sf`. With the bed slope `dz/dx = -S0` this gives `dE/dx = S0 - Sf`, where `E` is the specific energy. By the chain rule `dE/dx = (dE/dy)(dy/dx)` and `dE/dy = 1 - Fr^2` (see energy.md, `alternate_depth`). So `dy/dx = (S0 - Sf) / (1 - Fr^2)`. The friction slope is taken from `friction_slope`; its source is a gap.

## direct_step_length

Calculates: the reach length between two depths.

Steps: the depth interval is cut into `steps` equal parts (`steps` at least 1, else `InvalidInput`); for each part the energy `E` and friction slope are found at its end; the part adds `(E1 - E0) / (S0 - (Sf0 + Sf1) / 2)`; a zero denominator gives `NoValue`. The last depth is the given end depth exactly.

Derivation: integrating `dE/dx = S0 - Sf` over one part gives `E1 - E0 = (S0 - Sf_mean) dx`, with the mean friction slope as the average of the two ends (an assumption of the method). So `dx = (E1 - E0) / (S0 - (Sf0 + Sf1) / 2)`; the parts add.

## profile_class

Calculates: the class of a water-surface profile (M1, M2, M3, S1, S2, S3, C1, C3, H2, H3, A2, A3).

Steps: `yc` from `critical_depth`; a depth equal to `yc` is `NoValue`. A slope of 0 or less gives H2 and H3 (slope 0) or A2 and A3 (slope below 0), by depth above or below `yc`. For a positive slope the normal depth `yn` comes from `normal_depth`; a depth equal to `yn` is `NoValue`. `yn > yc` (mild slope): above `yn` M1, between M2, below `yc` M3. `yn < yc` (steep): above `yc` S1, between S2, below `yn` S3. Equal: C1 above, C3 below.

Definition: the class is the name of the zone of the depth against `yc` and `yn`; the letters are the usual names of the classes.
