//! Gradually varied flow: the friction slope, the slope of the water surface profile and the
//! length of a profile by the direct step method.
//!
//! Status: planned. Row `GVF-DIRECT-STEP` writes this module and its test file
//! `tests/gvf.rs`, and sets `status: implemented` in `spec/gvf.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn friction_slope<T: Float>(section: Section<T>, depth: T, discharge: T, n: T, k: T) -> Result<T, Error>
//! pub fn gvf_slope<T: Float>(section: Section<T>, depth: T, discharge: T, n: T, slope: T, k: T, g: T) -> Result<T, Error>
//! pub fn direct_step_length<T: Float>(section: Section<T>, discharge: T, n: T, slope: T, k: T, g: T, depths: [T; 2], steps: u32) -> Result<T, Error>
//! ```
//!
//! `Sf = (n Q / (k A R^(2/3)))^2` (Manning), `dy/dx = (S0 - Sf) / (1 - Fr^2)` with `x` along
//! the flow and `S0` the bed slope (`slope`; negative for an adverse bed). The direct step
//! method splits `depths = [start, end]` into `steps` equal depth steps and sums
//! `dx = (E1 - E0) / (S0 - (Sf0 + Sf1) / 2)` (`E` the specific energy): the result is the
//! distance from the start depth to the end depth along the flow (negative when the end is
//! upstream). It is the discrete method with its stated number of steps, not the exact
//! integral.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; the column `variant` names the section (`common::section::<T>(variant)`), for
//! `direct_step_length` followed by `@<steps>` (`common::steps(variant)`); `a1`.. are the
//! numeric arguments after `section` (for `direct_step_length`: `discharge, n, slope, k, g,
//! start, end`). Rows within 1e-4 of `Fr = 1` are not in the fixtures.
//!
//! `friction_slope`: `let geo = crate::section::geometry(section, depth)?;` then
//! `check_non_negative("discharge", ..)`, `check_positive("n", ..)`, `check_positive("k", ..)`
//! (`crate::error`); `let c = (geo.area / geo.perimeter).cbrt();`
//! `let u = n * discharge / (k * geo.area * (c * c));` `value(u * u)`.
//!
//! `gvf_slope`: the geometry, then `check_non_negative("discharge")`, `check_positive("n")`,
//! `check_finite("slope")`, `check_positive("k")`, `check_positive("g")`; `sf` as
//! `friction_slope`; `fr` as `crate::critical::froude_number`; `let den = T::ONE - fr * fr;`
//! a `den` of 0 is `Error::NoValue`; `value((slope - sf) / den)`.
//!
//! `direct_step_length`, in this order:
//!
//! 1. `crate::section::check_section(section)?`; `check_positive("discharge")`,
//!    `check_positive("n")`, `check_finite("slope")`, `check_positive("k")`,
//!    `check_positive("g")`, `check_positive("depth_start", depths[0])`,
//!    `check_positive("depth_end", depths[1])` (use `let [start, end] = depths;`, no
//!    indexing); `steps == 0` is `Error::InvalidInput { name: "steps", .. }`. A depth above
//!    the diameter of a circle gives the `"depth"` error of `crate::section::geometry`.
//! 2. `let nn = T::from_f64(f64::from(steps));` `y0 = start`, `e0 = E(y0)`, `f0 = Sf(y0)`
//!    (`E(y) = y + v * v / (g + g)`, `v = Q / A`; `Sf` as `friction_slope`), `total = 0`.
//! 3. For `i` in `1..=steps`: `y1 = end` when `i == steps`, else
//!    `start + (end - start) * (T::from_f64(f64::from(i)) / nn)`; `e1 = E(y1)`, `f1 = Sf(y1)`;
//!    `let den = slope - (f0 + f1) * T::HALF;` a `den` of 0 is `Error::NoValue`;
//!    `total = total + (e1 - e0) / den;` then `e0 = e1`, `f0 = f1`.
//! 4. `value(total)`. No allocation.
