Mutants not caught before this row: 17. Killed by this row: 0. Listed as equivalent: 17.

# Equivalent mutants of `gvf`, `critical`, `step`, `solve` and `energy`

Source: the list of the cargo-mutants 27.1.0 run at commit c9a37c9bfe. Each mutant below gives the
same result as the real code for every input, so no test can kill it. The tests in
`tests/mutants_6_gvf_critical.rs` pin the guard or rule that each reason names, so a change that
removes that guard makes the mutant visible again.

Rule R3 is step 3 of the module doc of `src/solve.rs`: when `f(lo)` or `f(hi)` equals the target
(after growth), that end is the result.

| Location | Mutation | Why it is equivalent |
|---|---|---|
| src/critical.rs:131:36 (critical_depth) | `<` to `<=` | When `Fr^2(y0) = 1` both branches contain `y0` as an end with `f(y0)` equal to the target, so R3 returns `y0` in both. |
| src/critical.rs:132:51 (critical_depth) | `*` to `/` | The start `[2*y0, y0]` holds `Fr^2 < 1` at both ends, so two `Grow::Down` steps give `[y0, 2*y0]` then `[y0*0.5, y0]`, the exact bracket of the real code, and trapezoid `geometry` cannot fail for a finite positive depth. |
| src/critical.rs:134:55 (critical_depth) | `*` to `/` | The start `[y0, y0*0.5]` either holds the target at `y0` (R3 returns `y0`) or two `Grow::Up` steps give `[y0*0.5, y0]` then `[y0, 2*y0]`, the exact bracket of the real code. |
| src/critical.rs:139:38 (critical_depth) | `<` to `<=` | When `Fr^2(d/2) = 1` both branches have `d/2` as an end with `f` equal to the target, so R3 returns `d/2` in both. |
| src/critical.rs:140:53 (critical_depth) | `*` to `/` | The start `[d, d/2]` holds `Fr^2 < 1` at both ends (`Fr^2(d) = 0`, a full pipe is a valid depth), so two `Grow::Down` steps give `[d/2, d]` then `[d/4, d/2]`, the exact bracket of the real code. |
| src/energy.rs:299:19 (max_discharge_at_energy) | `>` to `>=` | When `f(lo) = energy` the real code calls `solve_monotone` with `lo` as the low end, and R3 returns `lo`, the value that the mutant returns at once. |
| src/gvf.rs:340:50 (profile_class) | `>` to `>=` | `depth == yc` returns the boundary error at line 336, so `depth > yc` and `depth >= yc` agree here. |
| src/gvf.rs:352:18 (profile_class) | `>` to `>=` | `depth == yn` returns the boundary error at line 348, so `depth > yn` and `depth >= yn` agree here. |
| src/gvf.rs:354:25 (profile_class) | `>` to `>=` | `depth == yc` returns the boundary error at line 336, so the two comparisons agree. |
| src/gvf.rs:360:18 (profile_class) | `>` to `>=` | `depth == yc` returns the boundary error at line 336, so the two comparisons agree. |
| src/gvf.rs:362:25 (profile_class) | `>` to `>=` | `depth == yn` returns the boundary error at line 348, so the two comparisons agree. |
| src/gvf.rs:367:21 (profile_class) | `>` to `>=` | `depth == yc` returns the boundary error at line 336, so the two comparisons agree. |
| src/solve.rs:107:33 (solve_monotone) | `<` to `<=` | `g_lo = 0` means `f_lo == target`, which returns at line 98 (R3), so `g_lo` is never zero here. |
| src/solve.rs:130:16 (solve_monotone) | `<` to `<=` | `gx = 0` means `fx == target`, which returns at line 126, and a NaN `gx` is false for both operators. |
| src/step.rs:118:19 (standard_step_depth) | `>` to `>=` | `dx == 0` (also `-0.0`) returns `InvalidInput` at line 110, so `dx > 0` and `dx >= 0` agree here. |
| src/step.rs:256:19 (standard_step_profile) | `>` to `>=` | The same expression requires `x != 0` before this test, so `x > 0` and `x >= 0` agree. |
| src/step.rs:256:40 (standard_step_profile) | `>` to `>=` | `first` is the first `x` of the loop, so `first != 0` is checked before `first > 0` is used, and the two operators agree. |

No mutant shows a fault of the real code.
