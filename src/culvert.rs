//! Culverts under outlet control with the barrel flowing full: the head loss through the
//! barrel and the headwater depth (the energy equation of the barrel).
//!
//! Status: planned. Row `CULVERT-OUTLET-CONTROL` writes this module and its test file
//! `tests/culvert.rs`, and sets `status: implemented` in `spec/culvert.yaml`. Nothing else is
//! in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! #[non_exhaustive]
//! pub enum Barrel<T> { Circular { diameter: T }, Box { span: T, rise: T } }
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Culvert<T> { pub barrel: Barrel<T>, pub length: T, pub n: T, pub entrance_loss: T }
//! pub fn culvert_full_flow_loss<T: Float>(culvert: Culvert<T>, discharge: T, k: T, g: T) -> Result<T, Error>
//! pub fn culvert_outlet_control_headwater<T: Float>(culvert: Culvert<T>, discharge: T, k: T, g: T, outlet_depth: T, slope: T) -> Result<T, Error>
//! ```
//!
//! Every variant and field has a doc comment. The loss of a full barrel is
//! `H = (1 + ke + 2 g n^2 L / (k^2 R^(4/3))) V^2 / (2 g)` (entrance loss coefficient `ke`,
//! exit loss 1, Manning friction with the unit factor `k`), `V = Q / A`, `R = A / P` of the
//! full barrel: circle `A = pi D^2 / 4`, `P = pi D`; box `A = span * rise`,
//! `P = 2 (span + rise)`. The headwater depth above the inlet invert is
//! `HW = outlet_depth + H - L S` (`S` the barrel slope). The inlet control equations of the
//! FHWA manual and its coefficient tables are not in release 0.1 (`PLAN.md`).
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. The column `variant` names the barrel: `circ/<diameter>` or `box/<span>/<rise>`
//! (the test file parses it: the text after the kind, split at `/`, each part parsed as `f64`
//! and converted with `T::from_f64`). `a1`..`a8` are `discharge, length, n, entrance_loss, k,
//! g` (and `outlet_depth, slope`): the test builds `Culvert { barrel, length: a[1], n: a[2],
//! entrance_loss: a[3] }` and calls `(culvert, a[0], a[4], a[5])` (and `a[6], a[7]`).
//!
//! Checks first (`crate::error`): the barrel (`check_positive` of `diameter`, or of `span`
//! then `rise`), `check_non_negative("length")`, `check_positive("n")`,
//! `check_non_negative("entrance_loss")`, then `check_non_negative("discharge")`,
//! `check_positive("k")`, `check_positive("g")` (and `check_non_negative("outlet_depth")`,
//! `check_finite("slope")`). Then (left to right):
//!
//! 1. Box: `a = span * rise`, `p = (span + rise) * T::TWO`; circle:
//!    `a = T::PI * T::from_f64(0.25) * (d * d)`, `p = T::PI * d`.
//! 2. `let c = (a / p).cbrt(); let v = discharge / a;`
//!    `let fric = (g + g) * (n * n) * length / (k * k * (c * c * c * c));`
//!    `let loss = (T::ONE + entrance_loss + fric) * (v * v) / (g + g);` `value(loss)`.
//! 3. Headwater: `value(outlet_depth + loss - length * slope)` (it may be below 0: the caller
//!    compares it with inlet control).
