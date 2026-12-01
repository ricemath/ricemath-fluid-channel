//! Uniform flow: the discharge by Manning's and by Chezy's equation at a depth, and the
//! critical slope.
//!
//! Status: planned. Row `UNIFORM-FLOW` writes this module and its test file
//! `tests/uniform.rs`, and sets `status: implemented` in `spec/uniform.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn manning_discharge<T: Float>(section: Section<T>, depth: T, n: T, slope: T, k: T) -> Result<T, Error>
//! pub fn chezy_discharge<T: Float>(section: Section<T>, depth: T, c: T, slope: T) -> Result<T, Error>
//! pub fn critical_slope<T: Float>(section: Section<T>, discharge: T, n: T, k: T, g: T) -> Result<T, Error>
//! ```
//!
//! `n` is Manning's roughness coefficient, `slope` the bed slope (the sine or the tangent of
//! the bed angle: the caller's choice), `k` the unit factor of Manning's equation (1 for SI
//! units; 1.486 for US customary units: the caller gives it, the crate has no unit system),
//! `c` Chezy's coefficient and `g` the gravitational acceleration.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. The column `variant` names the section (`rect/3`, `trap/2/1.5`, `tri/0.75`,
//! `circ/1.2`); `tests/common/mod.rs` has `common::section::<T>(variant)`. The arguments
//! `a1`.. are the numeric arguments after `section`, in the order of the signature.
//!
//! `manning_discharge`, in this order:
//!
//! 1. `let geo = crate::section::geometry(section, depth)?;` (it checks the section and the
//!    depth), then `crate::error::check_positive("n", n)`,
//!    `crate::error::check_non_negative("slope", slope)`, `check_positive("k", k)`.
//! 2. `let c = (geo.area / geo.perimeter).cbrt();` then
//!    `crate::error::value(k / n * geo.area * (c * c) * slope.sqrt())` (left to right).
//!
//! `chezy_discharge`: the geometry as above, then `check_positive("c", c)`,
//! `check_non_negative("slope", slope)`; then
//! `value(c * geo.area * (geo.area / geo.perimeter * slope).sqrt())`.
//!
//! `critical_slope`: the slope at which the normal depth is the critical depth.
//! `crate::section::check_section(section)?`, then `check_positive` of `discharge`, `n`, `k`,
//! `g` in this order; `let yc = crate::critical::critical_depth(section, discharge, g)?;`
//! `let geo = crate::section::geometry(section, yc)?;` `let c = (geo.area /
//! geo.perimeter).cbrt();` `let u = n * discharge / (k * geo.area * (c * c));` then
//! `value(u * u)`.
