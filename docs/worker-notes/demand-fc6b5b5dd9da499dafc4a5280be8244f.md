Bloat finding: the hand-written excel/src/expansion.ts (380 lines) made the change 657 lines over 400.
Fix: excel/tools/gen_expansion.mjs writes excel/generated/expansion.ts from the C header; addin.mjs functions-json writes and --check compares it.
excel/src/expansion.ts is now a one-line re-export, so register.ts and tests are unchanged. functions.json lists the same functions (order only).
Running tools/gate.sh next.
