Solver mutation coverage: add private solver tests with exact arithmetic and observable call traces.
Review the 52 reported survivors and classify only code-provable equivalents.
Keep production code unchanged; run focused tests, mutation checks, and the project gate.
Read solver and gate; CodeGraph index is empty, so inspected the named source directly. Mutation tool is available; preparing baseline run.
Added growth, Illinois probe, and ulp-boundary tests; focused solver tests are running while baseline mutation run continues.
Boundary tests pass. Replaced the initial probe expectations with exact rational step-function intersections to test repeated Illinois weight changes.
Focused tests pass in 0.01 seconds. Added subnormal stagnation and overflowed-secant safeguards; baseline mutation run still active.
All eleven solver tests pass, including overflow and subnormal boundaries. Running a focused post-change mutation sweep and checking the project gate.
Gate found four strict float comparisons in new tests. Replaced them with bit comparisons; no lint exceptions needed.
Baseline confirms the four original growth survivors. Post-change sweep is building; preparing code-based equivalence reasons for the unreachable growth counter boundary.
Added explicit 200-step exhaustion and secant rounded to the lower endpoint; both distinguish incorrect successful exits from solver errors.
Corrected the exhaustion test to force repeated rounded secants rather than Illinois acceleration. Stopped the outdated focused mutation snapshot; final sweep will include all tests.
Concurrent runs caused build-lock contention and a baseline timeout. Stopped the older runs; retain one final mutation sweep, then run the gate sequentially.
Extended adjacent-float cases to odd lower mantissas, where midpoint ties round upward; this distinguishes final-width arithmetic from midpoint stagnation.
