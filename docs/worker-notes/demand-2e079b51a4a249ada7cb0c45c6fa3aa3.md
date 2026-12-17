Retry: the post-check found 695 added lines, budget 400. Rewrite the Ada port, Ada tests, Perl module and Perl test compactly.
Same public names, checks and fixtures; then run Ada build/tests, Perl tests and lints, and the gate.
- 2026-12-17T18:03:57Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: ada/src/ricemath_fluid_channel-expansion.adb, ada/src/ricemath_fluid_channel-expansion.ads, ada/tests/crate_suite.adb, ada/tests/expansion_tests.adb, ada/tests/expansion_tests.ads, docs/expansion/x29-compound-sections-parabola-h.md, docs/worker-notes/demand-2e079b51a4a249ada7cb0c45c6fa3aa3.md, perl/MANIFEST, perl/lib/Math/RiceMath/FluidChannel/Expansion.pm, perl/t/04-expansion.t.
Merged Ada into Expansion, trimmed; next: build and test.
