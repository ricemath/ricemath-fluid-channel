Plan: read Java pkg, write tools/gen_kotlin.py generating Kotlin wrappers, tests, gate.sh, README page.
Mapped header vs Java: gaps are error_kind(+name), note_text, sequent_depth_propagate(+f32), maybe sequent_depth_u. Next: write tools/gen_kotlin.py
Design: generator emits Wrappers.kt (top-level funs, defaults k/g, // C: markers), Support.kt, tsv, README block. Tests reflect over Wrappers class. ~turn 20
- 2026-12-28T00:44:57Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: docs/worker-notes/demand-3eaf7616b1fe4d2497e209faf45dfda4.md.
Wrote tools/gen_kotlin.py and kotlin/README.md; next run generator, ruff, then TestMain.kt and kotlin/gate.sh
Wrote TestMain.kt, gate.sh; running generator then gate
Gate passed, check_pages ok, lints ok. Done.
