Bloat finding: the hand-written excel/src/expansion.ts (380 lines) made the change 657 lines over 400.
Fix: excel/tools/gen_expansion.mjs writes excel/generated/expansion.ts from the C header; addin.mjs functions-json writes and --check compares it.
excel/src/expansion.ts is now a one-line re-export, so register.ts and tests are unchanged. functions.json lists the same functions (order only).
Running tools/gate.sh next.
- 2026-12-17T18:26:32Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, README.md, docs/ada.md, docs/c-api.md, docs/excel-xll.md, docs/excel.md, docs/expansion/x29-compound-sections-parabola-h.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md.
- 2026-12-17T18:27:33Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, README.md, docs/ada.md, docs/c-api.md, docs/excel-xll.md, docs/excel.md, docs/expansion/x29-compound-sections-parabola-h.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md.
