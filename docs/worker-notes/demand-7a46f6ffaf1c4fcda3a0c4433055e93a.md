Run notes: branch is at 09a88a58 with a clean tree. Review failures are in matlab/src/mex_core.c (sign-conversion, lint). Plan: fix mex_core.c declarations and casts, then run the MEX build and the C lint step only.
Not run: whole gate (time limit).
