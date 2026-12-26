Plan: fix the failing gate steps for standard_step_profile (MATLAB MEX sign-conversion, MISS_HIT style, XLL replay complexity), then add the Excel UDF with range args.
Why: last review failed on C warnings-as-errors, style lines over 100 chars, and replay complexity.
Started: reading matlab/src/mex_core.c and the wrapper.
