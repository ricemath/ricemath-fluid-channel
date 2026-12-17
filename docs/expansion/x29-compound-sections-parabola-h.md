# x29: compound, parabola, horseshoe and egg sections (section geometry)

Search of `src/` by name (2026-12-16): no compound, parabola, horseshoe or egg function existed.
`Section` has the rectangle, trapezoid, triangle and circle only. The new module `src/shapes.rs`
holds free functions (the `Section` enum is not changed). The crate conventions hold: generic
`Float` (`f32`, `f64`), `no_std`, `libm` only, `Error`, no allocation.

Sources: no text was read; every citation is `read: none`, locator missing. The tests use
mpmath at 100 digits (`tools/oracle/gen_shapes.py` writes `tests/data/shapes.tsv`).

| Function | Status | Signature |
|---|---|---|
| parabola area | built | `parabola_area<T: Float>(c: T, depth: T) -> Result<T, Error>` |
| parabola wetted perimeter | built | `parabola_wetted_perimeter<T: Float>(c: T, depth: T) -> Result<T, Error>` |
| parabola top width | built | `parabola_top_width<T: Float>(c: T, depth: T) -> Result<T, Error>` |
| parabola hydraulic radius | built | `parabola_hydraulic_radius<T: Float>(c: T, depth: T) -> Result<T, Error>` |
| compound area, perimeter, top width, hydraulic radius | built | `compound_flow_area`, `compound_wetted_perimeter`, `compound_top_width`, `compound_hydraulic_radius`: `(c: &Compound<T>, depth: T) -> Result<T, Error>` |
| compound conveyance, divided-channel method | built | `compound_conveyance_dcm<T: Float>(c: &Compound<T>, depth: T, n_main: T, n_plain: T, k: T) -> Result<T, Error>` |
| compound conveyance, single-channel method | built | `compound_conveyance_scm`, same signature |
| horseshoe section | left out | see below |
| egg section | left out | see below |

The parabola is `x = c sqrt(y)` (`c` in length^(1/2)). `Compound` is a trapezoidal main channel
with a flat floodplain at the bank height on each side (outer wall vertical). DCM and SCM differ
by more than 2 % on a wide floodplain (a test checks this), so both exist.

## Left out: horseshoe and egg

The horseshoe and the egg are made of several circular arcs, and the published standard
proportions differ between sources (the standard horseshoe, the egg of ratio 3:2, and others).
No source text for these definitions was read on this machine, and the citation rule forbids a
locator that was not read. A guess of the arc radii would give a shape that is not the published
one. They are left out until a source is read and added to `PROVENANCE.md`; the geometry
(area, perimeter and top width by piecewise arcs) can then be added in the same module.
