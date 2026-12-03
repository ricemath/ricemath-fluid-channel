Previously not caught: 37; killed by this row: 26 confirmed; equivalent: 9; validation pending: 2.

All tests are in `tests/mutants_2_critical_step.rs`; production code and fixtures are unchanged.
Expected values come from exact mathematics or existing oracle rows, including the geometric
identity between a rectangle and a trapezoid with zero side slope. Oracle values are never copied.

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

## Remaining checks

| Location | Mutation | Status |
| --- | --- | --- |
| `src/critical.rs:134:55` | `*` to `+` | Under investigation: this can change the refinement bracket, so equal mathematical roots alone do not prove bitwise equivalence. |
| `src/energy.rs:291:33` | `*` to `/` | Rechecking the odd subnormal diameter case, where twice the rounded half-diameter exceeds the original diameter. |

## Validation

The original 37-mutant sweep caught 19; oracle-bit tests caught five more; critical-energy and
maximum-energy boundary tests caught two more. Final focused and full sweeps are running.
The gate has completed with `GATE GREEN`; a final gate run checks the completed tests.
