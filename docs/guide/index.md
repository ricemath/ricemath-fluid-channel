# Choose an open-channel hydraulics calculation

Find Rust functions for open-channel discharge (m³/s), depth and head loss (m), and water surface profiles using Manning, Chezy, Froude, Belanger, weir, and step relations.

## What you can compute

The groups below follow the [README](../../README.md). SI units are examples; use one consistent unit system per call.

- [Compute channel area, wetted perimeter, and hydraulic radius](channel-section-geometry.md): Find wetted geometry for rectangular, trapezoidal, triangular, and part-full circular sections.
- [Compute Froude number and critical depth](froude-number-and-critical-depth.md): Identify the critical-flow boundary from geometry, discharge, and gravity.
- [Compute Manning and Chezy discharge and normal depth](manning-chezy-discharge-and-normal-depth.md): Calculate uniform flow or invert it for depth with caller-supplied roughness or Chezy coefficient.
- [Compute specific energy and alternate depth](specific-energy-and-alternate-depth.md): Find energy head and the other depth with equal energy.
- [Compute hydraulic jump sequent depth and head loss](hydraulic-jump-sequent-depth-and-head-loss.md): Find conjugate depths with equal momentum and the energy lost across a jump.
- [Compute gradually varied flow with direct and standard steps](gradually-varied-flow-direct-and-standard-step.md): Find friction slope, local depth gradient, distance between depths, or depth at the next station.
- [Compute rectangular, V-notch, and broad-crested weir flow](weir-discharge-and-head.md): Calculate discharge over a crest or rectangular weir head using a caller-supplied coefficient.
- [Compute full-barrel culvert outlet-control headwater](culvert-outlet-control-headwater.md): Calculate entrance, friction, and exit losses and the resulting headwater for a full circle or box barrel.
- [Compute sediment incipient motion and bed-load transport](sediment-incipient-motion-and-bedload.md): Find the Shields parameter, the threshold shear stress and the bed-load rate by Meyer-Peter and Mueller or Einstein-Brown.
- [Compute parabola and compound section geometry and conveyance](parabola-and-compound-section-shapes.md): Find area, top width, perimeter, hydraulic radius and the divided or single-channel conveyance.
- [Compute trapezoidal weir flow and the head of trapezoidal and V-notch weirs](trapezoidal-weir-and-v-notch-head.md): Calculate trapezoidal discharge and recover the head above the crest from a discharge.
- [Compute the discharge at a given energy and the discharge of a full culvert barrel](energy-discharge-curve-and-culvert-discharge.md): Find the minimum specific energy, the discharge at an energy, and the culvert discharge from a loss or a headwater.

## Which function do I need?

| Question or synonym | Public function(s) | Guide |
|---|---|---|
| What is the wetted area, perimeter, free-surface width, hydraulic radius, or centroid depth? | `flow_area`, `wetted_perimeter`, `top_width`, `hydraulic_radius`, `centroid_depth` | [Section geometry](channel-section-geometry.md) |
| Is flow subcritical, critical, or supercritical? What is the critical depth? | `froude_number`, `critical_depth` | [Froude and critical flow](froude-number-and-critical-depth.md) |
| What discharge does a uniform channel carry? Manning flow or Chezy flow? | `manning_discharge`, `chezy_discharge` | [Uniform discharge](manning-chezy-discharge-and-normal-depth.md) |
| What is normal depth, uniform depth, or the smaller circular-flow root? | `normal_depth`, `chezy_normal_depth` | [Normal depth](manning-chezy-discharge-and-normal-depth.md) |
| What bed slope makes normal depth equal critical depth? | `critical_slope` | [Manning critical slope](manning-chezy-discharge-and-normal-depth.md) |
| What is specific energy head, or the alternate depth with equal energy? | `specific_energy`, `alternate_depth` | [Specific energy](specific-energy-and-alternate-depth.md) |
| What is the momentum function or specific force? | `specific_force` | [Hydraulic jump momentum](hydraulic-jump-sequent-depth-and-head-loss.md) |
| What is the conjugate or sequent depth, Belanger jump depth, or jump energy loss? | `sequent_depth`, `jump_head_loss` | [Hydraulic jump](hydraulic-jump-sequent-depth-and-head-loss.md) |
| What is the Manning friction slope, energy slope, or local water-depth gradient dy/dx? | `friction_slope`, `gvf_slope` | [GVF slopes](gradually-varied-flow-direct-and-standard-step.md) |
| How far apart are two known depths? Direct step method? | `direct_step_length` | [Direct step distance](gradually-varied-flow-direct-and-standard-step.md) |
| What is the depth at the next station? Standard step or backwater calculation? | `standard_step_depth` | [Standard step depth](gradually-varied-flow-direct-and-standard-step.md) |
| What is sharp-crested rectangular weir flow or head over the crest? | `rectangular_weir_discharge`, `rectangular_weir_head` | [Rectangular weir](weir-discharge-and-head.md) |
| What is triangular notch, V-notch, or broad-crested weir discharge? | `v_notch_weir_discharge`, `broad_crested_weir_discharge` | [Weir flow](weir-discharge-and-head.md) |
| What is full-pipe culvert loss or outlet-control headwater above the inlet invert? | `culvert_full_flow_loss`, `culvert_outlet_control_headwater` | [Full-barrel culvert](culvert-outlet-control-headwater.md) |
| Do grains move at this shear stress? What is the bed-load rate? | `shields_parameter`, `critical_shear_stress`, `bedload_mpm`, `bedload_eb` | [Sediment](sediment-incipient-motion-and-bedload.md) |
| What is the area, top width, perimeter or hydraulic radius of a parabola or a compound (floodplain) section? What is its conveyance? | `parabola_area`, `parabola_top_width`, `parabola_wetted_perimeter`, `parabola_hydraulic_radius`, `compound_flow_area`, `compound_wetted_perimeter`, `compound_top_width`, `compound_hydraulic_radius`, `compound_conveyance_dcm`, `compound_conveyance_scm` | [Parabola and compound sections](parabola-and-compound-section-shapes.md) |
| What is trapezoidal weir flow? What head gives this discharge over a trapezoidal or V-notch weir? | `trapezoidal_weir_discharge`, `trapezoidal_weir_head`, `v_notch_weir_head` | [Trapezoidal weir and weir heads](trapezoidal-weir-and-v-notch-head.md) |
| What is the least energy for this discharge? What is the most discharge at this energy? What is the discharge at a depth and energy? | `minimum_specific_energy`, `max_discharge_at_energy`, `energy_discharge` | [Energy-discharge curve](energy-discharge-curve-and-culvert-discharge.md) |
| What discharge does a full culvert barrel pass for a given loss or headwater? | `culvert_full_flow_discharge`, `culvert_outlet_control_discharge` | [Culvert discharge](energy-discharge-curve-and-culvert-discharge.md) |

## Check assumptions and validation

The crate implements pure mechanics; roughness and coefficients are caller inputs. [Release scope](../../PLAN.md) excludes design-code factors, culvert inlet control, and part-full culvert flow. Each page gives input domains, errors, pitfalls, and fixture results from the [validation report](../validation-report.json). Run the matching examples in [tests/doc_examples.rs](../../tests/doc_examples.rs).
