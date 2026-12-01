//! Specific energy and the alternate depth (the other depth with the same specific energy).
//!
//! Status: planned. Row `SPECIFIC-ENERGY` writes this module and its test file
//! `tests/energy.rs`, and sets `status: implemented` in `spec/energy.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn specific_energy<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! pub fn alternate_depth<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! ```
//!
//! `E(y) = y + V^2 / (2 g)` with `V = Q / A`. `E` falls from infinity to its least value at
//! the critical depth `yc`, then rises. The alternate depth of a subcritical depth
//! (`depth > yc`) is the supercritical depth with the same `E`, and the other way round. A
//! circle has no alternate depth when `E(D)` is below `E(depth)`: `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; the column `variant` names the section (`common::section::<T>(variant)`); `a1`..
//! are the arguments after `section`. Rows within 1e-4 of the critical depth are not in the
//! fixtures.
//!
//! `specific_energy`: `let geo = crate::section::geometry(section, depth)?;` then
//! `crate::error::check_non_negative("discharge", discharge)`,
//! `crate::error::check_positive("g", g)`; `let v = discharge / geo.area;`
//! `crate::error::value(depth + v * v / (g + g))`. Do not form `Q * Q`: it overflows in `f32`
//! where the result is finite (a fixture row checks this).
//!
//! `alternate_depth`, in this order:
//!
//! 1. The checks as `specific_energy`, but `check_positive("discharge", discharge)`.
//! 2. `let e1 = <E at depth>;` `let yc = crate::critical::critical_depth(section, discharge,
//!    g)?;` a closure `e(y)` gives `E(y)` as in `specific_energy`.
//! 3. `depth > yc`: `crate::solve::solve_monotone(e, yc * T::HALF, yc, Grow::Down, e1)`.
//! 4. `depth <= yc`, open sections: `solve_monotone(e, yc, yc * T::TWO, Grow::Up, e1)`;
//!    circle of diameter `d`: `e(d)? < e1` is `Error::NoValue`, else
//!    `solve_monotone(e, yc, d, Grow::No, e1)`.
//! 5. The result goes through `crate::error::value`.
