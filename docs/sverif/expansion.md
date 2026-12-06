# Post-0.1 expansion scope

This is a proposal, not a change to PLAN.md, the work packet or the release scope.
Inputs read: AGENTS.md, PLAN.md, PROVENANCE.md, docs/sverif/dod.md, all 16 spec files,
and the public module and re-export declarations of src/lib.rs. No implementation was inspected.
No upstream hydraulics module exists in the permitted sources; candidates come from repository
relations and the textbook topics named by PLAN.md, not a purported upstream API inventory.
SKIPPED: upstream documentation/text download and pinned-version verification; network access
is prohibited in this run. No download was attempted. No source text or external code was read.

Source keys below distinguish recorded permissions from a fresh licence check:
- **R**: algebra derived from the named repository spec; repository terms MIT OR Apache-2.0.
  No external text or data is needed for the four detailed proposals.
- **C**: Chow, *Open-Channel Hydraulics* (1959), as published; copyrighted textbook,
  permitted for reading/citation by PROVENANCE.md; not read, no text copied, locator missing.
  Topic attribution follows PLAN.md, not a checked page or equation. No redistribution right claimed.
- **H**: FHWA HDS-5, as published, named by PLAN.md and PROVENANCE.md; government manual,
  not read. Exact edition, third-party material and coefficient-data terms need owner checking;
  no blanket public-domain claim is made for tables.
- **V**: oracle packages recorded in PROVENANCE.md: mpmath 1.4.1, numpy 2.5.5 and
  scipy 1.18.1, each BSD-3-Clause. Versions/licences are repository records, not freshly verified.

Every candidate uses V for planned validation, independently of the Rust implementation:
O = mpmath 100-digit mathematics, X = numpy float64 and scipy brentq/quadrature where needed,
P = identities, limits and dimensional scaling. Proposed tests include both f32 and f64,
invalid/nonfinite inputs and ill-conditioned cases. No numerical fixture values are supplied here.
New fixture pairs, mirror bounds and manifest updates require a separately authorized generator row;
existing fixtures, tools and test helpers cannot be changed by a function row.

Estimates are counts of size-m rows, not promises to fit a large feature into one session.
A scalar function including spec, oracle and generated fixtures costs 1-2 rows (generator and core
file sets must be assigned separately). **B** adds 6 m rows per small function/group: C, wasm,
Go pure, Go cgo, ctypes and pyo3, each with replay/error tests and docs. Pyo3 is a future surface,
not present in the done-bar base; its dependencies and packaging require owner approval.
MATLAB, Perl and XLL would add 1 m row each if included in the future done bar.
Any row requiring over 40 minutes of writing must split at a useful dependency boundary.

In the table, all signatures are sketches with `<T: Float>` and `Result<..., Error>`;
`Section`, `Culvert`, slices and scalar names follow the existing unit-neutral API.
New type names are explicitly provisional. Ownership is FLUID-4 unless another shelf is stated.

| ID / kind | Name and Rust signature sketch | User reason and source | Source / licence | Oracle routes | Size | Needs and disposition |
|---|---|---|---|---|---|---|
| C1 Convenience | `broad_crested_weir_head(width:T, discharge:T, cd:T, g:T) -> Result<T,Error>` | A measured flow can be turned into head without hand-inverting the discharge relation (spec/weir.yaml). | R: weir; V | O closed inverse; X forward root; P round trip | 1-2 m + B | No new dependency/tool; draft below. Caller cd, free flow only. |
| C2 Convenience | `depth_from_area(section:Section<T>, area:T) -> Result<T,Error>` | An area-based flow calculation can recover depth for any existing section (spec/section.yaml). | R: section; V | O analytic/segment root; X strip quadrature root; P area round trip | 2 m + B | Existing solver; no new tool. Preserve C4 shapes; draft below. |
| C3 Convenience | `discharge_at_froude(section:Section<T>, depth:T, froude:T, g:T) -> Result<T,Error>` | A caller specifying a flow regime can recover Q from target Fr (spec/critical.yaml). | R: critical; V | O rearranged Fr; X independent geometry; P Fr round trip | 1-2 m + B | No new tool; reject zero top width; draft below. |
| C4 Convenience | `circular_deep_normal_depth(diameter:T, discharge:T, n:T, slope:T, k:T) -> Result<T,Error>` | A circular channel can have a deeper normal root which normal_depth deliberately omits (spec/normal.yaml). | R: normal; V | O deep-branch root; X brentq above peak; P discharge balance | 2 m + B | Decide peak/equality policy and robust bracket; only Q between full and maximum capacities. No pressurized flow. |
| C5 Convenience | `chezy_critical_slope(section:Section<T>, discharge:T, c:T, g:T) -> Result<T,Error>` | A Chezy user needs the critical slope without first finding yc and geometry (spec/uniform.yaml). | R: uniform/critical; V | O critical root then slope; X independent root; P critical discharge balance | 1-2 m + B | Existing critical solver; no new tool; draft below. |
| S1 Sibling | `compound_manning_discharge(parts:&[Subsection<T>], depth:T, slope:T, k:T) -> Result<T,Error>` | Floodplain users need conveyance across multiple subsections (PLAN.md adjustment 4, compound sections). | C copyrighted, unread; V; caller roughness | O sum conveyances; X separate subdivision; P identical-part limits | 4-6 m + B | Omission was release scope; still holds. Research wetted interfaces and define borrowed Subsection; no automatic roughness table. |
| S2 Sibling | `parabolic_geometry(width:T, bank_depth:T, depth:T) -> Result<Geometry<T>,Error>` | A smooth ditch shape needs area/perimeter without a trapezoidal approximation (PLAN.md adjustment 4, parabola). | C copyrighted, unread; analytic geometry; V | O strip/arc integration; X quadrature; P scaling | 2-3 m + B | Omission was shape scope; still holds. Define parabola and output Geometry; check stable arc length with available Float methods. |
| S3 Sibling | `arched_geometry(shape:ArchedSection<T>, depth:T) -> Result<Geometry<T>,Error>` | Horseshoe and egg conduits need explicit geometry rather than a circle surrogate (PLAN.md adjustment 4). | C copyrighted, unread; shape data terms unresolved; V | O piecewise integrals; X quadrature; P continuity | 4-6 m + B | Scope omission still holds. Research exact outline; owner must approve any standard-shape data; no design-code dimensions. |
| S4 Sibling | `culvert_part_full_loss(culvert:Culvert<T>, depth:T, discharge:T, k:T, g:T) -> Result<T,Error>` | A caller with a known free-surface depth needs losses outside the full-barrel assumption (PLAN.md adjustment 4). | R: culvert/section; C unread; V; caller losses | O energy balance; X independently computed geometry; P full-depth limit | 3-5 m + B | Omission still holds: regime and exit-loss model need research; no automatic inlet/outlet control selection. |
| S5 Sibling | `hydraulic_table(section:Section<T>, depths:&[T], output:&mut [HydraulicRow<T>]) -> Result<(),Error>` | Rating-table users need geometry and conveyance at caller depths without allocation (PLAN.md adjustment 4, hydraulic tables). | R: section/uniform; V; no published data | O per-depth geometry; X quadrature; P scalar equality | 2-3 m + B | Scope omission still holds. Define columns, slice errors and partial writes; computed values only, no copied tables. |
| S6 Sibling | `culvert_inlet_headwater(discharge:T, inlet:InletInputs<T>, g:T) -> Result<T,Error>` | Culvert users also need the inlet-controlled regime named in the catalog scope (PLAN.md adjustment 1). | H unread; coefficient terms unchecked; V | O selected relation; X independent root; P dimensional scaling | research 2 m, then 4-6 m + B | Original reason still holds: unread coefficients/licence. Blocked pending source/terms and D13 review; caller coefficients only, no tables or design factors. |
| A1 Adjacent | `free_sluice_discharge(width:T, opening:T, head:T, cd:T, g:T) -> Result<T,Error>` | A user modelling a weir-controlled reach may also have a free gate outlet (frequent-use hypothesis beside spec/weir.yaml). | C topic to verify; copyrighted, unread; V; caller cd | O energy strip integral; X quadrature; P small-opening limit | research 1 m, then 2 m + B | FLUID-4 proposed owner. Confirm head datum, contraction model and free-flow domain; no empirical correlation. |
| A2 Adjacent | `saint_venant_step(state:&mut [Cell<T>], dt:T, model:ChannelModel<T>) -> Result<(),Error>` | Flood-wave users need time-dependent flow beyond steady GVF (PLAN.md adjustment 4, unsteady flow). | C topic unread; additional sources unapproved; V | O manufactured solutions; X independent discretization; P mass balance | research 2-3 m, then at least 8 m + B | Separate unsteady-channel catalog crate proposed; shelf ID unavailable here, owner must assign. Release-scope omission still holds; stability/boundaries need research and borrowed buffers. |
| A3 Adjacent | `bedload_flux(shear:T, material:Sediment<T>, coefficient:T) -> Result<T,Error>` | A channel user assessing bed motion needs sediment mechanics beyond mean shear (PLAN.md adjustment 4, sediment transport). | C topic unread; empirical data terms unresolved; V | O chosen model; X independent expression; P threshold/units | research 2 m, then at least 4 m + B | Separate sediment-transport catalog crate proposed; shelf ID unavailable, owner must assign. Scope omission still holds; choose relation, data permissions and caller coefficients first. |

PLAN.md exclusions not turned into new implementation proposals:
- Profile classification, station profiles, bindings and Python already have implemented specs or
  existing surfaces per dod.md. They are reconciliation items for SVERIF-2, not expansion candidates.
- Design codes remain excluded by D13. No clause, safety factor or design table is proposed.
- Units remain caller-consistent under C2; no conversion framework or dependency is proposed.
- Empirical roughness/weir correlations remain excluded: adjustment 2's unread-source reason holds,
  and caller-provided n/cd remains mandatory. Source reading alone would not authorize design data.
- Direct-step integration remains the stated discrete sum; no replacement of its definition.

The four draft specs below use precisely the existing spec fields, `status: proposed`, and named
future test files. They are not executable contracts or new fixture files. Fixture paths name planned
pairs under tests/data/ (including `_f32` twins), following the later specs, not tests/fixtures/.
Before implementation, assign authorized module/test/spec rows and a separate generator row;
preserve no_std, libm-only math, no allocation, lint v1 and generated conditioned tolerances.
Future Given/When/Then tests below must run under one minute and cover errors for both float types.
No Petri change, whole-board read, service action or stored task settings are part of this proposal.

Ranked list (best use-to-size first; research-heavy entries intentionally last):
1. **C1** [broad_crested_weir_head](proposed/broad_crested_weir_head.yaml): decide name and binding rollout; the mathematical domain is specified.
2. **C3** [discharge_at_froude](proposed/discharge_at_froude.yaml): approve zero-top-width NoValue and target-Fr naming.
3. **C5** [chezy_critical_slope](proposed/chezy_critical_slope.yaml): approve grouping with uniform functions and inherited critical-root errors.
4. **C2** [depth_from_area](proposed/depth_from_area.yaml): approve positive-area-only policy and full-circle endpoint conditioning.
5. **C4** circular_deep_normal_depth: decide exact-peak tolerance and branch-endpoint semantics before scheduling generator work.
6. **S5** hydraulic_table: decide output columns, slice validation and partial-write behavior.
7. **S2** parabolic_geometry: decide shape parameterization, Geometry type and geometry-only versus full Section support.
8. **S1** compound_manning_discharge: decide subsection interfaces and whether conveyance summation fits the requested use.
9. **A1** free_sluice_discharge: confirm demand and source-backed free-flow/head-datum definition.
10. **S4** culvert_part_full_loss: settle regime, exit velocity reference and full-flow continuity assumptions.
11. **S3** arched_geometry: choose explicit outlines and clear any shape-data terms before source/generator rows.
12. **S6** culvert_inlet_headwater: resolve manual edition, coefficient terms and D13 compliance; remains blocked.
13. **A2** saint_venant_step: owner assigns catalog crate/shelf and a separately scoped solver research milestone.
14. **A3** bedload_flux: owner assigns catalog crate/shelf and approves the model and data terms before research.
