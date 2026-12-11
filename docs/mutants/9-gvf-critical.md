Mutants not caught before this row: 17. Killed by this row: 0. Listed as equivalent: 17.

# Equivalent mutants of `gvf`, `critical`, `step`, `solve` and `energy` (row 9)

Source: the list of 17 places in the task text (cargo-mutants 27.1.0). The tool could not run in this session, so each place was found by its function and operator, and the line numbers were checked in the code: none has moved. Each reason was checked again in the code.
command at the head of this row. The 17 places have not moved since row 7, and each reason below was
checked again in the code. Each mutant gives the same result as the real code for every input, so
no test can kill it.

This row also checked the number of growth steps. The three `*` to `/` mutants of
`critical_depth` start from a wrong bracket and need two more growth steps than the real code to
reach the same bracket. The growth limit `GROWTH_STEPS` in `src/solve.rs` is 2200, and the halving
of `lo` stops with `lo == 0` after at most about 2100 steps (from `f64::MAX` to zero), so the two
extra steps never reach the limit. `tests/mutants_8_gvf_critical.rs (row 8)` pins a long downward growth
(a start estimate `y0` up to about 2^667 above the root) that must still give `Fr = 1`.

Rule R3 is step 3 of the module doc of `src/solve.rs`: when `f(lo)` or `f(hi)` equals the target
(after growth), that end is the result. `inside` in `src/solve.rs` uses `<=`, so an end value equal
to the target is inside.

| Location | Mutation | Why it is equivalent |
|---|---|---|
| src/critical.rs:131:36 (critical_depth) | `<` to `<=` | When `Fr^2(y0) = 1`, both branches have `y0` as an end whose value equals the target, so R3 returns `y0` in both. |
| src/critical.rs:132:51 (critical_depth) | `*` to `/` | `grow_bracket` with `Grow::Down` turns `[2*y0, y0]` into `[y0, 2*y0]` and then `[y0/2, y0]` (no end is inside since `Fr^2 < 1` at both, and a NaN value is never inside), the exact bracket of the real code; `2*y0` is finite because `y0 <= (f64::MAX)^(2/3)`. |
| src/critical.rs:134:55 (critical_depth) | `*` to `/` | `grow_bracket` with `Grow::Up` either finds `f(y0) = 1` (R3 returns `y0`, as the real code does) or turns `[y0, y0/2]` into `[y0/2, y0]` and then `[y0, 2*y0]`, the exact bracket of the real code; `y0/2` is not zero because `y0 >= 1e-216` for any finite input. |
| src/critical.rs:139:38 (critical_depth) | `<` to `<=` | When `Fr^2(d/2) = 1`, both branches have `d/2` as an end whose value equals the target, so R3 returns `d/2` in both. |
| src/critical.rs:140:53 (critical_depth) | `*` to `/` | The start `[d, d/2]` has `Fr^2(d) = 0` (top width 0 at a full pipe) and `Fr^2(d/2) < 1`, so two `Grow::Down` steps give `[d/4, d/2]`, the exact bracket of the real code. |
| src/energy.rs:299:19 (max_discharge_at_energy) | `>` to `>=` | When `f(lo) = energy` the real code calls `solve_monotone` with `lo` as the low end, `inside` is true at once (even if `f(energy)` overflows to infinity), and R3 returns `lo`, the value that the mutant returns. |
| src/gvf.rs:340:50 (profile_class) | `>` to `>=` | `depth == yc` returns the boundary error at line 336 first, so `depth > yc` and `depth >= yc` agree here. |
| src/gvf.rs:352:18 (profile_class) | `>` to `>=` | `depth == yn` returns the boundary error at line 348 first, so `depth > yn` and `depth >= yn` agree here. |
| src/gvf.rs:354:25 (profile_class) | `>` to `>=` | `depth == yc` returns the boundary error at line 336 first, so the two comparisons agree. |
| src/gvf.rs:360:18 (profile_class) | `>` to `>=` | `depth == yc` returns the boundary error at line 336 first, so the two comparisons agree. |
| src/gvf.rs:362:25 (profile_class) | `>` to `>=` | `depth == yn` returns the boundary error at line 348 first, so the two comparisons agree. |
| src/gvf.rs:367:21 (profile_class) | `>` to `>=` | `depth == yc` returns the boundary error at line 336 first, so the two comparisons agree. |
| src/solve.rs:107:33 (solve_monotone) | `<` to `<=` | `g_lo = 0` means `f_lo == target`, which returns at line 98 (R3), and a NaN `g_lo` is false for both operators. |
| src/solve.rs:130:16 (solve_monotone) | `<` to `<=` | `gx = 0` means `fx == target`, which returns at line 126, and a NaN `gx` is false for both operators. |
| src/step.rs:118:19 (standard_step_depth) | `>` to `>=` | `dx == 0` (also `-0.0`) returns `InvalidInput` at line 110 and `check_finite` rejects NaN, so `dx > 0` and `dx >= 0` agree here. |
| src/step.rs:256:19 (standard_step_profile) | `>` to `>=` | The same `&&` expression checks `x != 0` before this test, so `x > 0` and `x >= 0` agree. |
| src/step.rs:256:40 (standard_step_profile) | `>` to `>=` | `first` is the first `x` of the loop, so `first != 0` is checked before `first > 0` is used, and the two operators agree. |

No mutant shows a fault of the real code.
