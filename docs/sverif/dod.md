SVERIF definitions of done, written from the inputs only, 2026-12-06, base b2459e3

## Input limits

Read: PLAN.md, PROVENANCE.md, AGENTS.md, all 16 files of spec/, the `pub use` and `pub mod` lines of src/lib.rs,
the file list of src/, the names in capi/include/ricemath_fluidchannel.h (`#define` and function names), the
file list of go/, go/cgo/, wasm/ and python/ricemath_fluid_channel/. Not read: function bodies, tests/,
tools/oracle/, binding tests, binding bodies.
- The upstream sources (Chow 1959, FHWA HDS-5) are books: no copy is on the machine and none was read. The
  specs say `read: none`. SKIPPED: download of any upstream text (no download tried; PROVENANCE.md says books are
  cited, not copied). There is no upstream code module: PROVENANCE.md says no upstream code is ported and no
  open-channel package is installed. So "each public function of the upstream module" is read as "each function
  of the PLAN.md scope list and of spec/*.yaml"; D1.9 states that no upstream list exists.
- PLAN.md (2026-12-01) names 27 functions; spec/ names 40 (the same 27 plus profile_class, standard_step_profile,
  energy_curve (3), uniform_inverse (3), culvert_inverse (2), weir_heads (3)). The C header exposes 40 functions.
  PLAN.md item 4 of its adjustments lists profile classification, whole profiles, bindings and the Python
  package as "not in 0.1"; by owner decisions (plans 13 and 41) the bindings are in the done bar and the later
  specs exist. An outdated PLAN.md sentence is at most a doc finding (D6.12).
- Base facts seen without reading bodies: src/lib.rs has `pub mod` for 10 modules (critical, culvert, energy, gvf,
  jump, normal, section, step, uniform, weir); src/ has no file for energy_curve, uniform_inverse, weir_heads,
  profile_class, step_profile, culvert_inverse. SVERIF-2 must find where those 16 functions live.
- Binding rows may still be open in the task service. A binding absent from the base, or a function an open
  binding row will add, is not a finding (D5 applies to surfaces present on the base: C capi/, wasm wasm/,
  Go go/, Go cgo go/cgo/, Python ctypes python/ricemath_fluid_channel/; no pyo3 or SIMD directory is on the base).
- Never type a reference value: all fresh points come from the oracle (route O, mpmath 1.4.1, 100 digits) or
  route X (numpy 2.5.5, scipy 1.18.1 brentq).

Abbreviations. "Spec tol" = the bound `k eps scale` of PLAN.md C8 (k >= 16, 64 for a solver result). "Fresh point" =
a point not in tests/fixtures/ and not in tests/data/, drawn by SVERIF-2. "Err" = `Error`.
The 40 functions (F40): froude_number, critical_depth, flow_area, wetted_perimeter, top_width, hydraulic_radius,
centroid_depth, manning_discharge, chezy_discharge, critical_slope, manning_roughness, chezy_coefficient,
mean_boundary_shear_stress, normal_depth, chezy_normal_depth, specific_energy, alternate_depth,
minimum_specific_energy, energy_discharge, max_discharge_at_energy, specific_force, sequent_depth,
jump_head_loss, friction_slope, gvf_slope, direct_step_length, standard_step_depth, standard_step_profile,
profile_class, rectangular_weir_discharge, v_notch_weir_discharge, broad_crested_weir_discharge,
rectangular_weir_head, trapezoidal_weir_discharge, trapezoidal_weir_head, v_notch_weir_head,
culvert_full_flow_loss, culvert_outlet_control_headwater, culvert_full_flow_discharge,
culvert_outlet_control_discharge.

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| **D1** | **Scope complete** | | |
| D1.1 | Each of the 5 geometry functions (flow_area, wetted_perimeter, top_width, hydraulic_radius, centroid_depth) exists with the spec signature for f32 and f64. | PLAN.md l.20; spec/section.yaml signatures | `cargo doc` item list; a call per function in a scratch example with `f32` and `f64` |
| D1.2 | froude_number and critical_depth exist with the spec signatures for f32 and f64. | PLAN.md l.22; spec/critical.yaml | same as D1.1 |
| D1.3 | manning_discharge, chezy_discharge, critical_slope, normal_depth and chezy_normal_depth exist with spec signatures. | PLAN.md l.23; spec/uniform.yaml, normal.yaml | same as D1.1 |
| D1.4 | specific_energy, alternate_depth, specific_force, sequent_depth and jump_head_loss exist with spec signatures. | PLAN.md l.24-25; spec/energy.yaml, jump.yaml | same as D1.1 |
| D1.5 | friction_slope, gvf_slope, direct_step_length (with `steps: u32`) and standard_step_depth exist with spec signatures. | PLAN.md l.26-27; spec/gvf.yaml, step.yaml | same as D1.1 |
| D1.6 | The 4 weir functions (rectangular, v_notch, broad_crested discharge; rectangular head) exist with spec signatures. | PLAN.md l.28; spec/weir.yaml | same as D1.1 |
| D1.7 | culvert_full_flow_loss and culvert_outlet_control_headwater exist; `Barrel` (circle or box) and `Culvert` exist. | PLAN.md l.30; spec/culvert.yaml | same as D1.1 |
| D1.8 | The 13 functions of the later specs (profile_class, standard_step_profile, minimum_specific_energy, energy_discharge, max_discharge_at_energy, manning_roughness, chezy_coefficient, mean_boundary_shear_stress, culvert_full_flow_discharge, culvert_outlet_control_discharge, trapezoidal_weir_discharge, trapezoidal_weir_head, v_notch_weir_head) are public in Rust with the spec signature; where they live is named. | spec/profile_class, step_profile, energy_curve, uniform_inverse, culvert_inverse, weir_heads | `grep -rn 'pub fn <name>' src/`; `cargo doc`; name every function not reachable from the crate root or a `pub mod` as a finding |
| D1.9 | No upstream public-function list exists (books only, no code module). Every function of F40 is in the PLAN.md scope or in a spec; no function is in neither. | PROVENANCE.md rows 4-5; PLAN.md "Scope" | compare `grep -n 'pub fn' src/*.rs` to F40; list any name in neither |
| D1.10 | Each item of PLAN.md "Not in 0.1" (item 4: compound and other sections, part-full culvert, hydraulic tables, whole profiles over a reach, unsteady flow, sediment, design codes, units) is absent, or is present and marked as a deliberate change (profile_class and standard_step_profile are present by later specs). | PLAN.md adjustments 1-4 | `grep -rn` for the names; read of the spec list |
| D1.11 | Culvert inlet control (HDS-5) is absent from the code and the docs claim no inlet-control equation. | PLAN.md adjustment 1; spec/culvert.yaml range_note | `grep -rni 'inlet' src/ capi/src wasm/src go python` shows no equation, only the "not in 0.1" notes |
| D1.12 | `Section` has the 4 variants Rectangular, Trapezoidal, Triangular, Circular with fields width, (bottom_width, side_slope), side_slope, diameter, and is `#[non_exhaustive]`. | PLAN.md C4 | `cargo doc`; a match with `_` arm in an outside crate compiles |
| D1.13 | `Error` has the 4 variants InvalidInput{name,reason}, OutOfRange{name,reason}, NoValue{reason}, NoConvergence{reason}, is `#[non_exhaustive]`, has `Display` and `core::error::Error`. | PLAN.md C3 | `cargo doc`; trait-bound probe in a scratch example |
| D1.14 | `Float` is sealed, implemented for f32 and f64 only, and has the 9 constants and the listed methods. | PLAN.md C1 | an outside crate cannot impl `Float`; `cargo doc` list of items |
| D1.15 | The constants MANNING_MAX_DISCHARGE_DEPTH_RATIO and CHEZY_MAX_DISCHARGE_DEPTH_RATIO are exported and equal 0.9381812... and 0.9497138... to the digits of PLAN.md C5. | PLAN.md C5; src/lib.rs `pub use` | print both; compare with a fresh route-O root of d(Q)/dy = 0 of the circle |
| D1.16 | `VERSION` is exported and its value equals the `Cargo.toml` version, 0.1.0. | src/lib.rs; PLAN.md status | print `ricemath_fluid_channel::VERSION` |
| D1.17 | The crate root re-exports every public function of D1.1-D1.8 (a user needs no module path). | PLAN.md rows "ROOT-RE-EXPORTS" | scratch example with `use ricemath_fluid_channel::{...}` for F40 |
| D1.18 | No `todo!`, `unimplemented!` or stub error remains in src/, capi/src, wasm/src. | AGENTS.md 3.4 | `grep -rn 'todo!\|unimplemented!' src capi/src wasm/src` is empty |
| D1.19 | Every `spec/*.yaml` has `status: implemented` and none has `status: planned`. | AGENTS.md 3.3 | `grep -L 'status: implemented' spec/*.yaml` is empty; `python3 tools/check_specs.py` exits 0 |
| D1.20 | The `functions` field of each spec matches the `pub fn` names of the module named in its `module` field. | spec fields `module`, `functions` | script: for each spec compare names |
| D1.21 | The crate has no dependency except `libm`, no dev-dependency, no `unsafe` in src/ (`#![forbid(unsafe_code)]`), `no_std` with default feature `std`, no allocation. | PLAN.md owner rules; AGENTS.md 1.5, 3.4 | read Cargo.toml; `grep -rn unsafe src/`; `cargo build --no-default-features`; `cargo tree` |
| **D2** | **Formula correct** (all on fresh points, tolerance = spec tol) | | |
| D2.1 | flow_area, wetted_perimeter, top_width equal route O for rect, trapezoid, triangle and circle (`A = (D^2/4)(theta - sin theta)/2` family by `acos`) at 200 fresh points per section. | spec/section.yaml formula; PLAN.md routes O, X | fresh points from the oracle formulas; compare in f64 and f32 |
| D2.2 | hydraulic_radius = flow_area / wetted_perimeter and centroid_depth = (first moment of A about the surface) / A, each equal route O. | spec/section.yaml formula | fresh points as D2.1 |
| D2.3 | The circle in the series zone (y/D in 0.1..0.4, including 0.2298 and 0.23 +/- 1e-3) equals route O: no step at the series boundary. | PLAN.md C6 and hard cases | 100 fresh points across 0.2 and 0.26; relative error per point |
| D2.4 | froude_number = V / sqrt(g A / T) and critical_depth solves Q^2 T = g A^3 for the 4 sections; equal route O and route X (brentq). | spec/critical.yaml formula | fresh points; also check the balance at the returned depth (route P) |
| D2.5 | manning_discharge `Q = (k/n) A R^(2/3) sqrt(S)` and chezy_discharge `Q = C A sqrt(R S)` equal route O. | spec/uniform.yaml formula | fresh points, 4 sections, f64 and f32 |
| D2.6 | critical_slope equals the slope at which the Manning flow at critical depth carries Q (route O). | spec/uniform.yaml | fresh points; plug the result into manning_discharge at critical_depth: Q is recovered |
| D2.7 | normal_depth and chezy_normal_depth equal a route O root (mpmath findroot) and route X (brentq) for the 4 sections; the circle returns the shallower root. | spec/normal.yaml; PLAN.md C5 | fresh points; compare with 64 eps scale |
| D2.8 | specific_energy `E = y + Q^2 / (2 g A^2)` equals route O (the code uses V = Q/A first). | spec/energy.yaml; PLAN.md C6 | fresh points |
| D2.9 | alternate_depth returns the other root of equal E on the other side of critical depth, equal route O. | spec/energy.yaml | fresh points; check E(alt) = E(y) within spec tol |
| D2.10 | minimum_specific_energy equals E at critical depth; energy_discharge and max_discharge_at_energy equal route O (the discharge diagram; maximum at critical depth). | spec/energy_curve.yaml | fresh points; route X brentq for the maximum |
| D2.11 | specific_force `M = Q^2/(g A) + A ybar` equals route O. | spec/jump.yaml | fresh points |
| D2.12 | sequent_depth equals the route O root of equal M on the other side of critical depth; rectangular case equals the Belanger form `y1/2 (sqrt(1 + 8 F^2) - 1)`. | spec/jump.yaml; PLAN.md C6 | fresh points; Belanger value from numpy in float64 |
| D2.13 | jump_head_loss equals `E1 - E2` between the depth and its sequent depth (route O), also for a weak jump (F^2 near 1.4e-9). | spec/jump.yaml; PLAN.md hard cases | fresh points including a weak jump |
| D2.14 | friction_slope equals `(n Q / (k A R^(2/3)))^2`; gvf_slope equals `(S0 - Sf) / (1 - Fr^2)`; both equal route O. | spec/gvf.yaml | fresh points |
| D2.15 | direct_step_length with N steps equals the exact value of the discrete sum of N equal depth steps (route O), not an adaptive integral. | PLAN.md adjustment 3; spec/gvf.yaml | fresh points with N in {1, 2, 7, 64} |
| D2.16 | standard_step_depth equals the route O root of the energy balance between the two stations, on the branch of the incoming depth. | spec/step.yaml | fresh points; check the balance at the result |
| D2.17 | standard_step_profile equals a chain of standard_step_depth results at each station (route O chain). | spec/step_profile.yaml | fresh stations; compare per entry |
| D2.18 | profile_class returns the class (the classes the spec names) that follows from y against yn and yc, for the 4 sections. | spec/profile_class.yaml | fresh grid of (y, S) for each class; compare with a class table computed from route O yn and yc |
| D2.19 | rectangular_weir_discharge `Q = (2/3) Cd b sqrt(2 g) H^(3/2)`, v_notch `Q = (8/15) Cd tan(theta/2) sqrt(2 g) H^(5/2)`, broad-crested form, equal route O (weirs in exp/log form). | spec/weir.yaml formula | fresh points |
| D2.20 | rectangular_weir_head, trapezoidal_weir_head and v_notch_weir_head invert their discharge functions; trapezoidal_weir_discharge equals the strip integral of route O. | spec/weir.yaml, weir_heads.yaml | fresh points; route X brentq |
| D2.21 | culvert_full_flow_loss equals entrance + friction + exit loss of a full barrel (circle or box) by route O; culvert_outlet_control_headwater equals outlet depth + loss - L S (as the spec states). | spec/culvert.yaml formula | fresh points for circle and box |
| D2.22 | culvert_full_flow_discharge and culvert_outlet_control_discharge equal route O inverses of D2.21. | spec/culvert_inverse.yaml | fresh points; route X brentq |
| D2.23 | manning_roughness, chezy_coefficient equal the route O inverse of D2.5; mean_boundary_shear_stress equals `rho g R S`. | spec/uniform_inverse.yaml | fresh points |
| D2.24 | For every function in D2.1-D2.23, the f32 result is within spec tol of route O rounded once; where the f32 rule applies, f32 equals the f64 result rounded to f32 (D6.2). | PLAN.md C8; owner decision D45 | compare f32 against `o` of a fresh point at f32 eps |
| D2.25 | The error bound of each fixture row holds when the fixtures are replayed (`cargo test --test fixtures` or the test name the repo uses). | PLAN.md C8 | run the replay tests; count failures (SVERIF-2 may run tests, this row did not) |
| **D3** | **Edges** | | |
| D3.1 | For each of the 40 functions, NaN in any float input gives `InvalidInput` naming that input, for f32 and f64. | PLAN.md C3; spec range_notes | generated call per function and per input slot with NaN |
| D3.2 | Infinity and -infinity in any float input give `InvalidInput` (finite check), never a number, panic or hang. | spec range_notes ("finite") | same loop with +inf and -inf |
| D3.3 | 0 and negative values for every input that must be > 0 give `InvalidInput` naming the input (width, diameter, n, k, c, g, cd, discharge where > 0, density). | spec range_notes | same loop |
| D3.4 | Inputs the spec allows to be 0 (slope >= 0 in uniform, discharge >= 0 in froude, energy, force, friction, gvf; head and discharge >= 0 in weirs; side_slope >= 0 of a trapezoid; length, entrance_loss, outlet_depth >= 0) return a finite value, not an error. | spec range_notes | one call per case; check the value against the limit (D4) |
| D3.5 | The checks are in the order of the arguments and the section comes first: a call with two bad inputs reports the first one. | PLAN.md C3 | 20 calls with two bad inputs; compare `name` |
| D3.6 | Section dimensions: width, bottom_width, diameter <= 0 or non-finite, side_slope < 0 (trapezoid) or <= 0 (triangle) give `InvalidInput` with the field name. | PLAN.md C3; spec/section.yaml | loop over variants |
| D3.7 | Depth above the diameter of a circle gives `InvalidInput` with name `"depth"`; depth equal to the diameter is accepted. | PLAN.md C3; spec/section.yaml | calls at D, D(1+eps), D(1-eps) |
| D3.8 | A subnormal value in every float input does not panic, does not return NaN, and returns a value or a typed error. | task class D3 | loop with `MIN_POSITIVE/2` per slot, f32 and f64 |
| D3.9 | The largest finite value (`MAX`) in every float input does not panic and does not return NaN or infinity; a result outside the type is `NoValue`. | spec/section.yaml range_note; PLAN.md C3 | loop with `MAX` per slot |
| D3.10 | f32 overflow where f64 is fine: `Q = 5e19` gives a finite result in f32 for specific_energy (V = Q/A before squaring); at 1e-4 depth f32 gives `NoValue` and f64 gives a value. | PLAN.md C6 and hard cases | the two calls named |
| D3.11 | Circle at y/D = 1e-12 and at y = D gives values equal route O (no loss from `acos` near 1). | PLAN.md C6 and hard cases | fresh points at 1e-12 D, 1e-9 D, D(1 - 1e-12) |
| D3.12 | Circle series boundary y/D = 0.2298 and 0.23: values continuous to spec tol on both sides. | PLAN.md C6; hard cases | D2.3 points |
| D3.13 | Circle normal depth: Q equal the largest discharge returns the depth ratio of D1.15; Q above it is `NoValue`; Q between the full-flow and the largest discharge returns the shallower root. | PLAN.md C5; spec/normal.yaml | fresh Q at 3 positions per case |
| D3.14 | critical_depth, alternate_depth, sequent_depth at `Fr = 1` (depth = critical depth): the result is the same depth or a typed error as the spec says, not NaN. | PLAN.md C7 (boundary rows excluded) | calls at yc(1 +/- 1e-6) and at yc |
| D3.15 | A circle with E(D) < E(depth) gives `NoValue` for alternate_depth; a circle with M(D) < M(depth) gives `NoValue` for sequent_depth. | spec/energy.yaml, jump.yaml | fresh points on both sides of the limit |
| D3.16 | energy_discharge with energy < depth gives `InvalidInput` name `energy`. | spec/energy_curve.yaml | call with energy = depth(1 - 1e-9) and energy = depth |
| D3.17 | direct_step_length: steps = 0 gives `InvalidInput` name `steps`; steps = 1 and u32::MAX do not panic and u32::MAX does not hang in the time limit stated by the docs. | spec/gvf.yaml | calls; wall time |
| D3.18 | direct_step_length and gvf_slope at `Fr = 1`, and at `S0 = mean Sf`, give `NoValue`. | spec/gvf.yaml range_note | calls constructed from route O |
| D3.19 | standard_step_depth: dx = 0 or non-finite gives `InvalidInput` name `dx`; a subcritical depth with dx < 0 and a supercritical depth with dx > 0 give `OutOfRange` name `dx`; no root on the branch gives `NoValue`. | spec/step.yaml; PLAN.md C3 | calls for the 4 cases |
| D3.20 | standard_step_profile: empty stations, a 0 station, mixed signs, non-growing stations give `InvalidInput` name `stations`; a depths slice of other length gives `InvalidInput` name `depths`; after a step error earlier depths keep their value. | spec/step_profile.yaml | calls; compare the slice after the error |
| D3.21 | profile_class: depth equal yn or yc gives `NoValue`; solver errors of normal_depth and critical_depth propagate unchanged. | spec/profile_class.yaml | calls at yn and at yc from route O |
| D3.22 | Weirs: width <= 0, cd <= 0, g <= 0 give `InvalidInput`; angle <= 0 or >= pi gives `InvalidInput` name `angle`; head or discharge 0 gives 0. | spec/weir.yaml, weir_heads.yaml | calls at the ends and pi(1 - eps) |
| D3.23 | Culvert: diameter, span, rise <= 0 or non-finite and length, entrance_loss < 0 give `InvalidInput` (culvert checked first); negative available loss in an inverse gives `NoValue`. | spec/culvert.yaml, culvert_inverse.yaml | calls |
| D3.24 | Each variant of `Error` (InvalidInput, OutOfRange, NoValue, NoConvergence) is reachable from a public call; if NoConvergence is not reachable, the crate states why. | PLAN.md C3 | the calls of D3.3, D3.19, D3.13; for NoConvergence a search over solver-heavy calls (circle, extreme ratios); report if none found |
| D3.25 | `Display` of each variant names the input or reason; `Error::source` is `None`; the type is `Clone`, `Debug`, `PartialEq`. | PLAN.md C3 | print each; compile probe |
| D3.26 | The solver bounds hold: a root at 1e-300 and at 1e+300 times the scale returns a value or `NoValue`, within 2200 growth and 200 refinement steps, with no hang. | PLAN.md C5 | calls with extreme Q for normal_depth; wall time |
| **D4** | **Properties** | | |
| D4.1 | flow_area, wetted_perimeter, top_width (not for circle above half depth), centroid_depth are monotone in depth; flow_area and wetted_perimeter strictly rise. | spec/section.yaml; PLAN.md C9 | 1000 sorted depths per section; check |
| D4.2 | Trapezoid = rectangle + triangle: A, P_side, centroid moment add up; a trapezoid with side_slope 0 equals the rectangle. | PLAN.md route P | fresh points; relative error |
| D4.3 | Circle complements: A(y) + A(D - y) = pi D^2 / 4; T(y) = T(D - y); the half-depth centroid relation holds. | PLAN.md route P | fresh y |
| D4.4 | manning_discharge and chezy_discharge rise strictly with depth, with slope, and fall with n; scale as sqrt(S) and as k/n. | spec/uniform.yaml | sorted fresh inputs; scale tests with factor 4 |
| D4.5 | Round trip: normal_depth(manning_discharge(y)) = y within the solver bound for y below the largest-discharge depth; same for chezy; manning_roughness(manning_discharge(n)) = n. | PLAN.md route P | fresh y, n |
| D4.6 | Round trip: critical_depth(Q) gives `Q^2 T = g A^3` within spec tol; froude_number at critical depth = 1; Fr < 1 above and > 1 below critical depth. | PLAN.md route P | fresh Q |
| D4.7 | For a rectangle: yc = (Q^2 / (g b^2))^(1/3) and Emin = 1.5 yc. | field identity (textbook form named in spec/critical.yaml) | fresh Q, b; route X numpy |
| D4.8 | Specific energy has one minimum at critical depth: E(y) >= Emin for all y; E(alt(y)) = E(y); alt(alt(y)) = y; alt of a depth on one side is on the other side. | spec/energy.yaml, energy_curve.yaml | fresh y; check |
| D4.9 | energy_discharge(y, E) at y = critical depth equals max_discharge_at_energy(E); max_discharge_at_energy(minimum_specific_energy(Q)) = Q. | spec/energy_curve.yaml | fresh Q, E |
| D4.10 | Momentum balance: M(sequent(y)) = M(y); the sequent depth is on the other side of yc; sequent(sequent(y)) = y; the head loss is >= 0, is 0 only at Fr = 1, and rises with Fr. | spec/jump.yaml | fresh y |
| D4.11 | Energy loss in a rectangular jump equals `(y2 - y1)^3 / (4 y1 y2)`. | field identity (Belanger, spec/jump.yaml citations) | fresh y1; route X |
| D4.12 | Uniform flow at normal depth: gvf_slope = 0 and friction_slope = S0; at critical depth gvf_slope has a pole (NoValue, D3.18). | spec/gvf.yaml | calls at yn |
| D4.13 | The sign of gvf_slope matches the profile class: the sign of dy/dx follows the profile class table of spec/profile_class.yaml. | spec/profile_class.yaml, gvf.yaml | grid of (y, class) |
| D4.14 | direct_step_length is additive in the depth interval: L(a,c,2N) = L(a,b,N) + L(b,c,N) for the same step size; its sign matches the direction of the profile; it is 0 for equal depths. | spec/gvf.yaml | fresh depths |
| D4.15 | Standard step round trip: the result of a forward step at normal depth is the normal depth; the energy balance holds at the result; a longer step from a profile moves toward normal depth (monotone). | spec/step.yaml | fresh yn, dx |
| D4.16 | standard_step_profile with one station equals standard_step_depth at that station; the profile is monotone toward yn for M and S profiles. | spec/step_profile.yaml | fresh stations |
| D4.17 | Weir discharge rises strictly with head; rectangular scales as H^(3/2), V-notch as H^(5/2); doubling width doubles Q; the head functions invert the discharge functions (round trip within tol). | spec/weir.yaml, weir_heads.yaml | sorted fresh heads; round trips |
| D4.18 | Trapezoidal weir with side_slope 0 equals the rectangular weir; a trapezoid is rectangle + V-notch of the same cd in the strip integral. | spec/weir_heads.yaml | fresh points |
| D4.19 | Culvert loss scales as Q^2; headwater rises with Q and with L; full-flow discharge inverts full-flow loss; circle of diameter D equals a box only where the spec says the shape matches (area). | spec/culvert.yaml, culvert_inverse.yaml | fresh points; round trips |
| D4.20 | Unit neutrality: scaling lengths by a and g by 1/a-compatible factors leaves the dimensionless results (Fr, y/yc) unchanged; k = 1.486 with US inputs gives the SI discharge within the conversion tolerance. | PLAN.md C2 | fresh points; compare |
| D4.21 | f32 results equal the f64 result within a few f32 eps of the f64 value (route P f32 against f64) for the whole fresh set. | PLAN.md route P | compare per point; report the largest ratio to f32 eps |
| D4.22 | Determinism: a second call with the same arguments returns the same bits; no function reads global state. | C library comment "no stored state" | repeat 100 calls per function |
| D4.23 | Section independence: a Triangular section equals a Trapezoidal one with bottom_width tending to 0 within limits stated by the spec (a continuity check, not an identity). | PLAN.md C4 | fresh points with bottom_width 1e-9 |
| **D5** | **Bindings agree** (only surfaces present on the base) | | |
| D5.1 | C (capi/): the header exports the 40 functions of F40 in f64 and f32 (names `rm_fluidchannel_<name>` and the `_f32` form), plus `error_kind`, `error_kind_name`, `version`. | capi/include/ricemath_fluidchannel.h | `grep -o 'rm_fluidchannel_[a-z_0-9]*(' header | sort -u`; diff with F40 x {f64, f32} |
| D5.2 | C error codes: OK 0, INVALID_INPUT 1, OUT_OF_RANGE 2, NO_VALUE 3, NO_CONVERGENCE 4, NULL_POINTER 5, PANIC 6, UNKNOWN_ERROR 7; each Rust variant maps to its code and error_kind_name names it. | header `#define` lines | C program per variant (from D3.3, D3.19, D3.13, a null pointer) |
| D5.3 | C: a NaN, infinity or subnormal input gives the same code and the same detail name as Rust for each function; a null pointer gives NULL_POINTER and never crashes; the detail struct names the input. | header comments | the D3 loop through C and compare with the Rust call |
| D5.4 | C: each of the 4 section kinds (RECTANGULAR 0, TRAPEZOIDAL 1, and the other two) is accepted; an unknown kind gives INVALID_INPUT. | header `#define SECTION_*` lines | calls |
| D5.5 | wasm (wasm/src, wasm/js): the module exports `rm_fluidchannel_wasm_<name>` for every function of F40; `fluid-channel.d.ts` has a type for each; the `STATUS` object holds the same 8 codes as D5.2. | wasm/js/fluid-channel.js, .d.ts | node script: `Object.keys(STATUS)`, `functionNames` vs F40 |
| D5.6 | wasm: `FluidChannelError` carries the status code and name for each variant; f32 calls round once as in Rust. | wasm/js/fluid-channel.js | node script per variant |
| D5.7 | Go pure (go/): an exported function for each of F40 (files section.go, critical.go, uniform.go, normal.go, energy.go, jump.go, gvf.go, step.go, weir.go, culvert.go), with f32 and f64 through generics or two names; errors in errors.go map the 4 Rust variants. | go/*.go | `grep -n '^func [A-Z]' go/*.go` vs F40; note any function with no Go file (F40 members of the later specs) |
| D5.8 | Go cgo (go/cgo/): wraps the C functions and returns the same errors as Go pure. | go/cgo/fluidchannelcgo.go | `go build -tags cgo ./...`; compare 100 fresh points between pure and cgo |
| D5.9 | Python ctypes: `__init__.py` exports every function of F40 and the error classes; `__init__.pyi` types each; the error classes map the 4 variants plus NULL_POINTER, PANIC, UNKNOWN_ERROR. | python/ricemath_fluid_channel/*.py, *.pyi | `python3 -I -c` import; compare `__all__` with F40 |
| D5.10 | Each binding replays the fixtures of tests/fixtures/ within the route tolerances (C, wasm, Go, Go cgo, Python); Python equals Rust to the last bit when the spec says "equal-bit". | PLAN.md rows FCHAN-PYTHON-2 | run each replay command named in docs/c-api.md, wasm.md, go.md, python.md; count rows and failures |
| D5.11 | For 100 fresh points per function, all 5 bindings and Rust agree bit for bit (f64 and f32) or within the stated binding tolerance. | task class D5 | script; list differences |
| D5.12 | No binding adds a computation of its own (no second implementation) except Go pure, which is an independent port; each binding doc states which. | docs/*.md | read the docs; `grep` for formulas in wasm/js and python |
| D5.13 | Binding versions equal the crate version; `rm_fluidchannel_version` returns it. | header; PLAN.md | print from each binding |
| D5.15 | A MATLAB binding (matlab/, docs/matlab.md) and other binding docs (docs/perl.md, docs/excel-xll.md) are on the base but outside the five surfaces of this row; SVERIF-2 lists their exported functions against F40 and reports skipped ones (the gate log names profile_class and standard_step_profile as skipped in MATLAB). | docs/matlab.md, perl.md, excel-xll.md (names only) | `ls matlab`; the gate MATLAB step output |
| D5.14 | Missing binding functions: any member of F40 with no binding entry is listed, and marked "open row" or "finding". | task D5 | the diffs of D5.1, D5.5, D5.7, D5.9 |
| **D6** | **Docs** | | |
| D6.1 | Each public item (functions, types, constants, `Float` methods) has a doc comment with units, valid range, a citation and the f32 rule. | task D6; AGENTS.md 4 | `RUSTDOCFLAGS='-D missing_docs' cargo doc`; grep each doc for "range" and "f32" words |
| D6.2 | Each function doc says whether it computes in f64 and rounds once (published f64 coefficients: G_SERIES, F_SERIES, the unit factor) or uses the caller's type (general algorithms and types). | owner decision D45 | read docs of F40; list any silent function |
| D6.3 | Each public item has one example that compiles and passes as a doc test. | task D6 | `cargo test --doc` count vs item count |
| D6.4 | Each citation has a source, a locator and a `read` value (`direct`, `via`, `none`); no locator is written where `read: none` except `missing`. | AGENTS.md 4.1-4.2 | `grep -n 'locator\|read:' spec/*.yaml`; check pairs |
| D6.5 | Every spec has the 13 fields name, module, status, row, functions, signatures, summary, fixture, formula, range_note, citations, validation, types. | task text (spec fields) | script over spec/*.yaml |
| D6.6 | Each spec signature equals the Rust signature in source (names, argument order, generic bound `T: Float`). | spec signatures | `grep -n 'pub fn <name>' src/` vs spec text |
| D6.7 | Each spec range_note equals what the code does (D3 results confirm it). | spec range_note | D3 statements |
| D6.8 | The docs state that the crate is unit-neutral, that `g` and `k` are inputs (k = 1 SI, 1.486 US), that side slopes are horizontal over vertical and angles are in radians. | PLAN.md C2 | `grep` in README.md and crate doc |
| D6.9 | No design-code factor, clause or table appears in code or docs; the weir coefficient and n are caller inputs. | AGENTS.md 1.4; PLAN.md adjustment 2 | `grep -rniE 'kindsvater|rehbock|table [0-9]|clause' src docs README.md` |
| D6.10 | PROVENANCE.md names each source used (mpmath, numpy, scipy, books); no source in the denylist is named as read. | PROVENANCE.md; AGENTS.md 1.2 | read; `grep -rni 'numerical recipes\|gsl'` shows only the denylist notes |
| D6.11 | README.md has the table of functions and the f32/f64 statement; CHANGELOG.md exists; docs/validation-report.json is current (the gate compares it). | PLAN.md rows RELEASE-0-1 | `bash tools/gate.sh`; diff of the report |
| D6.12 | PLAN.md statements still true: "all rows done", "no bindings", "27 functions", "Not in 0.1: profile classification, bindings, Python". Each false sentence is a doc finding. | PLAN.md l.4, 39-41, 115, "Not in 0.1" | read PLAN.md against D1.8, D5.x |
| D6.13 | Code and docs name no build machine, no development branch, no absolute path of a machine. | AGENTS.md 1.6; task limits | `grep -rnE '/home/|/Users/|/data/' src docs README.md tools` |
| D6.14 | Each binding doc (docs/c-api.md, wasm.md, go.md, python.md) has a checked example and states error mapping. | PLAN.md rows C-LIBRARY, WASM, PYTHON | run each example; read the mapping table |
| **D7** | **Tests mean what they say** | | |
| D7.1 | Every fixture value comes from the oracle: tests/fixtures/MANIFEST sha256 of values.tsv and values_f32.tsv and of the generator sources matches. | AGENTS.md 2.3 | `python3 tools/check_fixtures.py` exits 0 |
| D7.2 | The fixture header names generator, version, Python, mpmath, numpy, scipy versions, date and precision; versions equal PROVENANCE.md (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1). | AGENTS.md 2.5; PROVENANCE.md | `head` of the two files |
| D7.3 | The fixture files have 2342 rows each and cover each of the 27 original functions (and the later functions in tests/data/); columns as in PLAN.md C7. | PLAN.md C7 | `wc -l`; `cut -f1 | sort | uniq -c` vs F40 |
| D7.4 | Each row holds a bound `k eps scale` with k >= 16 (64 for a solver result); no test uses a tolerance wider than the row's bound. | PLAN.md C8 | scan test sources for numeric tolerance literals (SVERIF-2 may read tests/ in its own row) |
| D7.5 | No fixture row was produced by calling the crate (route independence: routes O and S share no code with the crate). | AGENTS.md 2.4 | `grep -rn 'ricemath' tools/oracle/` shows no import |
| D7.6 | No test has `#[ignore]` without a reason string; no test is skipped by a cfg that hides it in the gate. | task D7 | `grep -rn '#\[ignore' tests src capi wasm` |
| D7.7 | Each hard case of PLAN.md (circle 1e-12 and full depth, Q = 5e19, two roots, weak jump, series boundary, standard steps against the flow) has at least one fixture row or test. | PLAN.md hard cases | grep the variant and argument values in values.tsv |
| D7.8 | `replay_guard` (named in PLAN.md) proves the textbook forms fail the hard rows. | PLAN.md hard cases | run it; it passes |
| D7.9 | Mutation check: mutants at the bar named in the task text are recorded in docs/mutants/; a fresh sample of 20 mutants of 5 functions is caught. | task text "mutants at the bar"; docs/mutants | read docs/mutants; run `cargo mutants` on a sample if time allows |
| D7.10 | The gate runs: `tools/gate.sh` exits 0 and its last line is GATE GREEN; lint standard v1 (`tools/lint/check_lints.py`, with `--self-test`) passes with no `allow` attribute outside the baseline exception (src/float.rs `from_f64` cast). | AGENTS.md; PLAN.md "Lint standard v1" | run the gate with run-local TMPDIR and XDG_CACHE_HOME; `grep -rn 'allow(' src` |
| D7.11 | Unit tests in src/ also run in no_std mode and use `Float` or `libm`, not `std` float methods. | AGENTS.md 3.8 | `cargo test --no-default-features` |
| D7.12 | Every statement D1 to D6 that SVERIF-2 marks pass has a command output or value kept in its report; "not run" is not "pass". | this document | read the SVERIF-2 report |
