//! The private bracketing solver of the inverse functions.
//!
//! Design point C5 (`PLAN.md`). [`solve_monotone`] finds `x` with `f(x) = target` for a
//! function `f` that is monotonic (rising or falling) between the ends of a bracket. Its
//! rule, in this order:
//!
//! 1. `f(lo)` and `f(hi)`. An error of `f` passes through unchanged (also in the later steps).
//! 2. The target is "inside" when it is between `f(lo)` and `f(hi)`, the ends included. When
//!    it is not inside, the bracket grows by [`Grow`]: `Up` sets `lo = hi` and `hi = 2 * hi`;
//!    `Down` sets `hi = lo` and `lo = lo / 2`; `No` does not grow. The growth stops with
//!    [`Error::NoValue`] when `hi` is not finite, when `lo` is 0, after 2200 growth steps, or
//!    at once for `No`.
//! 3. When `f(lo)` or `f(hi)` is equal to the target, that end is the result.
//! 4. Refinement, at most 200 steps; then [`Error::NoConvergence`]. A step takes the Illinois
//!    point (false position with the weight of an end halved when the same end moved two
//!    times in a row). It takes the middle of the bracket when the Illinois point is not
//!    strictly inside the bracket, or when the bracket is wider than half of its width two
//!    steps before (so the first step is a bisection). The new point replaces the end whose value has the same side of the target.
//!    The refinement stops when `f(x)` is equal to the target (result `x`), when the new point
//!    is equal to an end, or when `hi - lo <= 2 * EPSILON * max(|lo|, |hi|)`; the result is
//!    then the end whose value is nearer to the target.
//!
//! The solver uses no allocation and no other crate. The result is the root of the computed
//! `f` to the rounding of the bracket; the error that the rounding of `f` adds is the
//! condition of the problem (the fixture scale of an inverse function, `PLAN.md` design
//! point C8). [`crate::critical::critical_depth`] of the seed uses it; the rows of the
//! inverse functions call it the same way.

use crate::error::Error;
use crate::float::Float;

/// How the bracket of [`solve_monotone`] may grow when the target is not inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grow {
    /// The bracket does not grow: a target outside it gives `Error::NoValue`.
    No,
    /// `lo = hi`, `hi = 2 * hi` until the target is inside (a branch that ends at infinity).
    Up,
    /// `hi = lo`, `lo = lo / 2` until the target is inside (a branch that ends at 0).
    Down,
}

const GROWTH_STEPS: usize = 2200;
const REFINE_STEPS: usize = 200;

fn inside<T: Float>(a: T, b: T, target: T) -> bool {
    (a <= target && target <= b) || (b <= target && target <= a)
}

/// Grows the bracket `[lo, hi]` by `grow` until `target` is between `f(lo)` and `f(hi)`
/// (step 2 of the module doc). Returns the bracket and the two values of `f`.
fn grow_bracket<T: Float, F: Fn(T) -> Result<T, Error>>(
    f: &F,
    bracket: (T, T),
    grow: Grow,
    target: T,
) -> Result<(T, T, T, T), Error> {
    let (mut lo, mut hi) = bracket;
    let mut f_lo = f(lo)?;
    let mut f_hi = f(hi)?;
    let mut steps = 0;
    while !inside(f_lo, f_hi, target) {
        steps += 1;
        if grow == Grow::No || steps > GROWTH_STEPS {
            return Err(no_value());
        }
        if grow == Grow::Up {
            lo = hi;
            f_lo = f_hi;
            hi = hi * T::TWO;
            if !hi.is_finite() {
                return Err(no_value());
            }
            f_hi = f(hi)?;
        } else {
            hi = lo;
            f_hi = f_lo;
            lo = lo * T::HALF;
            if lo == T::ZERO {
                return Err(no_value());
            }
            f_lo = f(lo)?;
        }
    }
    Ok((lo, hi, f_lo, f_hi))
}

/// Returns `x` in the bracket (after growth) with `f(x) = target`, for `f` monotonic in it.
/// The rule is in the module doc.
pub(crate) fn solve_monotone<T: Float, F: Fn(T) -> Result<T, Error>>(
    f: F,
    lo: T,
    hi: T,
    grow: Grow,
    target: T,
) -> Result<T, Error> {
    let (mut lo, mut hi, f_lo, f_hi) = grow_bracket(&f, (lo, hi), grow, target)?;
    if f_lo == target {
        return Ok(lo);
    }
    if f_hi == target {
        return Ok(hi);
    }
    // Residuals; the sign of `g_lo` is the side of `lo`.
    let (mut g_lo, mut g_hi) = (f_lo - target, f_hi - target);
    let (mut w_lo, mut w_hi) = (g_lo, g_hi);
    let lo_side_negative = g_lo <= T::ZERO;
    let mut last_end = 0_i8; // -1: lo moved, 1: hi moved
    let (mut width_2, mut width_1) = (hi - lo, hi - lo);
    for _ in 0..REFINE_STEPS {
        let width = hi - lo;
        if width <= T::TWO * T::EPSILON * lo.abs().max(hi.abs()) {
            break;
        }
        let mut x = hi - w_hi * (width / (w_hi - w_lo));
        let strictly_inside = x > lo && x < hi;
        if !strictly_inside || width > T::HALF * width_2 {
            x = lo + width * T::HALF;
        }
        width_2 = width_1;
        width_1 = width;
        if x <= lo || x >= hi {
            break;
        }
        let fx = f(x)?;
        if fx == target {
            return Ok(x);
        }
        let gx = fx - target;
        if (gx < T::ZERO) == lo_side_negative {
            lo = x;
            g_lo = gx;
            w_lo = gx;
            if last_end == -1 {
                w_hi = w_hi * T::HALF;
            }
            last_end = -1;
        } else {
            hi = x;
            g_hi = gx;
            w_hi = gx;
            if last_end == 1 {
                w_lo = w_lo * T::HALF;
            }
            last_end = 1;
        }
        if hi - lo <= T::TWO * T::EPSILON * lo.abs().max(hi.abs()) {
            return Ok(if g_lo.abs() <= g_hi.abs() { lo } else { hi });
        }
    }
    if hi - lo <= T::TWO * T::EPSILON * lo.abs().max(hi.abs()) || lo + (hi - lo) * T::HALF <= lo {
        return Ok(if g_lo.abs() <= g_hi.abs() { lo } else { hi });
    }
    Err(Error::NoConvergence {
        reason: "the bracketing solver reached its step limit",
    })
}

fn no_value() -> Error {
    Error::NoValue {
        reason: "no value of the branch gives the target",
    }
}

#[cfg(test)]
mod tests {
    use super::{Grow, solve_monotone};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn exact_targets_return_before_residual_sign_tests() {
        use core::cell::Cell;
        // Given an identity (or its reflection), endpoints take two evaluations;
        // when the midpoint is the target, exactly one refinement probe is needed.
        for reflected in [false, true] {
            for (target, expected, evaluations) in
                [(0.0_f64, 0.0_f64, 2), (2.0, 2.0, 2), (1.0, 1.0, 3)]
            {
                let calls = Cell::new(0);
                let got = solve_monotone(
                    |x| {
                        calls.set(calls.get() + 1);
                        Ok(if reflected { 2.0 - x } else { x })
                    },
                    0.0,
                    2.0,
                    Grow::No,
                    if reflected { 2.0 - target } else { target },
                )
                .unwrap();
                assert_eq!(got.to_bits(), expected.to_bits());
                assert_eq!(calls.get(), evaluations);
            }
        }
    }

    fn close(a: f64, b: f64, rel: f64) -> bool {
        Float::abs(a - b) <= rel * Float::abs(b)
    }

    #[test]
    fn rising_and_falling() {
        let x = solve_monotone(|x: f64| Ok(x * x + x), 0.0, 10.0, Grow::No, 6.0).unwrap();
        assert!(close(x, 2.0, 4.0 * f64::EPSILON), "{x}");
        let x = solve_monotone(|x: f64| Ok(1.0 / x), 0.25, 4.0, Grow::No, 3.0).unwrap();
        assert!(close(x, 1.0 / 3.0, 4.0 * f64::EPSILON), "{x}");
        let x = solve_monotone(|x: f32| Ok(x * x * x), 0.0, 2.0, Grow::No, 0.125).unwrap();
        assert!(
            close(f64::from(x), 0.5, 4.0 * f64::from(f32::EPSILON)),
            "{x}"
        );
    }

    #[test]
    fn ends_and_no_value() {
        assert_eq!(
            solve_monotone(|x: f64| Ok(x + 1.0), 0.0, 1.0, Grow::No, 1.0),
            Ok(0.0)
        );
        assert_eq!(
            solve_monotone(|x: f64| Ok(x + 1.0), 0.0, 1.0, Grow::No, 2.0),
            Ok(1.0)
        );
        assert!(matches!(
            solve_monotone(|x: f64| Ok(x), 0.0, 1.0, Grow::No, 2.0),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn growth() {
        let x = solve_monotone(|x: f64| Ok(x), 1.0, 2.0, Grow::Up, 1e300).unwrap();
        assert!(close(x, 1e300, 4.0 * f64::EPSILON), "{x}");
        assert!(matches!(
            solve_monotone(|x: f64| Ok(x / (1.0 + x)), 1.0, 2.0, Grow::Up, 1.5),
            Err(Error::NoValue { .. })
        ));
        let x = solve_monotone(|x: f64| Ok(1.0 / x), 0.5, 1.0, Grow::Down, 1e30).unwrap();
        assert!(close(x, 1e-30, 4.0 * f64::EPSILON), "{x}");
        assert!(matches!(
            solve_monotone(|x: f64| Ok(x + 1.0), 0.5, 1.0, Grow::Down, 0.5),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn errors_pass_through() {
        let f = |x: f64| {
            if x > 0.5 {
                Err(Error::NoConvergence { reason: "test" })
            } else {
                Ok(x)
            }
        };
        assert_eq!(
            solve_monotone(f, 0.0, 1.0, Grow::No, 0.25),
            Err(Error::NoConvergence { reason: "test" })
        );
    }

    #[test]
    fn a_step_function_stops_at_the_jump() {
        let f = |x: f64| Ok(if x < 1.0 / 3.0 { 0.0 } else { 1.0 });
        let x = solve_monotone(f, 0.0, 1.0, Grow::No, 0.5).unwrap();
        assert!(close(x, 1.0 / 3.0, 4.0 * f64::EPSILON), "{x}");
    }

    #[test]
    fn mutation_growth_stops_without_evaluating_an_outside_point() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let result = solve_monotone(
            |x: f64| {
                calls.set(calls.get() + 1);
                Ok(x)
            },
            1.0,
            2.0,
            Grow::No,
            3.0,
        );
        assert!(matches!(result, Err(Error::NoValue { .. })));
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn mutation_illinois_probes_both_directions() {
        use core::cell::Cell;
        // Constant residuals give rational secant intersections and repeated end moves.
        for (reflected, offset, target) in [
            (false, 0.0, 0.0),
            (true, 0.0, 0.0),
            (false, -8.0, 2.0),
            (true, -8.0, 2.0),
        ] {
            let calls = Cell::new(0);
            let result = solve_monotone(
                |x: f64| {
                    let n = calls.get();
                    calls.set(n + 1);
                    let y = if reflected {
                        offset + 8.0 - x
                    } else {
                        x - offset
                    };
                    let expected = match n {
                        0 => {
                            if reflected {
                                8.0
                            } else {
                                0.0
                            }
                        }
                        1 => {
                            if reflected {
                                0.0
                            } else {
                                8.0
                            }
                        }
                        2 => 4.0,
                        3 => 1.0,
                        4 => 1.0 / 7.0,
                        _ => 1.0 / 91.0,
                    };
                    assert!(
                        Float::abs(y - expected) <= 16.0 * f64::EPSILON,
                        "probe {n}: {y} versus {expected}"
                    );
                    if n == 5 {
                        return Err(Error::NoConvergence {
                            reason: "probe stop",
                        });
                    }
                    Ok(target + if y < 0.001 { -1.0 } else { 3.0 })
                },
                offset,
                offset + 8.0,
                Grow::No,
                target,
            );
            assert_eq!(
                result,
                Err(Error::NoConvergence {
                    reason: "probe stop"
                })
            );
            assert_eq!(calls.get(), 6);
        }
    }

    #[test]
    fn mutation_rounding_selects_nearest_residual_and_breaks_ties_low() {
        use core::cell::Cell;
        for lo in [1.0_f64, f64::from_bits(1.0_f64.to_bits() + 1)] {
            for ulps in [1_u64, 2] {
                let hi = f64::from_bits(lo.to_bits() + ulps);
                for (a, b, expected) in [(-1.0, 2.0, lo), (-2.0, 1.0, hi), (-1.0, 1.0, lo)] {
                    let calls = Cell::new(0);
                    let result = solve_monotone(
                        |x| {
                            calls.set(calls.get() + 1);
                            if x.to_bits() == lo.to_bits() {
                                Ok(a)
                            } else {
                                Ok(b)
                            }
                        },
                        lo,
                        hi,
                        Grow::No,
                        0.0,
                    )
                    .unwrap();
                    assert_eq!(result.to_bits(), expected.to_bits());
                    assert_eq!(calls.get(), 2);
                }
            }
        }
    }

    #[test]
    fn mutation_refinement_at_exact_width_tolerance() {
        use core::cell::Cell;
        let lo = 1.0_f32;
        let hi = f32::from_bits(lo.to_bits() + 4);
        for (a, b, expected) in [(-1.0_f32, 2.0_f32, lo), (-2.0, 1.0, hi)] {
            let calls = Cell::new(0);
            let result = solve_monotone(
                |x| {
                    calls.set(calls.get() + 1);
                    if x.to_bits() == lo.to_bits() {
                        Ok(a)
                    } else {
                        Ok(b)
                    }
                },
                lo,
                hi,
                Grow::No,
                0.0,
            )
            .unwrap();
            // Bisection leaves a two-ulp bracket; its nearer end wins.
            let middle = f32::from_bits(lo.to_bits() + 2);
            let expected = if expected.to_bits() == hi.to_bits() {
                middle
            } else {
                lo
            };
            assert_eq!(result.to_bits(), expected.to_bits());
            assert_eq!(calls.get(), 3);
        }
    }

    #[test]
    fn mutation_subnormal_midpoint_stagnation_chooses_nearest_end() {
        use core::cell::Cell;
        let lo = f64::from_bits(2);
        let hi = f64::from_bits(3);
        for (a, b, expected) in [(-1.0, 2.0, lo), (-2.0, 1.0, hi), (-1.0, 1.0, lo)] {
            let calls = Cell::new(0);
            let result = solve_monotone(
                |x| {
                    calls.set(calls.get() + 1);
                    if x.to_bits() == lo.to_bits() {
                        Ok(a)
                    } else {
                        Ok(b)
                    }
                },
                lo,
                hi,
                Grow::No,
                0.0,
            )
            .unwrap();
            assert_eq!(result.to_bits(), expected.to_bits());
            assert_eq!(calls.get(), 2);
        }
    }

    #[test]
    fn mutation_safeguard_rejects_nonfinite_secant() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let result = solve_monotone(
            |x: f64| {
                let n = calls.get();
                calls.set(n + 1);
                if n == 2 {
                    assert_eq!(x.to_bits(), 4.0_f64.to_bits());
                }
                if n == 3 {
                    // Opposite huge residuals overflow the secant denominator.
                    assert_eq!(x.to_bits(), 2.0_f64.to_bits());
                    return Err(Error::NoValue {
                        reason: "probe stop",
                    });
                }
                Ok(if x < 1.0 { -f64::MAX } else { f64::MAX })
            },
            0.0,
            8.0,
            Grow::No,
            0.0,
        );
        assert_eq!(
            result,
            Err(Error::NoValue {
                reason: "probe stop"
            })
        );
        assert_eq!(calls.get(), 4);
    }

    #[test]
    fn mutation_step_limit_is_an_error_not_a_nearby_root() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let result = solve_monotone(
            |x: f64| {
                calls.set(calls.get() + 1);
                Ok(if x < f64::MIN_POSITIVE { -1.0 } else { 1e100 })
            },
            0.0,
            1.0,
            Grow::No,
            0.0,
        );
        assert_eq!(
            result,
            Err(Error::NoConvergence {
                reason: "the bracketing solver reached its step limit",
            })
        );
        assert_eq!(calls.get(), 202);
    }

    #[test]
    fn mutation_safeguard_rejects_secant_rounded_to_lower_end() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let result = solve_monotone(
            |x: f64| {
                let n = calls.get();
                calls.set(n + 1);
                if n == 3 {
                    assert_eq!(x.to_bits(), 2.0_f64.to_bits());
                    return Err(Error::NoValue {
                        reason: "probe stop",
                    });
                }
                Ok(if x < 1.0 { -1.0 } else { 1e100 })
            },
            0.0,
            8.0,
            Grow::No,
            0.0,
        );
        assert_eq!(
            result,
            Err(Error::NoValue {
                reason: "probe stop"
            })
        );
        assert_eq!(calls.get(), 4);
    }

    #[test]
    fn mutation_stagnant_growth_obeys_exact_step_limit() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let result = solve_monotone(
            |x: f64| {
                let n = calls.get() + 1;
                calls.set(n);
                // Bound the test even if a mutated counter never advances.
                if n > 2202 {
                    return Err(Error::NoConvergence {
                        reason: "growth overrun",
                    });
                }
                Ok(x)
            },
            -1.0,
            0.0,
            Grow::Up,
            1.0,
        );
        assert_eq!(
            result,
            Err(Error::NoValue {
                reason: "no value of the branch gives the target",
            })
        );
        assert_eq!(calls.get(), 2202);
    }
    #[test]
    fn mutation_downward_growth_stops_before_evaluating_zero() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let result = solve_monotone(
            |x: f64| {
                assert!(x > 0.0);
                calls.set(calls.get() + 1);
                Ok(x)
            },
            f64::from_bits(2),
            f64::from_bits(4),
            Grow::Down,
            0.0,
        );
        assert!(matches!(result, Err(Error::NoValue { .. })));
        // The initial endpoints and the smallest subnormal are the only probes.
        assert_eq!(calls.get(), 3);
    }
}
