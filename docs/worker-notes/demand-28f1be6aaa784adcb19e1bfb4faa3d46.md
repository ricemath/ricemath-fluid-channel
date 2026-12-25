Plan: read AGENTS.md, inspect excel-xll for how _U forms are done, add missing ones.
Plan: tools/gen_xll_uncertain.py generates excel-xll/src/uncertain_list.h, uncertain_udf.h, tests/uncertain_cases.h; xll_<fn>_U returns 1x3 (value, std_dev, note). check script + gate wiring + docs.
generator + xll.c/replay.c wired; next: compile with mingw, run under wine
compiled clean; running harness under wine; docs+changelog+check script+gate lines written
wine harness: uncertain cases pass except fix of sd sign (fixed); next: tidy/cppcheck, commit
- 2026-12-25T16:25:27Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: CHANGELOG.md, docs/excel-xll.md, docs/pages/functions.md, docs/worker-notes/demand-28f1be6aaa784adcb19e1bfb4faa3d46.md, excel-xll/src/uncertain_list.h, excel-xll/src/uncertain_udf.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c, excel-xll/tests/replay.h, excel-xll/tests/uncertain_cases.h, tools/check_xll_uncertainty.py.
done: all checks pass; final commit
