# Worker notes demand-8bad20becfb4424ebf02244ed259ab38
- Plan: add minimum_specific_energy and standard_step_profile to matlab/ (C-backed mex + .m wrappers), standard_step_profile to excel-xll/, tests first, coverage test, pages, CHANGELOG.
- Keep src/ spec/ capi/ reference data unchanged. Gate: run only focused tests, not full gate.
- XLL plan: static-buffer array result (no xlAutoFree), range input via xlCoerce; mirror direct_step_length.
- done: XLL udf_list/xll.c/replay.c/harness.c edits. next: CHANGELOG, pages, coverage
- done: CHANGELOG, excel-xll.md, matlab.md table. next: mingw compile check
- mingw syntax-check of xll.c and harness.c passed
- replay.c: profile invoke via one-station range; gcc strict check run
