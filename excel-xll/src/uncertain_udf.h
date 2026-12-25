/* Written by tools/gen_xll_uncertain.py: do not edit. */
__declspec(dllexport) XLOPER12 *WINAPI xll_flow_area_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd);
XLOPER12 *WINAPI xll_flow_area_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_flow_area_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_wetted_perimeter_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd);
XLOPER12 *WINAPI xll_wetted_perimeter_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_wetted_perimeter_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_top_width_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd);
XLOPER12 *WINAPI xll_top_width_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_top_width_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_hydraulic_radius_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd);
XLOPER12 *WINAPI xll_hydraulic_radius_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_hydraulic_radius_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_centroid_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd);
XLOPER12 *WINAPI xll_centroid_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_centroid_depth_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_specific_energy_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd);
XLOPER12 *WINAPI xll_specific_energy_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_specific_energy_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_specific_force_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd);
XLOPER12 *WINAPI xll_specific_force_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_specific_force_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_sequent_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd);
XLOPER12 *WINAPI xll_sequent_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_sequent_depth_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_froude_number_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd);
XLOPER12 *WINAPI xll_froude_number_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_froude_number_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_energy_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double energy, double g, double depth_sd, double energy_sd, double g_sd);
XLOPER12 *WINAPI xll_energy_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double energy, double g, double depth_sd, double energy_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_energy_discharge_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){energy, energy_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_alternate_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd);
XLOPER12 *WINAPI xll_alternate_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_alternate_depth_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_jump_head_loss_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd);
XLOPER12 *WINAPI xll_jump_head_loss_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_jump_head_loss_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_critical_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double g, double discharge_sd, double g_sd);
XLOPER12 *WINAPI xll_critical_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double g, double discharge_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_critical_depth_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_minimum_specific_energy_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double g, double discharge_sd, double g_sd);
XLOPER12 *WINAPI xll_minimum_specific_energy_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double g, double discharge_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_minimum_specific_energy_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_max_discharge_at_energy_U(XLOPER12 *input, XLOPER12 *input_sd, double energy, double g, double energy_sd, double g_sd);
XLOPER12 *WINAPI xll_max_discharge_at_energy_U(XLOPER12 *input, XLOPER12 *input_sd, double energy, double g, double energy_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_max_discharge_at_energy_u(&s, (rm_measured){energy, energy_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_manning_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double n, double slope, double k, double depth_sd, double n_sd, double slope_sd, double k_sd);
XLOPER12 *WINAPI xll_manning_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double n, double slope, double k, double depth_sd, double n_sd, double slope_sd, double k_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_manning_discharge_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){n, n_sd}, (rm_measured){slope, slope_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_chezy_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double c, double slope, double depth_sd, double c_sd, double slope_sd);
XLOPER12 *WINAPI xll_chezy_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double c, double slope, double depth_sd, double c_sd, double slope_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_chezy_discharge_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){c, c_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_critical_slope_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double n, double k, double g, double discharge_sd, double n_sd, double k_sd, double g_sd);
XLOPER12 *WINAPI xll_critical_slope_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double n, double k, double g, double discharge_sd, double n_sd, double k_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_critical_slope_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){n, n_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_manning_roughness_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double slope, double k, double depth_sd, double discharge_sd, double slope_sd, double k_sd);
XLOPER12 *WINAPI xll_manning_roughness_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double slope, double k, double depth_sd, double discharge_sd, double slope_sd, double k_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_manning_roughness_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){slope, slope_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_chezy_coefficient_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double slope, double depth_sd, double discharge_sd, double slope_sd);
XLOPER12 *WINAPI xll_chezy_coefficient_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double slope, double depth_sd, double discharge_sd, double slope_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_chezy_coefficient_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_mean_boundary_shear_stress_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double slope, double density, double g, double depth_sd, double slope_sd, double density_sd, double g_sd);
XLOPER12 *WINAPI xll_mean_boundary_shear_stress_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double slope, double density, double g, double depth_sd, double slope_sd, double density_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_mean_boundary_shear_stress_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){slope, slope_sd}, (rm_measured){density, density_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_friction_slope_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double n, double k, double depth_sd, double discharge_sd, double n_sd, double k_sd);
XLOPER12 *WINAPI xll_friction_slope_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double n, double k, double depth_sd, double discharge_sd, double n_sd, double k_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_friction_slope_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){n, n_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_gvf_slope_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double n, double slope, double k, double g, double depth_sd, double discharge_sd, double n_sd, double slope_sd, double k_sd, double g_sd);
XLOPER12 *WINAPI xll_gvf_slope_U(XLOPER12 *input, XLOPER12 *input_sd, double depth, double discharge, double n, double slope, double k, double g, double depth_sd, double discharge_sd, double n_sd, double slope_sd, double k_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_gvf_slope_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){n, n_sd}, (rm_measured){slope, slope_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_normal_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double n, double slope, double k, double discharge_sd, double n_sd, double slope_sd, double k_sd);
XLOPER12 *WINAPI xll_normal_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double n, double slope, double k, double discharge_sd, double n_sd, double slope_sd, double k_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_normal_depth_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){n, n_sd}, (rm_measured){slope, slope_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_chezy_normal_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double c, double slope, double discharge_sd, double c_sd, double slope_sd);
XLOPER12 *WINAPI xll_chezy_normal_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double c, double slope, double discharge_sd, double c_sd, double slope_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_chezy_normal_depth_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){c, c_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_standard_step_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double n, double slope, double k, double g, double depth, double dx, double discharge_sd, double n_sd, double slope_sd, double k_sd, double g_sd, double depth_sd, double dx_sd);
XLOPER12 *WINAPI xll_standard_step_depth_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double n, double slope, double k, double g, double depth, double dx, double discharge_sd, double n_sd, double slope_sd, double k_sd, double g_sd, double depth_sd, double dx_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_section_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_section_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    rm_fluidchannel_reach_u r = {{discharge, discharge_sd}, {n, n_sd}, {slope, slope_sd}, {k, k_sd}, {g, g_sd}};
    code = rm_fluidchannel_standard_step_depth_u(&s, &r, (rm_measured){depth, depth_sd}, (rm_measured){dx, dx_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_culvert_full_flow_loss_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double k, double g, double discharge_sd, double k_sd, double g_sd);
XLOPER12 *WINAPI xll_culvert_full_flow_loss_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double k, double g, double discharge_sd, double k_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_culvert_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_culvert_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_culvert_full_flow_loss_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_culvert_full_flow_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double loss, double k, double g, double loss_sd, double k_sd, double g_sd);
XLOPER12 *WINAPI xll_culvert_full_flow_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double loss, double k, double g, double loss_sd, double k_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_culvert_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_culvert_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_culvert_full_flow_discharge_u(&s, (rm_measured){loss, loss_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_culvert_outlet_control_headwater_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double k, double g, double outlet_depth, double slope, double discharge_sd, double k_sd, double g_sd, double outlet_depth_sd, double slope_sd);
XLOPER12 *WINAPI xll_culvert_outlet_control_headwater_U(XLOPER12 *input, XLOPER12 *input_sd, double discharge, double k, double g, double outlet_depth, double slope, double discharge_sd, double k_sd, double g_sd, double outlet_depth_sd, double slope_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_culvert_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_culvert_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_culvert_outlet_control_headwater_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, (rm_measured){outlet_depth, outlet_depth_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_culvert_outlet_control_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double headwater, double k, double g, double outlet_depth, double slope, double headwater_sd, double k_sd, double g_sd, double outlet_depth_sd, double slope_sd);
XLOPER12 *WINAPI xll_culvert_outlet_control_discharge_U(XLOPER12 *input, XLOPER12 *input_sd, double headwater, double k, double g, double outlet_depth, double slope, double headwater_sd, double k_sd, double g_sd, double outlet_depth_sd, double slope_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    rm_fluidchannel_culvert_u s = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, 0};
    code = unpack_culvert_u(input, input_sd, &s);
    if (code != 0) { return finish(code, 0); }
    code = rm_fluidchannel_culvert_outlet_control_discharge_u(&s, (rm_measured){headwater, headwater_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, (rm_measured){outlet_depth, outlet_depth_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_rectangular_weir_discharge_U(double width, double head, double cd, double g, double width_sd, double head_sd, double cd_sd, double g_sd);
XLOPER12 *WINAPI xll_rectangular_weir_discharge_U(double width, double head, double cd, double g, double width_sd, double head_sd, double cd_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_rectangular_weir_discharge_u((rm_measured){width, width_sd}, (rm_measured){head, head_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_v_notch_weir_discharge_U(double angle, double head, double cd, double g, double angle_sd, double head_sd, double cd_sd, double g_sd);
XLOPER12 *WINAPI xll_v_notch_weir_discharge_U(double angle, double head, double cd, double g, double angle_sd, double head_sd, double cd_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_v_notch_weir_discharge_u((rm_measured){angle, angle_sd}, (rm_measured){head, head_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_broad_crested_weir_discharge_U(double width, double head, double cd, double g, double width_sd, double head_sd, double cd_sd, double g_sd);
XLOPER12 *WINAPI xll_broad_crested_weir_discharge_U(double width, double head, double cd, double g, double width_sd, double head_sd, double cd_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_broad_crested_weir_discharge_u((rm_measured){width, width_sd}, (rm_measured){head, head_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_rectangular_weir_head_U(double width, double discharge, double cd, double g, double width_sd, double discharge_sd, double cd_sd, double g_sd);
XLOPER12 *WINAPI xll_rectangular_weir_head_U(double width, double discharge, double cd, double g, double width_sd, double discharge_sd, double cd_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_rectangular_weir_head_u((rm_measured){width, width_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_trapezoidal_weir_discharge_U(double width, double side_slope, double head, double cd, double g, double width_sd, double side_slope_sd, double head_sd, double cd_sd, double g_sd);
XLOPER12 *WINAPI xll_trapezoidal_weir_discharge_U(double width, double side_slope, double head, double cd, double g, double width_sd, double side_slope_sd, double head_sd, double cd_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_trapezoidal_weir_discharge_u((rm_measured){width, width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){head, head_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_trapezoidal_weir_head_U(double width, double side_slope, double discharge, double cd, double g, double width_sd, double side_slope_sd, double discharge_sd, double cd_sd, double g_sd);
XLOPER12 *WINAPI xll_trapezoidal_weir_head_U(double width, double side_slope, double discharge, double cd, double g, double width_sd, double side_slope_sd, double discharge_sd, double cd_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_trapezoidal_weir_head_u((rm_measured){width, width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_v_notch_weir_head_U(double angle, double discharge, double cd, double g, double angle_sd, double discharge_sd, double cd_sd, double g_sd);
XLOPER12 *WINAPI xll_v_notch_weir_head_U(double angle, double discharge, double cd, double g, double angle_sd, double discharge_sd, double cd_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_v_notch_weir_head_u((rm_measured){angle, angle_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_parabola_area_U(double c, double depth, double c_sd, double depth_sd);
XLOPER12 *WINAPI xll_parabola_area_U(double c, double depth, double c_sd, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_parabola_area_u((rm_measured){c, c_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_parabola_wetted_perimeter_U(double c, double depth, double c_sd, double depth_sd);
XLOPER12 *WINAPI xll_parabola_wetted_perimeter_U(double c, double depth, double c_sd, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_parabola_wetted_perimeter_u((rm_measured){c, c_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_parabola_top_width_U(double c, double depth, double c_sd, double depth_sd);
XLOPER12 *WINAPI xll_parabola_top_width_U(double c, double depth, double c_sd, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_parabola_top_width_u((rm_measured){c, c_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_parabola_hydraulic_radius_U(double c, double depth, double c_sd, double depth_sd);
XLOPER12 *WINAPI xll_parabola_hydraulic_radius_U(double c, double depth, double c_sd, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_parabola_hydraulic_radius_u((rm_measured){c, c_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_compound_flow_area_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd);
XLOPER12 *WINAPI xll_compound_flow_area_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_compound_flow_area_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_compound_wetted_perimeter_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd);
XLOPER12 *WINAPI xll_compound_wetted_perimeter_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_compound_wetted_perimeter_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_compound_top_width_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd);
XLOPER12 *WINAPI xll_compound_top_width_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_compound_top_width_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_compound_hydraulic_radius_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd);
XLOPER12 *WINAPI xll_compound_hydraulic_radius_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_compound_hydraulic_radius_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_compound_conveyance_dcm_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double n_main, double n_plain, double k, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd, double n_main_sd, double n_plain_sd, double k_sd);
XLOPER12 *WINAPI xll_compound_conveyance_dcm_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double n_main, double n_plain, double k, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd, double n_main_sd, double n_plain_sd, double k_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_compound_conveyance_dcm_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, (rm_measured){n_main, n_main_sd}, (rm_measured){n_plain, n_plain_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_compound_conveyance_scm_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double n_main, double n_plain, double k, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd, double n_main_sd, double n_plain_sd, double k_sd);
XLOPER12 *WINAPI xll_compound_conveyance_scm_U(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double n_main, double n_plain, double k, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd, double n_main_sd, double n_plain_sd, double k_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_compound_conveyance_scm_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, (rm_measured){n_main, n_main_sd}, (rm_measured){n_plain, n_plain_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_shields_parameter_U(double shear_stress, double sediment_density, double water_density, double grain_diameter, double g, double shear_stress_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd);
XLOPER12 *WINAPI xll_shields_parameter_U(double shear_stress, double sediment_density, double water_density, double grain_diameter, double g, double shear_stress_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_shields_parameter_u((rm_measured){shear_stress, shear_stress_sd}, (rm_measured){sediment_density, sediment_density_sd}, (rm_measured){water_density, water_density_sd}, (rm_measured){grain_diameter, grain_diameter_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_critical_shear_stress_U(double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double critical_shields_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd);
XLOPER12 *WINAPI xll_critical_shear_stress_U(double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double critical_shields_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_critical_shear_stress_u((rm_measured){critical_shields, critical_shields_sd}, (rm_measured){sediment_density, sediment_density_sd}, (rm_measured){water_density, water_density_sd}, (rm_measured){grain_diameter, grain_diameter_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_bedload_mpm_U(double shear_stress, double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double shear_stress_sd, double critical_shields_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd);
XLOPER12 *WINAPI xll_bedload_mpm_U(double shear_stress, double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double shear_stress_sd, double critical_shields_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_bedload_mpm_u((rm_measured){shear_stress, shear_stress_sd}, (rm_measured){critical_shields, critical_shields_sd}, (rm_measured){sediment_density, sediment_density_sd}, (rm_measured){water_density, water_density_sd}, (rm_measured){grain_diameter, grain_diameter_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return finish_u(code, &out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_bedload_eb_U(double shear_stress, double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double viscosity, double shear_stress_sd, double critical_shields_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd, double viscosity_sd);
XLOPER12 *WINAPI xll_bedload_eb_U(double shear_stress, double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double viscosity, double shear_stress_sd, double critical_shields_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd, double viscosity_sd) {
    int32_t code = 0; rm_measured_out out = {0};
    code = rm_fluidchannel_bedload_eb_u((rm_measured){shear_stress, shear_stress_sd}, (rm_measured){critical_shields, critical_shields_sd}, (rm_measured){sediment_density, sediment_density_sd}, (rm_measured){water_density, water_density_sd}, (rm_measured){grain_diameter, grain_diameter_sd}, (rm_measured){g, g_sd}, (rm_measured){viscosity, viscosity_sd}, &out, NULL);
    return finish_u(code, &out);
}
