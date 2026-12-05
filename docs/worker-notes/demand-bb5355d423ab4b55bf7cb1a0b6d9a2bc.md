Implement the assigned Excel XLL wrappers and fixture replay, limited to the four named XLL files.
Read repository rules and existing ABI/harness before editing; write replay checks first.
Verify missing-export coverage, exact result bits, error mapping, and registration.
Run focused XLL checks and the declared project gate; record any environment limits.
The graph index has no XLL sources; direct reads show that replay.c must be included by harness.c because the fixed gate compiles one harness translation unit.
