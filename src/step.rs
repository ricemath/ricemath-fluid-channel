//! The standard step method: the depth at a station a distance `dx` from a station of known
//! depth (one step of a water surface profile).
//!
//! Status: planned. Row `STANDARD-STEP` writes this module and its test file
//! `tests/step.rs`, and sets `status: implemented` in `spec/step.yaml`. Nothing else is in
//! this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn standard_step_depth<T: Float>(section: Section<T>, discharge: T, n: T, slope: T, k: T, g: T, depth: T, dx: T) -> Result<T, Error>
//! ```
//!
//! The energy equation between station 1 (depth `depth`) and station 2 at the distance `dx`
//! upstream (`dx > 0`) or downstream (`dx < 0`), with the bed `S0 dx` higher upstream and the
//! mean friction slope: `E2 - dx Sf2 / 2 = E1 + dx Sf1 / 2 - S0 dx`, `E` the specific energy,
//! `Sf` the Manning friction slope. A subcritical depth (above the critical depth `yc`) is
//! stepped upstream (`dx > 0`), a supercritical depth downstream (`dx < 0`); the other
//! direction is `Error::OutOfRange { name: "dx", .. }`. The result is the root on the same
//! side of `yc`; when there is none (the profile reaches the critical depth within `dx`), the
//! result is `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `standard_step_depth`; the column `variant` names the section
//! (`common::section::<T>(variant)`); `a1`..`a7` are `discharge, n, slope, k, g, depth, dx`.
//! Rows within 1e-4 of the critical depth or of the end of the branch are not in the
//! fixtures.
//!
//! In this order:
//!
//! 1. `crate::section::check_section(section)?`; `check_positive` of `discharge`, `n`;
//!    `check_finite("slope")`; `check_positive` of `k`, `g`; `crate::section::geometry(section,
//!    depth)?` (it checks `depth`); `check_finite("dx")` and `dx == 0` is
//!    `Error::InvalidInput { name: "dx", .. }`.
//! 2. `let yc = crate::critical::critical_depth(section, discharge, g)?;` `let sub = depth >
//!    yc;` `sub != (dx > 0)` is `Error::OutOfRange { name: "dx", .. }`.
//! 3. `E(y) = y + v * v / (g + g)` (`v = Q / A`); `Sf(y) = u * u` with `c = (A / P).cbrt()`,
//!    `u = n * Q / (k * A * (c * c))`; `let rhs = E(depth) + dx * Sf(depth) * T::HALF - slope *
//!    dx;` the closure `f(y) = E(y) - dx * Sf(y) * T::HALF`. `f(yc) > rhs` is `Error::NoValue`.
//! 4. Supercritical: `crate::solve::solve_monotone(f, yc * T::HALF, yc, Grow::Down, rhs)`.
//!    Subcritical, open sections: `solve_monotone(f, yc, yc * T::TWO, Grow::Up, rhs)`; circle
//!    of diameter `d`: `f(d)? < rhs` is `Error::NoValue`, else `solve_monotone(f, yc, d,
//!    Grow::No, rhs)`.
//! 5. The result goes through `crate::error::value`.
