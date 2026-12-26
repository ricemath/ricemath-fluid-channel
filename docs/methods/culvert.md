# Methods: culvert

All four functions use the full-flow barrel: circular `A = pi D^2 / 4`, `P = pi D`; box `A = span rise`, `P = 2 (span + rise)`; `R = A / P`.

## culvert_full_flow_loss

Calculates: the head `H` (length) that a full barrel uses for a discharge.

Equation: `H = (1 + ke + 2 g n^2 L / (k^2 R^(4/3))) V^2 / (2 g)`, `V = Q / A`. `ke` is the entrance loss coefficient, `n` the Manning roughness, `L` the length, `k` the unit factor.

Steps: check the barrel and inputs; compute `A`, `P`, `c = cbrt(A / P)` (so `c^4 = R^(4/3)`); the friction term is `2 g n^2 L / (k^2 c^4)`; multiply `(1 + ke + friction)` by `V^2 / (2 g)`.

Range and errors: barrel dimensions above 0; length and entrance_loss 0 or more; discharge 0 or more; `n`, `k`, `g` above 0. `InvalidInput` or `NoValue` as for the other functions.

Derivation: assume a full barrel with constant area and hydraulic radius, negligible approach speed, an entrance coefficient `ke`, and an exit speed-head loss coefficient of one. With `V = Q/A`, let `Hv = V^2/(2 g)`. The energy used is the sum `H = ke Hv + Sf L + Hv`. Manning's relation `V = (k/n) R^(2/3) sqrt(Sf)` gives `Sf = n^2 V^2/(k^2 R^(4/3))`. Substitute this and factor `Hv`:

`H = [1 + ke + 2 g n^2 L/(k^2 R^(4/3))] V^2/(2 g)`.

The code takes `c = cbrt(A/P)` and uses `c^4 = R^(4/3)`. The bracket is positive and dimensionless, and the result is a length. Zero discharge gives zero; a zero-length barrel retains entrance and exit losses. This is a full-barrel energy model, without inlet-control or partial-flow coefficients.

## culvert_outlet_control_headwater

Calculates: the headwater level `HW = outlet_depth + H - L S` (length).

Steps: the same checks as above, `outlet_depth` 0 or more, `slope` finite; `H` is `culvert_full_flow_loss`; the result is `outlet_depth + H - length * slope`.

Derivation: take the inlet invert as elevation zero. With bed slope positive down the barrel, the outlet invert elevation is `-L slope`, so the outlet water surface is `outlet_depth - L slope`. Equating upstream and downstream water levels with the full-barrel energy requirement gives `HW = outlet_depth - L slope + H`, where `H = (1 + ke) V^2/(2 g) + n^2 V^2 L/(k^2 R^(4/3))` and `V = Q/A`. This is the implemented addition, with every term a length.

Slope may be any finite signed value; outlet depth and discharge must be finite and nonnegative, with the barrel checks of the loss function. The returned level may be negative relative to the inlet invert; it is not clamped. Invalid inputs give `InvalidInput`, nonfinite arithmetic `NoValue`. No inlet-control relation is asserted.

## culvert_full_flow_discharge

Calculates: the discharge for a given loss `H`.

Equation: `Q = A sqrt(2 g H / (1 + ke + friction))`, the inverse of `culvert_full_flow_loss` in `Q`.

Steps: the coefficient `1 + ke + 2 g n^2 L / (k^2 c^4)` is built as above; the result is `A * sqrt(2 g H / coefficient)`. `loss` must be 0 or more.

Derivation: start with `H = ke V^2/(2 g) + n^2 V^2 L/(k^2 R^(4/3)) + V^2/(2 g)` and `V = Q/A`. Set `B = 1 + ke + 2 g n^2 L/(k^2 R^(4/3))`. Since `ke,L >= 0` and `n,k,g,R > 0`, `B >= 1`. Multiplying by `2 g/B` gives `V^2 = 2 g H/B`. The API returns a discharge magnitude, so choose the nonnegative square root and multiply by `A`: `Q = A sqrt(2 g H/B)`. The code builds `B` using `cbrt(R)^4`.

This inverse is unique for nonnegative loss. Zero loss gives zero discharge. The barrel checks match the forward function; nonfinite or negative loss gives `InvalidInput`, and a nonfinite output gives `NoValue`.

## culvert_outlet_control_discharge

Calculates: the discharge for a given headwater.

Steps: `loss = headwater - outlet_depth + length * slope`; a negative loss gives `NoValue` ("headwater below zero flow"); then the result is the full-flow discharge for that loss.

Derivation: begin with the level balance `HW = outlet_depth + H - L slope`. Rearranging gives the available loss `H = HW - outlet_depth + L slope`. The full-barrel starting equation is `H = B (Q/A)^2/(2 g)`, with positive `B = 1 + ke + 2 g n^2 L/(k^2 R^(4/3))`. For `H >= 0`, taking the nonnegative square root gives `Q = A sqrt(2 g H/B)`, as in the inverse helper. A negative available loss cannot equal the nonnegative sum of entrance, friction and exit losses, so the code returns `NoValue` ("headwater below zero flow").

Headwater and slope can be any finite signed values. Outlet depth is nonnegative; the barrel, `k`, and `g` pass the forward checks. Zero available loss gives zero discharge; invalid arguments give `InvalidInput` and nonfinite results give `NoValue`.
