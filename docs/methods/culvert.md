# Methods: culvert

All four functions use the full-flow barrel: circular `A = pi D^2 / 4`, `P = pi D`; box `A = span rise`, `P = 2 (span + rise)`; `R = A / P`.

## culvert_full_flow_loss

Calculates: the head `H` (length) that a full barrel uses for a discharge.

Equation: `H = (1 + ke + 2 g n^2 L / (k^2 R^(4/3))) V^2 / (2 g)`, `V = Q / A`. `ke` is the entrance loss coefficient, `n` the Manning roughness, `L` the length, `k` the unit factor.

Steps: check the barrel and inputs; compute `A`, `P`, `c = cbrt(A / P)` (so `c^4 = R^(4/3)`); the friction term is `2 g n^2 L / (k^2 c^4)`; multiply `(1 + ke + friction)` by `V^2 / (2 g)`.

Range and errors: barrel dimensions above 0; length and entrance_loss 0 or more; discharge 0 or more; `n`, `k`, `g` above 0. `InvalidInput` or `NoValue` as for the other functions.

Source: the energy equation of a full barrel with entrance, friction and exit losses. The textbook was not read (gap).

## culvert_outlet_control_headwater

Calculates: the headwater level `HW = outlet_depth + H - L S` (length).

Steps: the same checks as above, `outlet_depth` 0 or more, `slope` finite; `H` is `culvert_full_flow_loss`; the result is `outlet_depth + H - length * slope`.

Source: the energy balance between the headwater and the outlet; the textbook was not read (gap). No inlet-control equation is in the library.

## culvert_full_flow_discharge

Calculates: the discharge for a given loss `H`.

Equation: `Q = A sqrt(2 g H / (1 + ke + friction))`, the inverse of `culvert_full_flow_loss` in `Q`.

Steps: the coefficient `1 + ke + 2 g n^2 L / (k^2 c^4)` is built as above; the result is `A * sqrt(2 g H / coefficient)`. `loss` must be 0 or more.

Source: the same relation as `culvert_full_flow_loss` (gap).

## culvert_outlet_control_discharge

Calculates: the discharge for a given headwater.

Steps: `loss = headwater - outlet_depth + length * slope`; a negative loss gives `NoValue` ("headwater below zero flow"); then the result is the full-flow discharge for that loss.

Source: the inverse of `culvert_outlet_control_headwater` (gap).
