52 previously uncaught; final killed and equivalent counts pending the mutation sweep.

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
