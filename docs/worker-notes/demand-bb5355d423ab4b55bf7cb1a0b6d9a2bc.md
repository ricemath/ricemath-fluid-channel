Implement the assigned Excel XLL wrappers and fixture replay, limited to the four named XLL files.
Read repository rules and existing ABI/harness before editing; write replay checks first.
Verify missing-export coverage, exact result bits, error mapping, and registration.
Run focused XLL checks and the declared project gate; record any environment limits.
The graph index has no XLL sources; direct reads show that replay.c must be included by harness.c because the fixed gate compiles one harness translation unit.
Added independent required-export coverage first, then all 23 wrappers and f64 replay with C-value comparisons. Initial Wine execution hit a read-only runtime directory; retry uses a checkout-local XDG_RUNTIME_DIR. The full gate and strict focused compilation are running.
Strict mingw compilation passes. Static analysis found macro-expanded registration/dispatch complexity and replay lifetime warnings; restructuring those paths before rerunning. Wine still selects a protected socket directory despite runtime overrides.
Registration now uses the shared type rows without macro-expanded branches; replay uses per-UDF adapters and copies returned values to keep input lifetimes explicit. Full gate continues through the existing suite.
The first gate stopped at Go staticcheck because its default cache is read-only. Restarted with caches under target/. Wine socket creation under /run/user/1001 remains blocked by filesystem permissions; no protected service or file was changed.
Added edge checks for fractional, negative and overflowing step counts, short depth pairs and nonnumeric depths. The gate rejects added lint suppressions without a protected baseline edit, so all suppressions were removed and the code adjusted instead.
All implementation and edge checks are written within the four assigned XLL files. The remaining source-policy blocker is the lint baseline: the required C inclusion needs an explicit exception, but the task forbids editing its count. Preparing an owner decision with the narrow scope options.
Strict GCC, clang-tidy and cppcheck now pass. The native stream contains 2342 registered f64 rows, but Wine replay could not execute. NEEDS_OWNER.json requests narrow lint-baseline authorization; no protected file was edited. Work stops pending that decision.
