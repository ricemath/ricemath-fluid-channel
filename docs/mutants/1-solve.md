52 previously uncaught; classification pending the final mutation sweep.

Tests are in the private solver unit-test module of src/solve.rs.
Production source is unchanged. Reference points come from dyadic boundaries
and rational intersections of constant residuals, not generated fixture edits.

The growth counter cannot reach 2200: f64 doubling or halving reaches
infinity or zero in at most 2099 steps; f32 takes fewer steps.
The two sign-boundary comparisons cannot see equality because exact endpoint
and interior target matches return before residual classification.
