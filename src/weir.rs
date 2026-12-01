//! Weirs: the discharge over a sharp-crested rectangular weir, a sharp-crested V-notch weir
//! and a broad-crested weir, and the head over a sharp-crested rectangular weir.
//!
//! Status: planned. Row `WEIRS` writes this module and its test file `tests/weir.rs`, and sets
//! `status: implemented` in `spec/weir.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rectangular_weir_discharge<T: Float>(width: T, head: T, cd: T, g: T) -> Result<T, Error>
//! pub fn v_notch_weir_discharge<T: Float>(angle: T, head: T, cd: T, g: T) -> Result<T, Error>
//! pub fn broad_crested_weir_discharge<T: Float>(width: T, head: T, cd: T, g: T) -> Result<T, Error>
//! pub fn rectangular_weir_head<T: Float>(width: T, discharge: T, cd: T, g: T) -> Result<T, Error>
//! ```
//!
//! The discharge coefficient `cd` is an input of the caller: the crate has no table or
//! correlation of weir coefficients in release 0.1 (`PLAN.md`). `angle` is the full notch
//! angle in radians. `head` is the head over the crest (or the vertex) upstream of the weir.
//!
//! ```text
//! sharp-crested rectangular: Q = cd (2/3) sqrt(2 g) b H^(3/2)
//! V-notch:                   Q = cd (8/15) sqrt(2 g) tan(angle / 2) H^(5/2)
//! broad-crested:             Q = cd b sqrt(g) (2 H / 3)^(3/2)
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; variant `-`; `a1`..`a4` are the arguments in the order of the signature.
//!
//! Checks first, in the order of the arguments (`crate::error`): `check_positive("width")`
//! (`"angle"`: finite and `0 < angle < T::PI`, else `Error::InvalidInput { name: "angle", .. }`),
//! `check_non_negative("head")` (`"discharge"` for the head function), `check_positive("cd")`,
//! `check_positive("g")`. Then, each through `crate::error::value` (left to right):
//!
//! - rectangular: `T::TWO / T::from_f64(3.0) * cd * width * (g + g).sqrt() * (head * head.sqrt())`
//! - V-notch: `T::from_f64(8.0) / T::from_f64(15.0) * cd * (angle * T::HALF).tan() * (g + g).sqrt() * (head * head * head.sqrt())`
//! - broad-crested: `let w = head * T::TWO / T::from_f64(3.0);` `cd * width * g.sqrt() * (w * w.sqrt())`
//! - head: `let u = discharge * T::from_f64(3.0) / (cd * T::TWO * width * (g + g).sqrt());`
//!   `let c = u.cbrt();` `c * c`
