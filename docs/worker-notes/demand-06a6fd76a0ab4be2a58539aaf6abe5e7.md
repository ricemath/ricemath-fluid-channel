Read PLAN.md and the repository rules before changing the Ada port.
Inspect the Ada scaffold, Rust float contract, Go reader and replay tests.
Write failing Ada tests first, then implement within the assigned scope.
Run focused tests and the declared gate; record blockers without inventing sources.
The scaffold exists; libm 0.2.16 is locked but absent from PROVENANCE.md. Porting needs a provenance scope decision. Proceed with reader and replay tests first.
The new AUnit tests failed as expected without Fixtures. Added the TSV reader and generic O/X/P replay helper; next compile and test malformed rows and IEEE special values.
