Previously not caught: 8; killed by this row: 2; equivalent: 6.

The exact radius-eight square-barrel case in
`tests/mutants_4_step_culvert.rs::nonunit_manning_factor_has_exact_loss_and_discharge`
checks loss and inverse discharge independently in f32 and f64.
Its head is the exact sum of exit head 1/2 and friction head 1/64, using a Manning unit factor of two.
Replacing `k * k` by `k / k` changes that
friction head to 1/16, which both assertions distinguish.

| Location | Mutation | Classification and checkable code fact |
| --- | --- | --- |
| `src/culvert.rs:189:72` (`full_loss`) | `*` to `/` | Killed: the exact loss assertion distinguishes `k * k = 4` from `k / k = 1`. |
| `src/culvert.rs:291:72` (`full_discharge`) | `*` to `/` | Killed: discharge at the independently specified exact head must be 1024. |
| `src/energy.rs:299:19` (`max_discharge_at_energy`) | `>` to `>=` | Equivalent: equality returns `lo` either directly or through the solver's endpoint check, and the extra open-section geometry evaluation at positive finite `energy` cannot return an error. |
| `src/solve.rs:107:33` (`solve_monotone`) | `<` to `<=` | Equivalent: `f_lo == target` already returned, and subtraction of unequal f32/f64 values cannot produce a zero residual. |
| `src/solve.rs:130:16` (`solve_monotone`) | `<` to `<=` | Equivalent: `fx == target` already returned, so the residual is nonzero and its strict and inclusive sign tests agree. |
| `src/step.rs:118:19` (`standard_step_depth`) | `>` to `>=` | Equivalent: finite and nonzero `dx` checks reject NaN and both signed zeros before this sign comparison. |
| `src/step.rs:245:19` (`standard_step_profile`) | `>` to `>=` | Equivalent: short-circuit evaluation checks finite `x != 0` before testing its sign. |
| `src/step.rs:245:40` (`standard_step_profile`) | `>` to `>=` | Equivalent: the first iteration rejects a zero or nonfinite first station before testing its sign, and later iterations reuse that same nonzero first station. |

The signed-zero regression checks early rejection of zero distance and of zero
stations at both positions, including preservation of output on validation error.
The private solver test `exact_targets_return_before_residual_sign_tests` checks
exact result bits and evaluation counts for both endpoints and the first midpoint,
for rising and falling functions. These tests illustrate the equality guards;
the six equivalent mutations are justified by the control flow above.

Validation used cargo-mutants 27.1.0 with two workers for the eight listed
mutations, followed by a one-worker retry of build failures. The combined
completed results confirm two caught mutations and six equivalent survivors;
the retry caught both culvert mutations using only the new integration test
and library tests, with no unviable cases or timeouts in that retry.
The broader 383-mutant sweep was started and interrupted because of its runtime;
this report claims verification of the eight mutations listed in this task.
All three new tests pass in standard and no_std host modes, each reported at
0.00 seconds. The source diff adds only a test inside `src/solve.rs`'s
`#[cfg(test)]` module.

The gate passes Rust formatting, clippy, std/no_std tests, documentation,
fixture integrity, C, Go, WebAssembly, Python, Perl and MATLAB checks, and
XLL compilation/linting. Its final XLL Wine harness cannot start because
wineserver tries to create its server directory under read-only
`/run/user/1000/wine`; redirecting XDG runtime/cache paths and trying
Wine-specific runtime overrides did not resolve that filesystem restriction.
The gate therefore exits 1 without `GATE GREEN`. No gate or production file
was changed to bypass this check.
