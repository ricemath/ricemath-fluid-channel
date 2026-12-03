Previously not caught: 37; killed by this row: 28; equivalent: 9.

Tests are in `tests/mutants_2_critical_step.rs`; production code and fixtures are unchanged. Expected values use exact mathematics or existing oracle rows, including identical rectangle and zero-side-slope trapezoid geometries.

| Location | Mutation | Classification and code fact or test |
| --- | --- | --- |
| `src/critical.rs:131:36` | `<` to `<=` | Equivalent: Only equality changes the branch, and both brackets contain the exact target endpoint `y0`, which the solver returns without refinement. |
| `src/critical.rs:132:51` | `*` to `/` | Equivalent: The reversed lower bracket starts at `2*y0` and two downward growth steps restore exactly the original `[y0/2,y0]` bracket before refinement. |
| `src/critical.rs:134:55` | `*` to `/` | Equivalent: An exact target still returns `y0`, otherwise two upward growth steps restore the original `[y0,2*y0]` bracket before refinement. |
| `src/critical.rs:139:38` | `<` to `<=` | Equivalent: Only `f(half) == 1` changes the branch and both valid brackets return the same exact half-diameter endpoint. |
| `src/critical.rs:140:53` | `*` to `/` | Equivalent: Starting at the full diameter adds two downward growth steps that restore the original quarter-to-half bracket before refinement. |
| `src/energy.rs:299:19` | `>` to `>=` | Equivalent: On equality the direct path and the solver both return `lo`, and the extra evaluation at finite positive open-section depth `energy` cannot displace that exact endpoint. |
| `src/step.rs:118:19` | `>` to `>=` | Equivalent: Finite-input and zero-distance checks reject NaN and both signed zeros before the sign comparison. |
| `src/step.rs:245:19` | `>` to `>=` | Equivalent: Short-circuit evaluation requires finite `x != 0` before comparing its sign. |
| `src/step.rs:245:40` | `>` to `>=` | Equivalent: The first iteration rejects a zero or nonfinite first station before either sign comparison, so every evaluated first-station comparison has a nonzero finite operand. |
| `src/critical.rs:130:24` | `*` to `+` | Killed: Oracle result bits in `f32_roots_keep_correctly_rounded_oracle_bits` and `f64_roots_keep_correctly_rounded_oracle_bits`. |
| `src/critical.rs:132:51` | `*` to `+` | Killed: Oracle result bits in the same two tests. |
| `src/critical.rs:134:55` | `*` to `+` | Killed: `tiny_critical_root_does_not_probe_a_far_overflowing_upper_depth`: the added constant makes a valid tiny-root bracket contain a NaN endpoint. |
| `src/energy.rs:139:22` | `>` to `>=` | Killed: `energy_endpoints_are_inclusive`: the wrong branch at critical equality overflows its kinetic-head probe. |
| `src/energy.rs:149:34` | `*` to `+` | Killed: Oracle result bits in the two oracle tests. |
| `src/energy.rs:281:31` | `>` to `>=` | Killed: `maximum_energy_requires_a_representable_critical_depth`: infinity changes the maximum-finite-energy endpoint behavior. |
| `src/energy.rs:291:33` | `*` to `+` | Killed: `small_circular_energy_maximum_has_a_valid_bracket`: the added constant exceeds the small diameter. |
| `src/energy.rs:291:33` | `*` to `/` | Killed: `maximum_energy_requires_a_representable_critical_depth`: doubling a rounded half of an odd subnormal diameter exceeds the diameter. |
| `src/step.rs:128:19` | `*` to `/` | Killed: `nonunit_discharge_preserves_exact_uniform_flow`: discharge eight distinguishes multiplication from division. |

Extra solver evaluations have no public callback or counter and are pure operations on sealed f32/f64 types; squared-cube-root seeds reaching these branches remain positive and finite when doubled or halved.

Validation: the full 266-mutant sweep used the earlier test snapshot: 218 caught, 18 missed, 30 unviable, zero timeouts; every miss is listed above.
Final follow-ups confirm 28 of the original 37 caught and nine equivalent: 27 caught in the confirmation run, then one more caught and nine equivalent misses in the final-head replay. All 18 tests pass; the final gate ends with `GATE GREEN`, including no_std checks.
