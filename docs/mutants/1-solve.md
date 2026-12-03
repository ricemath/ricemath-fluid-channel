52 previously uncaught; 50 killed by this row; 2 equivalent.

The solver is private, so all new tests live in `src/solve.rs` under
`#[cfg(test)]`. Production code is unchanged. Reference probes use exact dyadic
boundaries and rational intersections of constant residuals.

The stagnant-growth test exercises `hi = 0`: doubling cannot escape zero,
so the growth counter is observable and its mutations are not equivalent.
The downward-growth test checks that zero is rejected before evaluating it.

The two residual sign comparisons cannot observe zero: exact endpoint and
interior target matches return before residual classification.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/solve.rs:107:33` | `<` to `<=` | Endpoint equality returns before `g_lo` is formed, so its sign comparison cannot see zero. |
| `src/solve.rs:130:16` | `<` to `<=` | `fx == target` returns before `gx` is formed, so its sign comparison cannot see zero. |

Coverage checks endpoint bits, ties, function-evaluation counts, both Illinois
weight updates, exact tolerance boundaries, subnormal midpoint stagnation,
secant safeguards, refinement exhaustion, and growth exhaustion at zero.
Translated brackets and a nonzero target distinguish width and residual
arithmetic that zero-based probes cannot detect.

Validation uses cargo-mutants 27.1.0 with:

```text
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-channel -f src/solve.rs --no-shuffle -j 4 -o target/mutants-solve
```

The four unbuildable mutations in the full sweep are outside the original 52.
The mutation runner exits 2 when equivalent survivors remain; they are listed
above rather than counted as killed.

Final full sweep: 115 tested, 109 caught, 2 equivalent survivors, 4 unbuildable,
and no timeouts.

The final `tools/gate.sh` run exited 0 and ended with `GATE GREEN`.
