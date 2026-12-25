Run notes: branch is at 09a88a58 with a clean tree. Review failures are in matlab/src/mex_core.c (sign-conversion, lint). Plan: fix mex_core.c declarations and casts, then run the MEX build and the C lint step only.
Not run: whole gate (time limit).
Split standard_step_profile_call into f32/f64 helpers (complexity lint). gcc, clang-tidy, cppcheck, mkoctfile clean on mex_core.c. Next: commit, then the Octave step.
- 2026-12-25T22:45:03Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-7a46f6ffaf1c4fcda3a0c4433055e93a.md, matlab/src/mex_core.c.
Done: mex_core split (gcc, clang-tidy, cppcheck, mkoctfile clean); Octave run_tests rc=0 after expectation fix; mh_style clean. Not done: Excel XLL UDF, coverage tests, pages, CHANGELOG, cargo gate steps (cross_binding_coverage_inventory, excel clippy). Last line: PARTIAL, time nearly up.
