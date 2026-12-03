Previously not caught: 37; killed by this row: 28; equivalent: 9.

Tests are in `tests/mutants_2_critical_step.rs`; production code and fixtures are unchanged.
Expected values use exact mathematics or existing oracle rows, with rectangle rows also testing identical zero-side-slope trapezoids.

## Equivalent mutations

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| `src/critical.rs:131:36` | `<` to `<=` | Only equality changes the branch, and both brackets contain the exact target endpoint `y0`, which the solver returns without refinement. |
| `src/critical.rs:132:51` | `*` to `/` | The reversed lower bracket starts at `2*y0` and two downward growth steps restore exactly the original `[y0/2,y0]` bracket before refinement. |
| `src/critical.rs:134:55` | `*` to `/` | An exact target still returns `y0`, otherwise two upward growth steps restore the original `[y0,2*y0]` bracket before refinement. |
| `src/critical.rs:139:38` | `<` to `<=` | Only `f(half) == 1` changes the branch and both valid brackets return the same exact half-diameter endpoint. |
| `src/critical.rs:140:53` | `*` to `/` | Starting at the full diameter adds two downward growth steps that restore the original quarter-to-half bracket before refinement. |
| `src/energy.rs:299:19` | `>` to `>=` | On equality the direct path and the solver both return `lo`, and the extra evaluation at finite positive open-section depth `energy` cannot displace that exact endpoint. |
| `src/step.rs:118:19` | `>` to `>=` | Finite-input and zero-distance checks reject NaN and both signed zeros before the sign comparison. |
| `src/step.rs:245:19` | `>` to `>=` | Short-circuit evaluation requires finite `x != 0` before comparing its sign. |
| `src/step.rs:245:40` | `>` to `>=` | The first iteration rejects a zero or nonfinite first station before either sign comparison, so every evaluated first-station comparison has a nonzero finite operand. |

The bracketing functions have no public evaluation callback or counter; additional evaluations
are pure operations on the sealed f32/f64 types. The critical-depth seed is a squared cube root
of a finite positive value, so doubling or halving it does not overflow or reach zero.

## Earlier misses now caught

| Location | Mutation | Distinguishing test |
| --- | --- | --- |
| `src/critical.rs:130:24` | `*` to `+` | Oracle result bits in `f32_roots_keep_correctly_rounded_oracle_bits` and `f64_roots_keep_correctly_rounded_oracle_bits`. |
| `src/critical.rs:132:51` | `*` to `+` | Oracle result bits in the same two tests. |
| `src/critical.rs:134:55` | `*` to `+` | `tiny_critical_root_does_not_probe_a_far_overflowing_upper_depth`: the added constant makes a valid tiny-root bracket contain a NaN endpoint. |
| `src/energy.rs:139:22` | `>` to `>=` | `energy_endpoints_are_inclusive`: the wrong branch at critical equality overflows its kinetic-head probe. |
| `src/energy.rs:149:34` | `*` to `+` | Oracle result bits in the two oracle tests. |
| `src/energy.rs:281:31` | `>` to `>=` | `maximum_energy_requires_a_representable_critical_depth`: infinity changes the maximum-finite-energy endpoint behavior. |
| `src/energy.rs:291:33` | `*` to `+` | `small_circular_energy_maximum_has_a_valid_bracket`: the added constant exceeds the small diameter. |
| `src/energy.rs:291:33` | `*` to `/` | `maximum_energy_requires_a_representable_critical_depth`: doubling a rounded half of an odd subnormal diameter exceeds the diameter. |
| `src/step.rs:128:19` | `*` to `/` | `nonunit_discharge_preserves_exact_uniform_flow`: discharge eight distinguishes multiplication from division. |

## Validation

The first targeted sweep caught 19, oracle tests caught five more, critical-energy and
maximum-energy cases caught two more, and the last two cases above were also caught.
The final test file passes in 0.15 seconds; the gate has completed with `GATE GREEN`.
Final confirmation sweeps are in progress; the broad sweep includes the earlier test snapshot.
