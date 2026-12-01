//! The hydraulic jump: the specific force (momentum function), the sequent depth and the
//! energy loss of the jump.
//!
//! Status: planned. Row `HYDRAULIC-JUMP` writes this module and its test file
//! `tests/jump.rs`, and sets `status: implemented` in `spec/jump.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn specific_force<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! pub fn sequent_depth<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! pub fn jump_head_loss<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! ```
//!
//! `M(y) = Q^2 / (g A) + A ybar` (ybar: `crate::section::centroid_depth`; `A ybar` is the
//! field `first_moment` of `crate::section::Geometry`). `M` falls to its least value at the
//! critical depth `yc`, then rises. A jump keeps `M`: the sequent depth of `depth` is the
//! other depth with the same `M`. A circle has no sequent depth when `M(D)` is below
//! `M(depth)`: `Error::NoValue`. The loss is `E(lower) - E(upper) >= 0` of the two depths,
//! with `E(y) = y + V^2 / (2 g)`, `V = Q / A`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; the column `variant` names the section (`common::section::<T>(variant)`); `a1`..
//! are the arguments after `section`. Rows within 1e-4 of the critical depth are not in the
//! fixtures.
//!
//! `specific_force`: `let geo = crate::section::geometry(section, depth)?;` then
//! `crate::error::check_non_negative("discharge", discharge)`,
//! `crate::error::check_positive("g", g)`; then
//! `crate::error::value(discharge / geo.area * discharge / g + geo.first_moment)`.
//!
//! `sequent_depth`, in this order:
//!
//! 1. The checks as `specific_force`, but `check_positive("discharge", discharge)`.
//! 2. Rectangle: `let v = discharge / geo.area; let f2 = v * v / (g * depth);` and
//!    `depth * (T::from_f64(4.0) * f2) / ((T::ONE + T::from_f64(8.0) * f2).sqrt() + T::ONE)`
//!    (the Belanger form `y (sqrt(1 + 8 F^2) - 1) / 2` without its cancellation at a small
//!    `F`; a fixture row checks this).
//! 3. Other sections: `let m1 = <M at depth>;` `let yc =
//!    crate::critical::critical_depth(section, discharge, g)?;` a closure `m(y)` as in
//!    `specific_force`; `depth > yc`: `crate::solve::solve_monotone(m, yc * T::HALF, yc,
//!    Grow::Down, m1)`; else open sections `solve_monotone(m, yc, yc * T::TWO, Grow::Up, m1)`,
//!    circle of diameter `d`: `m(d)? < m1` is `Error::NoValue`, else
//!    `solve_monotone(m, yc, d, Grow::No, m1)`.
//! 4. The result goes through `crate::error::value`.
//!
//! `jump_head_loss`: `let y2 = sequent_depth(section, depth, discharge, g)?;` `lo` and `hi`
//! the smaller and the larger of `depth` and `y2`. Rectangle: `let d = hi - lo;`
//! `value(d * d * d / (T::from_f64(4.0) * lo * hi))`. Other sections: `(E(lo) - E(hi)).abs()`
//! with `E` as above, through `value`.
