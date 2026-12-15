Implement the Ada fixture reader, float helpers, and replay support in ada/.
Read the plan, provenance rules, Rust definitions, and Go validation helpers first.
Write failing Ada tests before implementation and retain fixture tolerances.
Run focused Ada checks and tools/gate.sh; do not change fixtures or the task plan.
Read Rust and Go reader/replay rules; both fixtures are TSV, with 2342 rows each. The current gate contains no Ada steps; run the Ada project directly as well.
Added AUnit tests first for row counts, malformed-line diagnostics, and both float types. Implementing generic helpers with Ada elementary functions and a TSV replay API.
