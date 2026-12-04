I will address the reported 433-line budget overrun by trimming the existing Perl binding changes.
I will retain the public API, error behavior, documentation coverage, and test coverage.
I will inspect the existing implementation and run focused Perl tests, then the project gate.
Reused a caught-error test helper and trimmed code spacing. Initial focused run lacked the gate's PERL5LIB; rerunning with the declared dependency path before measuring the final reduction.
The first reduced tests passed all 2,957 assertions. Replaced duplicate exception capture with Test2 dies and compacted POD signatures; correcting explicit callback syntax because Test2 is imported at runtime.
Focused tests pass (2,948 assertions); POD passes. Moved numeric-bit checks into a test helper to meet main complexity. Gate reached Go lint and hit a read-only external cache; rerun with a writable temporary cache.
Gate passed through Perl lint but perltidy required record-layout spacing. Restored canonical formatting and reduced repeated export setup and error assertions to retain the line budget; rerunning gate.
Complete: full gate exited 0 with GATE GREEN; Perl passed 2,948 assertions. Final diff is 398 net added lines including these notes, under 400; all 42 exports and existing behavior remain covered.
