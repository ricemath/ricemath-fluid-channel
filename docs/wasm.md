# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module and numbered core calls | Implemented |
| 2: JavaScript wrapper | Planned |
| 3: types check and fixture replay gate | Planned |
| 4: wrapper guide and example | Planned |

## Module ABI

No imports or wasm-bindgen. Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-fluid-channel-wasm`. Addresses are unsigned 32-bit byte offsets in exported memory. Lists contain little-endian f64 values (8-byte alignment). Call `rm_fluidchannel_wasm_args(count)` to allocate inputs, write them through a fresh memory view, then call `rm_fluidchannel_wasm_call(function)` or `rm_fluidchannel_wasm_call_f32(function)`. Read `rm_fluidchannel_wasm_result_ptr()` and `rm_fluidchannel_wasm_result_len()` after success. The f32 call rounds each float argument to f32 and widens each result to f64. Tags, counts and steps remain integers. Allocation or calls can grow memory: recreate JavaScript views afterwards. Pointers remain valid until the next allocation or call. Invalid allocation returns 0 and makes the next call malformed. Every allocation and call clears results. `rm_fluidchannel_wasm_error_ptr()` addresses the C error detail (208 bytes): code i32 at 0, set u32 at 4, expected/found/index u64 at 8/16/24, expected_value/found_value f64 at 32/40, field UTF-8[32] at 48, reason UTF-8[128] at 80. All numbers except code are zero. Text fields are NUL-terminated. Success resets detail. Status is 0, the C error code (kind + 256 times one-based C argument position), or 100 (`bad_call`). Kinds are 1 invalid_input, 2 out_of_range, 3 no_value, 4 no_convergence, 5 null_pointer, 6 panic, 7 unknown_error. Appended calls use their listed core argument positions; existing step calls retain C reach grouping. `rm_fluidchannel_wasm_status_name(status)` returns a static NUL-terminated C kind name or `bad_call`. `rm_fluidchannel_wasm_version()` returns a static NUL-terminated version. `rm_fluidchannel_wasm_function_count()` returns 40; `rm_fluidchannel_wasm_function_name(function)` returns a static NUL-terminated name, or 0 for unknown numbers. Wrong counts, unknown numbers, invalid integers and lists above 16777216 values return 100 with no results.

Records flatten in C field order: `section` = width, bottom_width, side_slope, diameter, kind (0 rectangle, 1 trapezoid, 2 triangle, 3 circle); `culvert` = diameter, span, rise, length, n, entrance_loss, barrel (0 circle, 1 box); `reach` = discharge, n, slope, k, g. Unused dimensions are ignored. `depths[2]` is two adjacent values. For standard_step_profile, stations has a length prefix, then stations and the initial depths list; the result is the new depths list. Profile classes M1/M2/M3/S1/S2/S3/C1/C3/H2/H3/A2/A3 map to 0 through 11. Numbers 0–26 follow C export declarations. Additions follow root module order and declaration order within each module; these 13 functions currently have no root function re-export. Their signatures are unchanged; calls use the core modules directly.

| Number | Function | Arguments (records expanded as above) | Results |
|---|---|---|---|
| 0 | `manning_discharge` | section, depth, n, slope, k | value |
| 1 | `chezy_discharge` | section, depth, c, slope | value |
| 2 | `critical_slope` | section, discharge, n, k, g | value |
| 3 | `normal_depth` | section, discharge, n, slope, k | value |
| 4 | `chezy_normal_depth` | section, discharge, c, slope | value |
| 5 | `friction_slope` | section, depth, discharge, n, k | value |
| 6 | `gvf_slope` | section, depth, discharge, n, slope, k, g | value |
| 7 | `standard_step_depth` | section, discharge, n, slope, k, g, depth, dx | value |
| 8 | `direct_step_length` | section, discharge, n, slope, k, g, depths[2], steps | value |
| 9 | `culvert_full_flow_loss` | culvert, discharge, k, g | value |
| 10 | `culvert_outlet_control_headwater` | culvert, discharge, k, g, outlet_depth, slope | value |
| 11 | `flow_area` | section, depth | value |
| 12 | `wetted_perimeter` | section, depth | value |
| 13 | `top_width` | section, depth | value |
| 14 | `hydraulic_radius` | section, depth | value |
| 15 | `centroid_depth` | section, depth | value |
| 16 | `froude_number` | section, depth, discharge, g | value |
| 17 | `critical_depth` | section, discharge, g | value |
| 18 | `specific_energy` | section, depth, discharge, g | value |
| 19 | `alternate_depth` | section, depth, discharge, g | value |
| 20 | `specific_force` | section, depth, discharge, g | value |
| 21 | `sequent_depth` | section, depth, discharge, g | value |
| 22 | `jump_head_loss` | section, depth, discharge, g | value |
| 23 | `rectangular_weir_discharge` | width, head, cd, g | value |
| 24 | `v_notch_weir_discharge` | angle, head, cd, g | value |
| 25 | `broad_crested_weir_discharge` | width, head, cd, g | value |
| 26 | `rectangular_weir_head` | width, discharge, cd, g | value |
| 27 | `culvert_full_flow_discharge` | culvert, loss, k, g | value |
| 28 | `culvert_outlet_control_discharge` | culvert, headwater, k, g, outlet_depth, slope | value |
| 29 | `minimum_specific_energy` | section, discharge, g | value |
| 30 | `energy_discharge` | section, depth, energy, g | value |
| 31 | `max_discharge_at_energy` | section, energy, g | value |
| 32 | `profile_class` | section, depth, discharge, n, slope, k, g | profile code |
| 33 | `standard_step_profile` | section, reach, depth, stations[], depths[] | depths[] |
| 34 | `manning_roughness` | section, depth, discharge, slope, k | value |
| 35 | `chezy_coefficient` | section, depth, discharge, slope | value |
| 36 | `mean_boundary_shear_stress` | section, depth, slope, density, g | value |
| 37 | `trapezoidal_weir_discharge` | width, side_slope, head, cd, g | value |
| 38 | `trapezoidal_weir_head` | width, side_slope, discharge, cd, g | value |
| 39 | `v_notch_weir_head` | angle, discharge, cd, g | value |
