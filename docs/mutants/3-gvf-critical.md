Previously not caught: 26; killed by this row: 15; equivalent: 11.

Tests are in `tests/mutants_3_gvf_critical.rs` and the test module of
`src/normal.rs`. No production code, fixtures, dependencies, or specifications change.
References are existing oracle rows, exact momentum identities, dimensional scaling,
and independent Simpson quadrature of horizontal circular strips.

| Location | Mutation | Classification and checkable code fact or test |
| --- | --- | --- |
| `src/critical.rs:131:36` | `<` to `<=` | Equivalent: equality makes both branches return the same exact target endpoint `y0`. |
| `src/critical.rs:132:51` | `*` to `/` | Equivalent: two downward growth steps restore the original bracket before refinement unless its exact target endpoint has already been returned. |
| `src/critical.rs:134:55` | `*` to `/` | Equivalent: two upward growth steps restore the original bracket before refinement unless its exact target endpoint has already been returned. |
| `src/critical.rs:139:38` | `<` to `<=` | Equivalent: equality makes both brackets return the same exact half-diameter target endpoint. |
| `src/critical.rs:140:53` | `*` to `/` | Equivalent: two downward growth steps restore the original quarter-to-half-diameter bracket before refinement. |
| `src/gvf.rs:340:50` | `>` to `>=` | Equivalent: the preceding `depth == yc` check rejects the only changed comparison case. |
| `src/gvf.rs:352:18` | `>` to `>=` | Equivalent: the preceding `depth == yn` check rejects the only changed comparison case. |
| `src/gvf.rs:354:25` | `>` to `>=` | Equivalent: the preceding `depth == yc` check rejects the only changed comparison case. |
| `src/gvf.rs:360:18` | `>` to `>=` | Equivalent: the preceding `depth == yc` check rejects the only changed comparison case. |
| `src/gvf.rs:362:25` | `>` to `>=` | Equivalent: the preceding `depth == yn` check rejects the only changed comparison case. |
| `src/gvf.rs:367:21` | `>` to `>=` | Equivalent: the preceding `depth == yc` check rejects the only changed comparison case. |
| `src/jump.rs:154:18` | `>` to `>=` | Killed: `critical_triangular_jump_does_not_probe_an_overflowing_lower_depth` distinguishes an overflowing lower probe at exact critical flow. |
| `src/jump.rs:157:29` | `<` to `<=` | Killed: `circular_jump_can_end_exactly_at_the_crown` requires the full-diameter endpoint to remain admissible. |
| `src/jump.rs:157:29` | `<` to `==` | Killed: `circular_jump_rejects_a_partner_above_the_crown` checks the specific error reason for an out-of-range partner. |
| `src/jump.rs:164:38` | `*` to `+` | Killed: `roots_keep_correctly_rounded_oracle_bits` distinguishes the changed refinement bracket. |
| `src/normal.rs:80:19` | `<` to `<=` | Killed: `mutation_peak_endpoint_is_a_valid_root` accepts a target equal to the peak. |
| `src/normal.rs:80:19` | `<` to `==` | Killed: `mutation_peak_endpoint_is_a_valid_root` accepts a smaller target and rejects a larger one. |
| `src/normal.rs:86:26` | `<` to `<=` | Killed: `mutation_unit_target_uses_the_lower_bracket` observes the half-depth evaluation at an exact unit target. |
| `src/section.rs:94:5` | delete `-` | Killed: `high_order_circle_coefficients_keep_their_negative_signs` observes the public coefficient's negative sign. |
| `src/section.rs:112:5` | delete `-` | Killed: the same sign test observes the second public coefficient's negative sign. |
| `src/section.rs:148:25` | `<` to `<=` | Killed: `circle_series_boundary_matches_independent_strip_quadrature` checks the rounded area at the exact half-angle switch. |
| `src/weir.rs:285:57` | `*` to `+` | Killed: `weir_oracle_bits_are_preserved_under_power_of_two_scaling` checks a scaled oracle root. |
| `src/weir.rs:285:86` | `*` to `+` | Killed: `roots_keep_correctly_rounded_oracle_bits` distinguishes the changed upper bound. |
| `src/weir.rs:285:86` | `*` to `/` | Killed: `large_rectangular_limit_does_not_probe_twice_the_upper_bound` rejects an overflowing inflated upper bound. |
| `src/weir.rs:288:12` | `*` to `+` | Killed: the scaled oracle test distinguishes an absolute offset in the lower bracket. |
| `src/weir.rs:288:12` | `*` to `/` | Killed: the large-head test distinguishes an overflowing initial probe before downward growth can restore the bracket. |

The critical-depth equivalences also appear in the preceding mutation report;
extra pure internal evaluations have no public callback or evaluation counter.
The separate normal-depth helper tests deliberately supply callbacks to observe
its private evaluation contract.

Validation: the final location-filtered cargo-mutants 27.1.0 replay tests 30
mutations: 19 caught, 11 missed, zero timeouts and zero unviable builds. Four of
the caught mutations are additional operators at the selected locations; the
original 26 therefore comprise 15 caught and the 11 equivalents listed above.
The final replay uses the library unit tests and this row's integration binary.
Clippy passes for all workspace targets, and no_std focused tests pass (28 unit
tests and 15 integration tests; the integration suite takes 0.32 seconds).

The unrestricted 531-mutant sweep was started but not completed: the first run
filled shared `/tmp` storage, and later full-suite rebuilds exceeded the available
session budget. Its interrupted results are not counted as kills. Subsequent
runs use temporary storage under `target/`, two workers, and no debug information
to limit build storage; production arithmetic and test assertions are unchanged.

The complete gate reached Go Staticcheck after passing Rust, C, WebAssembly,
and Python checks, then stopped on a read-only shared Staticcheck cache. A retry
used writable caches under `target/` but was interrupted at the session limit;
`GATE GREEN` was not obtained.
