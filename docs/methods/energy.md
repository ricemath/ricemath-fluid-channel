# Methods: energy

## specific_energy

Calculates: the specific energy `E = y + V^2 / (2 g)`, `V = Q / A` (length).

Steps: geometry at the depth gives `A`; the result is `depth + V * V / (g + g)`. Discharge 0 or more, `g` above 0.

Definition: the specific energy of open-channel flow is defined as the energy head above the bed with a uniform velocity.

## alternate_depth

Calculates: the other depth with the same specific energy and discharge.

Steps: the energy at the given depth is `E1`; the critical depth `yc` is found with `critical_depth`. If the depth is above `yc`, the root of `E(y) = E1` lies in `[yc / 2, yc]` and the bracket grows down. If it is at or below `yc`: for a circle the root is in `[yc, D]` (if `E(D) < E1` the result is `NoValue`); for other sections it is in `[yc, 2 yc]` growing up. The private bracketing solver finds the root.

Range and errors: discharge and `g` above 0; `NoValue` when the full circle has less energy.

Derivation: `E(y) = y + Q^2 / (2 g A^2)`. With `dA/dy = T`, `dE/dy = 1 - Q^2 T / (g A^3) = 1 - Fr^2`. So `E` falls with depth where `Fr > 1` (below `yc`) and rises where `Fr < 1` (above `yc`), with its minimum at `yc`. For `E1 > E(yc)` there is therefore exactly one depth on each side of `yc` with energy `E1`; the alternate depth is the one on the other side.

## minimum_specific_energy

Calculates: the energy `E(yc)` at the critical depth.

Steps: `yc = critical_depth`; then `yc + V^2 / (2 g)` with `V = Q / A(yc)`.

Derivation: from `dE/dy = 1 - Fr^2` (see `alternate_depth`), `E` is smallest where `Fr = 1`, the critical depth. The value there is `E(yc)`.

## energy_discharge

Calculates: the discharge for a given depth and energy.

Steps: the energy must be at least the depth (`InvalidInput` otherwise); the result is `A * sqrt(2 g (E - y))`.

Derivation: `E = y + V^2 / (2 g)` gives `V = sqrt(2 g (E - y))`, and `Q = A V`.

## max_discharge_at_energy

Calculates: the largest discharge that a section can carry at a given specific energy.

Steps: find `y` with `y + A / (2 T) = E`. A circle brackets the root below or above half the diameter; other sections bracket from `2 E / 3` to `E`, and keep `2 E / 3` when rounding puts the root outside. The result is `A * sqrt(g A / T)` at that depth.

Derivation: at fixed `E`, `Q^2 = 2 g A^2 (E - y)`. Set the derivative in `y` to 0: `2 A T (E - y) - A^2 = 0`, so `E - y = A / (2 T)`. Then `V^2 / (2 g) = A / (2 T)`, `V = sqrt(g A / T)` and `Q = A sqrt(g A / T)`, the flow at `Fr = 1`.
