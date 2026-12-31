I will resolve the retained language-parity review findings within the existing task scope.
First read PLAN.md and AGENTS.md and inspect the MATLAB page and canonical descriptions.
Correct the affected descriptions without weakening checks, then run focused page and parity checks.
The full gate is reserved for the factory under the session instructions.
Reproduced the four check_pages failures; replaced the four MATLAB introductory descriptions with the exact canonical plain-words paragraphs. Next run page checks and parity regressions.
Page checks and language self-test/inventory now pass. mw-test cannot dispatch Rust tests (it passes --collect-only to cargo); use the focused cargo test directly. Export check needs a local C library build first.
Focused cargo sverif passed all nine tests, including cross_binding_coverage_inventory. Gap regression assertions passed. C library built; export comparison passed. Running MATLAB documentation tests against a freshly built MEX gateway.
MATLAB documentation tests passed 2/2; page self-test and normal check both pass. The four retained page faults are resolved without changing validation rules. Full gate remains reserved for factory execution.
Finished: MATLAB package isolation test passed 1/1, documentation tests passed 2/2, Rust sverif passed 9/9, and page/parity/export/gap checks passed. Only the four MATLAB descriptions and task changelog were changed, plus these required notes. Factory must run the full gate.
