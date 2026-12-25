Plan: read AGENTS.md, inspect excel-xll for how _U forms are done, add missing ones.
Plan: tools/gen_xll_uncertain.py generates excel-xll/src/uncertain_list.h, uncertain_udf.h, tests/uncertain_cases.h; xll_<fn>_U returns 1x3 (value, std_dev, note). check script + gate wiring + docs.
generator + xll.c/replay.c wired; next: compile with mingw, run under wine
compiled clean; running harness under wine; docs+changelog+check script+gate lines written
wine harness: uncertain cases pass except fix of sd sign (fixed); next: tidy/cppcheck, commit
