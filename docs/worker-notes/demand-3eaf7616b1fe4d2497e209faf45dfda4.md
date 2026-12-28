Plan: read Java pkg, write tools/gen_kotlin.py generating Kotlin wrappers, tests, gate.sh, README page.
Mapped header vs Java: gaps are error_kind(+name), note_text, sequent_depth_propagate(+f32), maybe sequent_depth_u. Next: write tools/gen_kotlin.py
Design: generator emits Wrappers.kt (top-level funs, defaults k/g, // C: markers), Support.kt, tsv, README block. Tests reflect over Wrappers class. ~turn 20
