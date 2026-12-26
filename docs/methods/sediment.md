# Methods: sediment

Symbols: `tau` the bed shear stress, `rho_s` the grain density, `rho` the water density, `d` the grain diameter, `g` the gravity, `theta` the Shields parameter, `s = rho_s / rho`. Common checks: the densities satisfy `rho_s > rho > 0`, `d > 0`, `g > 0`.

## shields_parameter

Calculates: `theta = tau / ((rho_s - rho) g d)` (no unit). Steps: `tau / (rho_s - rho) / g / d`. Shear stress 0 or more.

Definition: the Shields parameter is the ratio of the shear stress to the submerged weight of a grain layer of thickness `d`.

## critical_shear_stress

Calculates: `tau_c = theta_c (rho_s - rho) g d`. Steps: the product. This is `shields_parameter` solved for `tau`.

Definition: the stress at which the Shields parameter has the value `theta_c`, which the caller gives.

## bedload_mpm

Calculates: the volume bedload rate per unit width `q = Phi sqrt((s - 1) g d^3)` with `Phi = 8 (theta - theta_c)^(3/2)`.

Steps: compute `theta`; at or below `theta_c` the result is 0; else `Phi = 8 e sqrt(e)` with `e = theta - theta_c`; `q = Phi d sqrt((rho_s - rho) / rho g d)`.

Source: the relation of Meyer-Peter and Mueller (1948). No text was read (gap).

## bedload_eb

Calculates: `q = Phi sqrt((s - 1) g d^3)` with `Phi = 40 K theta^3`, `K = sqrt(2/3 + a) - sqrt(a)`, `a = 36 nu^2 / (g d^3 (s - 1))`. The spec calls this relation EB; it is a strong-transport form (theta about 0.2 and above).

Steps: as `bedload_mpm` for the zero case; `a` from the viscosity `nu`; `K` is written as `(2/3) / (sqrt(2/3 + a) + sqrt(a))` so that no two close roots are subtracted; `Phi = 40 K theta^3`; the rate as above. The spec names Brown (1950) with the Rubey fall velocity; the text was not read (gap).
