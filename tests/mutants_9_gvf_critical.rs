//! Boundary pin for `profile_class` (row 9): a depth exactly at the critical depth is an error,
//! so the `>` to `>=` mutants of `profile_class` are equivalent (see `docs/mutants/9-gvf-critical.md`).

use ricemath_fluid_channel::section::Section;
use ricemath_fluid_channel::{critical_depth, profile_class};

#[test]
fn profile_class_at_the_critical_depth_is_an_error() {
    let s = Section::Rectangular { width: 2.0_f64 };
    let yc = critical_depth(s, 3.0, 9.81).unwrap();
    assert!(profile_class(s, yc, 3.0, 0.013, 0.001, 1.0, 9.81).is_err());
    assert!(profile_class(s, yc, 3.0, 0.013, 0.0, 1.0, 9.81).is_err());
}
