I read PLAN.md; it documents the original Float-only API and a dependency policy that predates this task.
I will inspect the committed base APIs and current worktree before deciding how the task-specific shared crate exception is represented.
Then I will implement the module and run targeted tests and lint checks.
- 2026-12-31T14:55:45Z launcher: no commit for 70 s; 131 s elapsed. Files changed so far: docs/worker-notes/demand-813e9f2ffc6740cd8c931db3e57e88ce.md.
I added `src/number.rs`, root exports/docs, and a joined changelog part; cargo fmt --check passed.
I am checking public API bibliography and lint expectations, then I will run library tests and clippy.
The first lint-standard check correctly flagged the new `#[expect]` because the baseline part was missing; I added the sorted `number-types` part and `--self-test` now passes.
I added an explicit pair-versus-Fraction equality assertion and am running no_std library tests, docs, ruff, and final diff checks.
Final checks passed: no_std library tests, doctests, lint self-test, configured ruff, parts check, and diff check; I did not run tools/gate.sh because the session explicitly forbids the full gate.
