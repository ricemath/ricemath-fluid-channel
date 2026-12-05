/* Generated; do not edit. */
static int32_t call_manning_roughness(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double slope = number(a[3], i);
    const double k = number(a[4], i);
    return rm_fluidchannel_manning_roughness(&section, depth, discharge, slope, k, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_manning_roughness_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float slope = (float)number(a[3], i);
    const float k = (float)number(a[4], i);
    return rm_fluidchannel_manning_roughness_f32(&section, depth, discharge, slope, k, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_chezy_coefficient(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double slope = number(a[3], i);
    return rm_fluidchannel_chezy_coefficient(&section, depth, discharge, slope, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_chezy_coefficient_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float slope = (float)number(a[3], i);
    return rm_fluidchannel_chezy_coefficient_f32(&section, depth, discharge, slope, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_mean_boundary_shear_stress(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double slope = number(a[2], i);
    const double density = number(a[3], i);
    const double g = number(a[4], i);
    return rm_fluidchannel_mean_boundary_shear_stress(&section, depth, slope, density, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_mean_boundary_shear_stress_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float slope = (float)number(a[2], i);
    const float density = (float)number(a[3], i);
    const float g = (float)number(a[4], i);
    return rm_fluidchannel_mean_boundary_shear_stress_f32(&section, depth, slope, density, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_trapezoidal_weir_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double head = number(a[2], i);
    const double cd = number(a[3], i);
    const double g = number(a[4], i);
    return rm_fluidchannel_trapezoidal_weir_discharge(width, side_slope, head, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_trapezoidal_weir_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float head = (float)number(a[2], i);
    const float cd = (float)number(a[3], i);
    const float g = (float)number(a[4], i);
    return rm_fluidchannel_trapezoidal_weir_discharge_f32(width, side_slope, head, cd, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_trapezoidal_weir_head(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double discharge = number(a[2], i);
    const double cd = number(a[3], i);
    const double g = number(a[4], i);
    return rm_fluidchannel_trapezoidal_weir_head(width, side_slope, discharge, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_trapezoidal_weir_head_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float cd = (float)number(a[3], i);
    const float g = (float)number(a[4], i);
    return rm_fluidchannel_trapezoidal_weir_head_f32(width, side_slope, discharge, cd, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_v_notch_weir_head(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double angle = number(a[0], i);
    const double discharge = number(a[1], i);
    const double cd = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_v_notch_weir_head(angle, discharge, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_v_notch_weir_head_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float angle = (float)number(a[0], i);
    const float discharge = (float)number(a[1], i);
    const float cd = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_v_notch_weir_head_f32(angle, discharge, cd, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_manning_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double n = number(a[2], i);
    const double slope = number(a[3], i);
    const double k = number(a[4], i);
    return rm_fluidchannel_manning_discharge(&section, depth, n, slope, k, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_manning_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float n = (float)number(a[2], i);
    const float slope = (float)number(a[3], i);
    const float k = (float)number(a[4], i);
    return rm_fluidchannel_manning_discharge_f32(&section, depth, n, slope, k, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_chezy_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double c = number(a[2], i);
    const double slope = number(a[3], i);
    return rm_fluidchannel_chezy_discharge(&section, depth, c, slope, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_chezy_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float c = (float)number(a[2], i);
    const float slope = (float)number(a[3], i);
    return rm_fluidchannel_chezy_discharge_f32(&section, depth, c, slope, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_critical_slope(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double discharge = number(a[1], i);
    const double n = number(a[2], i);
    const double k = number(a[3], i);
    const double g = number(a[4], i);
    return rm_fluidchannel_critical_slope(&section, discharge, n, k, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_critical_slope_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float discharge = (float)number(a[1], i);
    const float n = (float)number(a[2], i);
    const float k = (float)number(a[3], i);
    const float g = (float)number(a[4], i);
    return rm_fluidchannel_critical_slope_f32(&section, discharge, n, k, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_normal_depth(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double discharge = number(a[1], i);
    const double n = number(a[2], i);
    const double slope = number(a[3], i);
    const double k = number(a[4], i);
    return rm_fluidchannel_normal_depth(&section, discharge, n, slope, k, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_normal_depth_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float discharge = (float)number(a[1], i);
    const float n = (float)number(a[2], i);
    const float slope = (float)number(a[3], i);
    const float k = (float)number(a[4], i);
    return rm_fluidchannel_normal_depth_f32(&section, discharge, n, slope, k, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_chezy_normal_depth(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double discharge = number(a[1], i);
    const double c = number(a[2], i);
    const double slope = number(a[3], i);
    return rm_fluidchannel_chezy_normal_depth(&section, discharge, c, slope, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_chezy_normal_depth_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float discharge = (float)number(a[1], i);
    const float c = (float)number(a[2], i);
    const float slope = (float)number(a[3], i);
    return rm_fluidchannel_chezy_normal_depth_f32(&section, discharge, c, slope, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_friction_slope(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double n = number(a[3], i);
    const double k = number(a[4], i);
    return rm_fluidchannel_friction_slope(&section, depth, discharge, n, k, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_friction_slope_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float n = (float)number(a[3], i);
    const float k = (float)number(a[4], i);
    return rm_fluidchannel_friction_slope_f32(&section, depth, discharge, n, k, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_gvf_slope(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double n = number(a[3], i);
    const double slope = number(a[4], i);
    const double k = number(a[5], i);
    const double g = number(a[6], i);
    return rm_fluidchannel_gvf_slope(&section, depth, discharge, n, slope, k, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_gvf_slope_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float n = (float)number(a[3], i);
    const float slope = (float)number(a[4], i);
    const float k = (float)number(a[5], i);
    const float g = (float)number(a[6], i);
    return rm_fluidchannel_gvf_slope_f32(&section, depth, discharge, n, slope, k, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_standard_step_depth(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const rm_fluidchannel_reach reach = {
        .discharge = field_value(a[1], "discharge", i),
        .n = field_value(a[1], "n", i),
        .slope = field_value(a[1], "slope", i),
        .k = field_value(a[1], "k", i),
        .g = field_value(a[1], "g", i),
    };
    const double depth = number(a[2], i);
    const double dx = number(a[3], i);
    return rm_fluidchannel_standard_step_depth(&section, &reach, depth, dx, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_standard_step_depth_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const rm_fluidchannel_reach_f32 reach = {
        .discharge = (float)field_value(a[1], "discharge", i),
        .n = (float)field_value(a[1], "n", i),
        .slope = (float)field_value(a[1], "slope", i),
        .k = (float)field_value(a[1], "k", i),
        .g = (float)field_value(a[1], "g", i),
    };
    const float depth = (float)number(a[2], i);
    const float dx = (float)number(a[3], i);
    return rm_fluidchannel_standard_step_depth_f32(&section, &reach, depth, dx, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_direct_step_length(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const rm_fluidchannel_reach reach = {
        .discharge = field_value(a[1], "discharge", i),
        .n = field_value(a[1], "n", i),
        .slope = field_value(a[1], "slope", i),
        .k = field_value(a[1], "k", i),
        .g = field_value(a[1], "g", i),
    };
    const double depth_start = number(a[2], i);
    const double depth_end = number(a[3], i);
    const uint32_t steps = (uint32_t)integer(number(a[4], i), 0, UINT32_MAX);
    return rm_fluidchannel_direct_step_length(&section, &reach, depth_start, depth_end, steps, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_direct_step_length_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const rm_fluidchannel_reach_f32 reach = {
        .discharge = (float)field_value(a[1], "discharge", i),
        .n = (float)field_value(a[1], "n", i),
        .slope = (float)field_value(a[1], "slope", i),
        .k = (float)field_value(a[1], "k", i),
        .g = (float)field_value(a[1], "g", i),
    };
    const float depth_start = (float)number(a[2], i);
    const float depth_end = (float)number(a[3], i);
    const uint32_t steps = (uint32_t)integer(number(a[4], i), 0, UINT32_MAX);
    return rm_fluidchannel_direct_step_length_f32(&section, &reach, depth_start, depth_end, steps, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_culvert_full_flow_loss(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_culvert culvert = {
        .diameter = field_value(a[0], "diameter", i),
        .span = field_value(a[0], "span", i),
        .rise = field_value(a[0], "rise", i),
        .length = field_value(a[0], "length", i),
        .n = field_value(a[0], "n", i),
        .entrance_loss = field_value(a[0], "entrance_loss", i),
        .barrel = (int32_t)integer(field_value(a[0], "barrel", i), INT32_MIN, INT32_MAX),
    };
    const double discharge = number(a[1], i);
    const double k = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_culvert_full_flow_loss(&culvert, discharge, k, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_culvert_full_flow_loss_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_culvert_f32 culvert = {
        .diameter = (float)field_value(a[0], "diameter", i),
        .span = (float)field_value(a[0], "span", i),
        .rise = (float)field_value(a[0], "rise", i),
        .length = (float)field_value(a[0], "length", i),
        .n = (float)field_value(a[0], "n", i),
        .entrance_loss = (float)field_value(a[0], "entrance_loss", i),
        .barrel = (int32_t)integer(field_value(a[0], "barrel", i), INT32_MIN, INT32_MAX),
    };
    const float discharge = (float)number(a[1], i);
    const float k = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_culvert_full_flow_loss_f32(&culvert, discharge, k, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_culvert_outlet_control_headwater(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_culvert culvert = {
        .diameter = field_value(a[0], "diameter", i),
        .span = field_value(a[0], "span", i),
        .rise = field_value(a[0], "rise", i),
        .length = field_value(a[0], "length", i),
        .n = field_value(a[0], "n", i),
        .entrance_loss = field_value(a[0], "entrance_loss", i),
        .barrel = (int32_t)integer(field_value(a[0], "barrel", i), INT32_MIN, INT32_MAX),
    };
    const double discharge = number(a[1], i);
    const double k = number(a[2], i);
    const double g = number(a[3], i);
    const double outlet_depth = number(a[4], i);
    const double slope = number(a[5], i);
    return rm_fluidchannel_culvert_outlet_control_headwater(&culvert, discharge, k, g, outlet_depth, slope, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_culvert_outlet_control_headwater_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_culvert_f32 culvert = {
        .diameter = (float)field_value(a[0], "diameter", i),
        .span = (float)field_value(a[0], "span", i),
        .rise = (float)field_value(a[0], "rise", i),
        .length = (float)field_value(a[0], "length", i),
        .n = (float)field_value(a[0], "n", i),
        .entrance_loss = (float)field_value(a[0], "entrance_loss", i),
        .barrel = (int32_t)integer(field_value(a[0], "barrel", i), INT32_MIN, INT32_MAX),
    };
    const float discharge = (float)number(a[1], i);
    const float k = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    const float outlet_depth = (float)number(a[4], i);
    const float slope = (float)number(a[5], i);
    return rm_fluidchannel_culvert_outlet_control_headwater_f32(&culvert, discharge, k, g, outlet_depth, slope, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_flow_area(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    return rm_fluidchannel_flow_area(&section, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_flow_area_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    return rm_fluidchannel_flow_area_f32(&section, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_wetted_perimeter(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    return rm_fluidchannel_wetted_perimeter(&section, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_wetted_perimeter_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    return rm_fluidchannel_wetted_perimeter_f32(&section, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_top_width(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    return rm_fluidchannel_top_width(&section, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_top_width_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    return rm_fluidchannel_top_width_f32(&section, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_hydraulic_radius(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    return rm_fluidchannel_hydraulic_radius(&section, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_hydraulic_radius_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    return rm_fluidchannel_hydraulic_radius_f32(&section, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_centroid_depth(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    return rm_fluidchannel_centroid_depth(&section, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_centroid_depth_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    return rm_fluidchannel_centroid_depth_f32(&section, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_froude_number(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_froude_number(&section, depth, discharge, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_froude_number_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_froude_number_f32(&section, depth, discharge, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_critical_depth(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double discharge = number(a[1], i);
    const double g = number(a[2], i);
    return rm_fluidchannel_critical_depth(&section, discharge, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_critical_depth_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float discharge = (float)number(a[1], i);
    const float g = (float)number(a[2], i);
    return rm_fluidchannel_critical_depth_f32(&section, discharge, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_specific_energy(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_specific_energy(&section, depth, discharge, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_specific_energy_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_specific_energy_f32(&section, depth, discharge, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_alternate_depth(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_alternate_depth(&section, depth, discharge, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_alternate_depth_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_alternate_depth_f32(&section, depth, discharge, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_specific_force(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_specific_force(&section, depth, discharge, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_specific_force_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_specific_force_f32(&section, depth, discharge, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_sequent_depth(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_sequent_depth(&section, depth, discharge, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_sequent_depth_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_sequent_depth_f32(&section, depth, discharge, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_jump_head_loss(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_jump_head_loss(&section, depth, discharge, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_jump_head_loss_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_jump_head_loss_f32(&section, depth, discharge, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_rectangular_weir_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double width = number(a[0], i);
    const double head = number(a[1], i);
    const double cd = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_rectangular_weir_discharge(width, head, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_rectangular_weir_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float width = (float)number(a[0], i);
    const float head = (float)number(a[1], i);
    const float cd = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_rectangular_weir_discharge_f32(width, head, cd, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_v_notch_weir_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double angle = number(a[0], i);
    const double head = number(a[1], i);
    const double cd = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_v_notch_weir_discharge(angle, head, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_v_notch_weir_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float angle = (float)number(a[0], i);
    const float head = (float)number(a[1], i);
    const float cd = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_v_notch_weir_discharge_f32(angle, head, cd, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_broad_crested_weir_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double width = number(a[0], i);
    const double head = number(a[1], i);
    const double cd = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_broad_crested_weir_discharge(width, head, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_broad_crested_weir_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float width = (float)number(a[0], i);
    const float head = (float)number(a[1], i);
    const float cd = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_broad_crested_weir_discharge_f32(width, head, cd, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_rectangular_weir_head(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double width = number(a[0], i);
    const double discharge = number(a[1], i);
    const double cd = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_rectangular_weir_head(width, discharge, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_rectangular_weir_head_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float width = (float)number(a[0], i);
    const float discharge = (float)number(a[1], i);
    const float cd = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_rectangular_weir_head_f32(width, discharge, cd, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_profile_class(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double n = number(a[3], i);
    const double slope = number(a[4], i);
    const double k = number(a[5], i);
    const double g = number(a[6], i);
    return rm_fluidchannel_profile_class(&section, depth, discharge, n, slope, k, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_profile_class_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float n = (float)number(a[3], i);
    const float slope = (float)number(a[4], i);
    const float k = (float)number(a[5], i);
    const float g = (float)number(a[6], i);
    return rm_fluidchannel_profile_class_f32(&section, depth, discharge, n, slope, k, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_manning_roughness(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double slope = number(a[3], i);
    const double k = number(a[4], i);
    return rm_fluidchannel_manning_roughness(&section, depth, discharge, slope, k, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_manning_roughness_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float slope = (float)number(a[3], i);
    const float k = (float)number(a[4], i);
    return rm_fluidchannel_manning_roughness_f32(&section, depth, discharge, slope, k, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_chezy_coefficient(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double discharge = number(a[2], i);
    const double slope = number(a[3], i);
    return rm_fluidchannel_chezy_coefficient(&section, depth, discharge, slope, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_chezy_coefficient_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float slope = (float)number(a[3], i);
    return rm_fluidchannel_chezy_coefficient_f32(&section, depth, discharge, slope, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_mean_boundary_shear_stress(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double slope = number(a[2], i);
    const double density = number(a[3], i);
    const double g = number(a[4], i);
    return rm_fluidchannel_mean_boundary_shear_stress(&section, depth, slope, density, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_mean_boundary_shear_stress_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float slope = (float)number(a[2], i);
    const float density = (float)number(a[3], i);
    const float g = (float)number(a[4], i);
    return rm_fluidchannel_mean_boundary_shear_stress_f32(&section, depth, slope, density, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_trapezoidal_weir_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double head = number(a[2], i);
    const double cd = number(a[3], i);
    const double g = number(a[4], i);
    return rm_fluidchannel_trapezoidal_weir_discharge(width, side_slope, head, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_trapezoidal_weir_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float head = (float)number(a[2], i);
    const float cd = (float)number(a[3], i);
    const float g = (float)number(a[4], i);
    return rm_fluidchannel_trapezoidal_weir_discharge_f32(width, side_slope, head, cd, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_trapezoidal_weir_head(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double discharge = number(a[2], i);
    const double cd = number(a[3], i);
    const double g = number(a[4], i);
    return rm_fluidchannel_trapezoidal_weir_head(width, side_slope, discharge, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_trapezoidal_weir_head_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float discharge = (float)number(a[2], i);
    const float cd = (float)number(a[3], i);
    const float g = (float)number(a[4], i);
    return rm_fluidchannel_trapezoidal_weir_head_f32(width, side_slope, discharge, cd, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_v_notch_weir_head(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double angle = number(a[0], i);
    const double discharge = number(a[1], i);
    const double cd = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_v_notch_weir_head(angle, discharge, cd, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_v_notch_weir_head_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float angle = (float)number(a[0], i);
    const float discharge = (float)number(a[1], i);
    const float cd = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_v_notch_weir_head_f32(angle, discharge, cd, g, &((float *)mxGetData(out))[i], detail);
}
static const Entry entries[] = {
    {"manning_roughness", 5, call_manning_roughness, call_manning_roughness_f32},
    {"chezy_coefficient", 4, call_chezy_coefficient, call_chezy_coefficient_f32},
    {"mean_boundary_shear_stress", 5, call_mean_boundary_shear_stress, call_mean_boundary_shear_stress_f32},
    {"trapezoidal_weir_discharge", 5, call_trapezoidal_weir_discharge, call_trapezoidal_weir_discharge_f32},
    {"trapezoidal_weir_head", 5, call_trapezoidal_weir_head, call_trapezoidal_weir_head_f32},
    {"v_notch_weir_head", 4, call_v_notch_weir_head, call_v_notch_weir_head_f32},
    {"manning_discharge", 5, call_manning_discharge, call_manning_discharge_f32},
    {"chezy_discharge", 4, call_chezy_discharge, call_chezy_discharge_f32},
    {"critical_slope", 5, call_critical_slope, call_critical_slope_f32},
    {"normal_depth", 5, call_normal_depth, call_normal_depth_f32},
    {"chezy_normal_depth", 4, call_chezy_normal_depth, call_chezy_normal_depth_f32},
    {"friction_slope", 5, call_friction_slope, call_friction_slope_f32},
    {"gvf_slope", 7, call_gvf_slope, call_gvf_slope_f32},
    {"standard_step_depth", 4, call_standard_step_depth, call_standard_step_depth_f32},
    {"direct_step_length", 5, call_direct_step_length, call_direct_step_length_f32},
    {"culvert_full_flow_loss", 4, call_culvert_full_flow_loss, call_culvert_full_flow_loss_f32},
    {"culvert_outlet_control_headwater", 6, call_culvert_outlet_control_headwater, call_culvert_outlet_control_headwater_f32},
    {"flow_area", 2, call_flow_area, call_flow_area_f32},
    {"wetted_perimeter", 2, call_wetted_perimeter, call_wetted_perimeter_f32},
    {"top_width", 2, call_top_width, call_top_width_f32},
    {"hydraulic_radius", 2, call_hydraulic_radius, call_hydraulic_radius_f32},
    {"centroid_depth", 2, call_centroid_depth, call_centroid_depth_f32},
    {"froude_number", 4, call_froude_number, call_froude_number_f32},
    {"critical_depth", 3, call_critical_depth, call_critical_depth_f32},
    {"specific_energy", 4, call_specific_energy, call_specific_energy_f32},
    {"alternate_depth", 4, call_alternate_depth, call_alternate_depth_f32},
    {"specific_force", 4, call_specific_force, call_specific_force_f32},
    {"sequent_depth", 4, call_sequent_depth, call_sequent_depth_f32},
    {"jump_head_loss", 4, call_jump_head_loss, call_jump_head_loss_f32},
    {"rectangular_weir_discharge", 4, call_rectangular_weir_discharge, call_rectangular_weir_discharge_f32},
    {"v_notch_weir_discharge", 4, call_v_notch_weir_discharge, call_v_notch_weir_discharge_f32},
    {"broad_crested_weir_discharge", 4, call_broad_crested_weir_discharge, call_broad_crested_weir_discharge_f32},
    {"rectangular_weir_head", 4, call_rectangular_weir_head, call_rectangular_weir_head_f32},
    {"profile_class", 7, call_profile_class, call_profile_class_f32},
    {"manning_roughness", 5, call_manning_roughness, call_manning_roughness_f32},
    {"chezy_coefficient", 4, call_chezy_coefficient, call_chezy_coefficient_f32},
    {"mean_boundary_shear_stress", 5, call_mean_boundary_shear_stress, call_mean_boundary_shear_stress_f32},
    {"trapezoidal_weir_discharge", 5, call_trapezoidal_weir_discharge, call_trapezoidal_weir_discharge_f32},
    {"trapezoidal_weir_head", 5, call_trapezoidal_weir_head, call_trapezoidal_weir_head_f32},
    {"v_notch_weir_head", 4, call_v_notch_weir_head, call_v_notch_weir_head_f32},
};
