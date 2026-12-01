//! The normal depth of uniform flow by Manning's and by Chezy's equation (an inverse solve).
//!
//! Status: planned. Row `NORMAL-DEPTH` writes this module and its test file
//! `tests/normal.rs`, and sets `status: implemented` in `spec/normal.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! /// The depth ratio y / D of the largest Manning discharge of a circular section.
//! pub const MANNING_MAX_DISCHARGE_DEPTH_RATIO: f64 = 0.938_181_216_160_607_1;
//! /// The depth ratio y / D of the largest Chezy discharge of a circular section.
//! pub const CHEZY_MAX_DISCHARGE_DEPTH_RATIO: f64 = 0.949_713_845_237_237_9;
//! pub fn normal_depth<T: Float>(section: Section<T>, discharge: T, n: T, slope: T, k: T) -> Result<T, Error>
//! pub fn chezy_normal_depth<T: Float>(section: Section<T>, discharge: T, c: T, slope: T) -> Result<T, Error>
//! ```
//!
//! The two ratios are the roots of `5 theta (1 - cos theta) = 2 (theta - sin theta)` and
//! `3 theta (1 - cos theta) = theta - sin theta` (theta the full central angle), as
//! `y / D = (1 - cos(theta / 2)) / 2`; the generator of the seed computed them at 60 digits.
//! Above that depth the discharge of a circle falls again: the function gives the depth on the
//! rising branch (the smaller depth), and a discharge above the largest one is
//! `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; the column `variant` names the section (`common::section::<T>(variant)`); `a1`..
//! are the arguments after `section`. Rows within 1e-4 of the largest discharge of a circle
//! are not in the fixtures.
//!
//! `normal_depth`, in this order:
//!
//! 1. `crate::section::check_section(section)?`, then `crate::error::check_positive` of
//!    `discharge`, `n`, `slope` and `k`, in this order.
//! 2. `let t = discharge * n / (k * slope.sqrt());` and the conveyance
//!    `h(y) = A * (c * c)` with `c = (A / P).cbrt()` from `crate::section::geometry(section,
//!    y)?` (a closure that returns `Result<T, Error>`).
//! 3. Open sections: `if h(1)? < t` call `crate::solve::solve_monotone(h, 1, 2, Grow::Up, t)`,
//!    else `solve_monotone(h, 0.5, 1, Grow::Down, t)` (`T::ONE`, `T::TWO`, `T::HALF`).
//! 4. Circle of diameter `d`: `let ym = T::from_f64(MANNING_MAX_DISCHARGE_DEPTH_RATIO) * d;`
//!    `h(ym)? < t` is `Error::NoValue`; else `solve_monotone(h, ym * T::HALF, ym,
//!    Grow::Down, t)`.
//! 5. The result goes through `crate::error::value`.
//!
//! `chezy_normal_depth`: the same with `check_positive` of `discharge`, `c`, `slope`;
//! `t = discharge / (c * slope.sqrt())`, `h(y) = A * (A / P).sqrt()` and
//! `CHEZY_MAX_DISCHARGE_DEPTH_RATIO`.
