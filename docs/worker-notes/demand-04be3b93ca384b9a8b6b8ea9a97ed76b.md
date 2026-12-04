I will address the reported 433-line budget overrun by trimming the existing Perl binding changes.
I will retain the public API, error behavior, documentation coverage, and test coverage.
I will inspect the existing implementation and run focused Perl tests, then the project gate.
Reused a caught-error test helper and trimmed code spacing. Initial focused run lacked the gate's PERL5LIB; rerunning with the declared dependency path before measuring the final reduction.
