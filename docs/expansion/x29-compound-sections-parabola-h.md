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

Go port (2026-12-17): the ten functions built above exist in `go/shapes.go` and are tested in `go/shapes_test.go` against `tests/data/shapes.tsv` with the Rust tolerances. The four sediment functions built below exist in `go/sediment.go` and are tested in `go/sediment_test.go` against `tests/data/sediment.tsv` in the same way.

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

## Part-full culvert flow and unsteady flow (search of `src/` by name, 2026-12-16)

Search terms: part-full, partial, culvert, kinematic, muskingum, cunge, route, routing, unsteady,
hydrograph. Hits are in `src/culvert.rs`, `src/normal.rs`, `src/uniform.rs` and `src/section.rs` only.
No unsteady-flow function exists.

| Function | Status | Where / reason |
|---|---|---|
| part-full circular culvert discharge (uniform flow) | already present | `manning_discharge` and `chezy_discharge` (`src/uniform.rs`) with `Section::Circle`; the depth is at most the diameter |
| part-full circular culvert normal depth | already present | `normal_depth` and `chezy_normal_depth` (`src/normal.rs`) with `Section::Circle`; a discharge above the circle maximum returns `Error::NoValue` |
| full-barrel outlet control | already present | `culvert_full_flow_loss`, `culvert_outlet_control_headwater` and the two discharge inverses (`src/culvert.rs`); the barrel flows full |
| part-full culvert on a horseshoe or egg barrel | left out | the horseshoe and egg geometry is left out (section above); no source text for the arcs |
| kinematic wave routing (KW) | left out | see below |
| Muskingum-Cunge routing (MC) | left out | see below |

The depth below 0 or at or above the full bore is rejected by the present functions with the crate's
`Error` (no panic); `Section::Circle` documents this.

## Left out: unsteady flow routing (KW and MC)

1. No text source for either method was read on this machine (offline run), and the citation rule
   forbids a locator that was not read. No published worked hydrograph is available to use as the
   reference for the routed peak flow and peak time, and a value must not be invented.
2. The fixture rule forbids a typed reference value. A new reference needs a generator under
   `tools/oracle/` (mpmath, or a published table added to `PROVENANCE.md`), and a row may not edit
   `tools/` or `tests/fixtures/`.
3. A new public module needs a line in `src/lib.rs`, which a function row may not edit
   (`AGENTS.md` section 3.1).

To build them later, the owner must: (a) add the sources (a routing text and a worked example) to
`PROVENANCE.md`; (b) add `tools/oracle/gen_routing.py` and its fixtures; (c) allow `src/lib.rs`
for `pub mod routing`. Planned names, one per published method, with the abbreviation in the name:
`route_kinematic_wave_kw` and `route_muskingum_cunge_mc`. The two differ significantly (KW has no
attenuation of the peak by diffusion; MC does), so both are to be provided. Signatures are not fixed
until a source is read.

## Sediment transport (search of `src/` by name, 2026-12-17)

No hit for shields, sediment, bed load, incipient, meyer or einstein: no function was present
(`mean_boundary_shear_stress` can give a bed shear stress). `PLAN.md` and `docs/sverif/expansion.md`
(A3) deferred it; the owner request of 2026-12-15 asks for it. New: `src/sediment.rs` (Go port: `go/sediment.go`),
SI units, `Result<T, Error>`, bed load 0 at or below `critical_shields`. No source text was read
(`read: none`); tests use mpmath; no data table and no code of another library.

| Function | Status | Signature |
|---|---|---|
| Shields parameter | built | `shields_parameter<T: Float>(shear_stress: T, sediment_density: T, water_density: T, grain_diameter: T, g: T)` |
| shear stress at incipient motion | built | `critical_shear_stress<T: Float>(critical_shields: T, sediment_density: T, water_density: T, grain_diameter: T, g: T)` |
| bed load, Meyer-Peter Mueller (MPM) | built | `bedload_mpm<T: Float>(shear_stress: T, critical_shields: T, sediment_density: T, water_density: T, grain_diameter: T, g: T)` |
| bed load, Einstein-Brown (EB) | built | `bedload_eb<T: Float>(shear_stress: T, critical_shields: T, sediment_density: T, water_density: T, grain_diameter: T, g: T, viscosity: T)` |
| critical Shields parameter from grain size (a Shields curve) | left out | an empirical fit with no source read; `critical_shields` is a caller input (owner decision D13) |
| weak-transport curve of Einstein | left out | no source read; `bedload_eb` is the cubic relation of Brown only |
| suspended load, total load | left out | not asked for (the task names incipient motion and bed load) |

## C and WebAssembly exports

Every function listed as built above is exported. C: `rm_fluidchannel_<name>` and `..._f32`, declared
in `capi/include/ricemath_fluidchannel_expansion.h`; a compound section is passed as five scalars.
JavaScript and TypeScript: `loadExpansion()` in `wasm/js/fluid-channel.js`, members in camelCase.
They are kept out of the main header and the main wasm number table, which the other language
bindings mirror in full; this part adds nothing to the other modules of those bindings.
Also built in Ada (`Ricemath_Fluid_Channel.Expansion`) and Perl (`Math::RiceMath::FluidChannel::Expansion`).

## MATLAB/Octave and Excel

Every function listed as built above is also callable from MATLAB/Octave
(`ricemath.fluidchannel.<name>`), the Excel add-in and the XLL (`FLUIDCHANNEL.<NAME>`), with the
arguments in the order of the C header. The MEX gateway and the XLL call the C functions; the
add-in calls `loadExpansion`. They are kept in their own lists (`matlab/tests/test_expansion.m`,
`excel/src/expansion.ts`, `excel-xll/src/expansion_list.h`), so the per-language user pages, which
cover the main functions, do not name them.

## Python

Every function listed as built above (parabola, compound, sediment) is callable from Python through ctypes in `python/pyrmathfluidchannel/_expansion.py` (plain float arguments, `_f32` twins); `python/tests/test_expansion.py` replays `tests/data/shapes.tsv` and `tests/data/sediment.tsv` at the Rust tolerances (1e-13, 2e-5). The pyo3 module (`python/pyo3/src/expansion.rs`) exports the same names, with `_f32` twins and the same argument order; it compiles (`cargo check`), but the extension was not built or run against the replay here.
