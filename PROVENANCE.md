# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| scipy (`scipy.optimize.brentq`) | 1.18.1 | BSD-3-Clause | documentation | route X values of the roots; source not read |
| The books cited in `spec/*.yaml` (Chow 1959, named by the plan row; the FHWA manual HDS-5, named by the plan row) | as published | books and a US government manual (cite, no text copied) | text | named as sources of the relations; not read for the seed (`read: none`) |

The Rust code is written new from the mathematical relations (the geometry of the rectangle, the
trapezoid, the triangle and the circular segment; the Froude number and critical flow; Manning's and
Chezy's equations; specific energy and specific force; the gradually varied flow equation and the
direct and standard step methods; the weir equations from the energy equation; the energy equation of
a full culvert barrel). No upstream code is ported. The stable forms of the module docs (the half
angle by `asin`, the top width `2 sqrt(y (D - y))`, the Taylor series of the segment area and moment,
`V = Q / A` before squaring, the Belanger form `4 F^2 y / (sqrt(1 + 8 F^2) + 1)`) were derived in the
seed session from these relations and checked against the oracle.

No open-channel package is installed in the oracle environment, and none was read: route X is numpy or
scipy of the same textbook forms. The oracle environment also holds `fluids` 1.3.1 (MIT); it was not
used for this crate. The culvert inlet-control equations of HDS-5 and their coefficient tables are not
in this crate: the manual was not read and its data licence is not recorded here.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, or of another hydraulics library, while writing this repository. Nothing was
downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

## Citation table

Each spec names its sources. The Read column says whether the source text was read: `direct`, `via` or `none`. Where it says `none`, no source text was read.

| Spec | Source | Locator | Read |
|---|---|---|---|
| critical | The definition of the Froude number and of critical flow as the open-channel hydraulics textbooks give it; no source text was read | missing | none |
| critical | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| critical | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| culvert | The energy equation of a full culvert barrel (entrance, friction and exit losses) as the hydraulics textbooks give it; no source text was read. The FHWA manual HDS-5 (named by the plan row) was not read | missing | none |
| culvert | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| culvert | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| culvert_inverse | Textbook full-barrel energy and Manning relations; no source text read | missing | none |
| energy | The specific energy of open-channel flow as the hydraulics textbooks give it; no source text was read | missing | none |
| energy | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| energy | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| energy_curve | The specific energy and the discharge diagram of open-channel flow as the hydraulics textbooks give them; no source text was read | missing | none |
| energy_curve | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| gvf | The gradually varied flow equation and the direct step method as the open-channel hydraulics textbooks give them; no source text was read | missing | none |
| gvf | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| gvf | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| jump | The momentum function and the hydraulic jump (Belanger) as the hydraulics textbooks give them; no source text was read | missing | none |
| jump | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| jump | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| normal | Manning's and Chezy's equations of uniform flow as the open-channel hydraulics textbooks give them; no source text was read | missing | none |
| normal | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| normal | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| profile_class | Textbook gradually varied flow profile classification; no source text was read | missing | none |
| section | The geometry of the rectangle, trapezoid, triangle and circular segment as the hydraulics and geometry textbooks give it; no source text was read in the seed session | missing | none |
| section | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| section | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| step | The energy equation of the standard step method as the open-channel hydraulics textbooks give it; no source text was read | missing | none |
| step | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| step | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| step_profile | The standard step method of water surface profiles as the open-channel hydraulics textbooks give it; no source text was read | missing | none |
| step_profile | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| uniform | Manning's and Chezy's equations of uniform flow as the open-channel hydraulics textbooks give them; no source text was read | missing | none |
| uniform | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| uniform | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| uniform_inverse | Textbook Manning and Chezy relations and uniform-flow force balance; no source text read | missing | none |
| weir | The weir equations from the energy equation and critical flow as the hydraulics textbooks give them; no source text was read | missing | none |
| weir | Chow, V. T., Open-Channel Hydraulics, McGraw-Hill, 1959 (named by the plan row FLUID-4; not read in the seed session) | missing | none |
| weir | numpy and scipy (BSD-3-Clause), numpy 2.5.5, scipy 1.18.1 | missing | none |
| weir_heads | Strip integral of the energy relation; no source text read | missing | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
