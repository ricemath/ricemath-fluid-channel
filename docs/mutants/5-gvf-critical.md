Previously not caught: 17; killed by this row: 0; equivalent: 17.

All 17 mutants of this group are equivalent: in each case an earlier guard removes
the only input on which the real code and the changed code differ, or the changed
first bracket grows back to the real bracket before the refinement starts. The row
adds `tests/mutants_5_gvf_critical.rs`. Its tests pin those guards at the exact
boundary (depth equal to `y_c` or `y_n`, `dx` and stations of `+0` and `-0`, an energy
whose lower bound is the exact root). If a guard changes, the mutant that it hides
becomes visible again. No line of `src/` changes.

Locations are the locations of the mutation report. In the current code, the step.rs
station check is at line 256 (it was line 245). The other lines are unchanged.

| Location | Mutation | Why it is equivalent (a code fact) |
| --- | --- | --- |
| `src/critical.rs:131:36` | `<` to `<=` | When `froude_squared(y0)` is exactly 1, `solve_monotone` returns the endpoint `y0` from each of the two brackets, because an endpoint whose value equals the target is the result. |
| `src/critical.rs:132:51` | `*` to `/` | The bracket `(2 y0, y0)` with `Grow::Down` becomes `(y0/2, y0)` after two growth steps, and the refinement reads only the bracket and its values; 2200 growth steps exceed the exponent range of `f64` and `f32`, so the two extra steps never reach the limit. |
| `src/critical.rs:134:55` | `*` to `/` | The bracket `(y0, y0/2)` with `Grow::Up` becomes `(y0, 2 y0)` after two growth steps, or returns the endpoint `y0` when its value is exactly the target, as the real code does. |
| `src/critical.rs:139:38` | `<` to `<=` | When `froude_squared(D/2)` is exactly 1, each of the two brackets has `D/2` as an end, and `solve_monotone` returns that end. |
| `src/critical.rs:140:53` | `*` to `/` | The bracket `(D, D/2)` with `Grow::Down` becomes `(D/4, D/2)` after two growth steps, and `geometry` accepts the depth `D`, so the extra evaluation cannot give an error. |
| `src/energy.rs:299:19` | `>` to `>=` | When `f(lo)` equals `energy`, `solve_monotone(f, lo, energy, Grow::No, energy)` returns `lo`; for a non-circular section, `geometry` cannot fail at the positive depth `energy`. |
| `src/gvf.rs:340:50` | `>` to `>=` | The check `depth == yc` before it returns the zone-boundary error, so `depth > yc` and `depth >= yc` agree on every value that gets to it. |
| `src/gvf.rs:352:18` | `>` to `>=` | The check `depth == yn` before it returns the zone-boundary error, so the equal case never gets to it. |
| `src/gvf.rs:354:25` | `>` to `>=` | The check `depth == yc` before it returns the zone-boundary error, so the equal case never gets to it. |
| `src/gvf.rs:360:18` | `>` to `>=` | The check `depth == yc` before it returns the zone-boundary error, so the equal case never gets to it. |
| `src/gvf.rs:362:25` | `>` to `>=` | The check `depth == yn` before it returns the zone-boundary error, so the equal case never gets to it. |
| `src/gvf.rs:367:21` | `>` to `>=` | The check `depth == yc` before it returns the zone-boundary error, so the equal case never gets to it. |
| `src/solve.rs:107:33` | `<` to `<=` | `g_lo = f_lo - target` is never zero here, because `f_lo == target` returns earlier, and with gradual underflow `a - b == 0` only when `a == b`; a NaN gives false for both operators. |
| `src/solve.rs:130:16` | `<` to `<=` | `gx = fx - target` is never zero here, because `fx == target` returns `x` on the line before; a NaN gives false for both operators. |
| `src/step.rs:118:19` | `>` to `>=` | The check `dx == T::ZERO` before it (true for `+0` and `-0`) returns `InvalidInput`, so `dx` is never zero at this comparison. |
| `src/step.rs:245:19` | `>` to `>=` | `x != T::ZERO` is checked earlier in the same `&&` chain, so `x` is never zero at this comparison. |
| `src/step.rs:245:40` | `>` to `>=` | `first` is the first station; a zero `first` fails `x != T::ZERO` at the first iteration and ends the loop, so `first` is never zero at this comparison. |

Validation: `cargo mutants` could not be run in this session (the session did not get
permission to run the tool). As the task says for that case, each of the 17 mutations
was made by hand in three batches (batch 1: critical.rs:132, energy.rs:299, gvf.rs:340,
solve.rs:107, step.rs:118; batch 2: critical.rs:134 and 140, gvf.rs:352, 354, 360,
362, solve.rs:130, step.rs station line, both operators; batch 3: critical.rs:131
and 139, gvf.rs:367). An automatic interim snapshot kept batch 1 applied, so the
batches built on each other: batch 2 ran with batch 1 applied, and batch 3 ran with
batch 1 and the critical.rs part of batch 2 applied. `cargo test --offline` passed
with each batch. `src/` was then restored from the base commit, and it does not
differ from the base. A batch that passes does not prove alone that each mutant in it
survives. The table gives a separate reason from the code for each mutant. The existing unit test
`exact_targets_return_before_residual_sign_tests` in `src/solve.rs` already pins the
endpoint return that the solver rows depend on.
