Previously not caught: 37; killed by this row: pending validation; equivalent: 3.

The tests are in `tests/mutants_2_critical_step.rs`. No production code is changed.
Reference values use exact mathematics; the existing generated fixtures are unchanged.

## Equivalent mutations

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| `src/step.rs:118:19` | `dx > 0` to `dx >= 0` | The preceding finite-input and zero-distance checks reject NaN and both signed zeros before this comparison. |
| `src/step.rs:245:19` | `x > 0` to `x >= 0` | The short-circuit condition requires finite `x != 0` before evaluating its sign. |
| `src/step.rs:245:40` | `first > 0` to `first >= 0` | The first loop iteration rejects a nonfinite or zero first station before either sign comparison, so every evaluated first-station comparison has a nonzero finite operand. |

## Observable cases

| Given | When | Then / test |
| --- | --- | --- |
| Equal signed zeros in either order | Float min and max run in both precisions | The second operand supplies the result bits: `float_equal_arguments_keep_the_second_zero_sign`. |
| Finite numbers and infinities | Float NaN classification runs | All are false: `nan_classification_rejects_finite_values_and_infinities`. |
| Exact critical and energy endpoints | Alternate depth, energy discharge, and maximum discharge run | Equality is accepted: `energy_endpoints_are_inclusive`. |
| Exact critical depth and negligible friction | A standard step runs on each direction | Positive distance is rejected and negative distance preserves the root: `critical_step_accepts_an_exact_root_on_its_branch`. |
| Underflow at critical depth | The critical-depth result becomes zero | It returns `NoValue`: `underflowed_critical_depth_is_not_zero_success`. |
| Vertical-sided trapezoids at extreme scales | Critical depth runs | Exact mathematical roots remain representable: `vertical_trapezoid_has_the_rectangular_critical_depth_at_extreme_scales` and `exact_square_critical_depths_do_not_depend_on_bracket_growth`. |
| Equal half-full and full-circle energies | Alternate depth runs from the lower branch | The full diameter is accepted: `circular_alternate_depth_can_end_at_the_diameter`. |
| A stationary full circle | Standard step runs | The diameter is accepted: `circular_standard_step_accepts_the_full_depth_endpoint`. |
| Exact initial upper endpoints | Stationary standard steps run | The endpoint bits are preserved: `stationary_steps_keep_exact_initial_upper_endpoints`. |
| Integer depths one and three at equal energy | Alternate depth runs in both directions | Each returns its exact partner: `alternate_depth_keeps_exact_integer_energy_partners`. |
| A circle of diameter one eighth | Maximum discharge runs below half-full energy | A positive finite discharge is found: `small_circular_energy_maximum_has_a_valid_bracket`. |

## Validation

Mutation sweeps are in progress. Surviving bracket mutations require either a distinguishing
case or a proof that includes floating-point results and propagated errors; mathematical
root equality alone does not establish equivalence.
