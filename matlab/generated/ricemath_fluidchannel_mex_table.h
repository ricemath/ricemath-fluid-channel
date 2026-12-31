/* Generated; do not edit. */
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
static int32_t call_culvert_full_flow_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_culvert culvert = {
        .diameter = field_value(a[0], "diameter", i),
        .span = field_value(a[0], "span", i),
        .rise = field_value(a[0], "rise", i),
        .length = field_value(a[0], "length", i),
        .n = field_value(a[0], "n", i),
        .entrance_loss = field_value(a[0], "entrance_loss", i),
        .barrel = (int32_t)integer(field_value(a[0], "barrel", i), INT32_MIN, INT32_MAX),
    };
    const double loss = number(a[1], i);
    const double k = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_culvert_full_flow_discharge(&culvert, loss, k, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_culvert_full_flow_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_culvert_f32 culvert = {
        .diameter = (float)field_value(a[0], "diameter", i),
        .span = (float)field_value(a[0], "span", i),
        .rise = (float)field_value(a[0], "rise", i),
        .length = (float)field_value(a[0], "length", i),
        .n = (float)field_value(a[0], "n", i),
        .entrance_loss = (float)field_value(a[0], "entrance_loss", i),
        .barrel = (int32_t)integer(field_value(a[0], "barrel", i), INT32_MIN, INT32_MAX),
    };
    const float loss = (float)number(a[1], i);
    const float k = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_culvert_full_flow_discharge_f32(&culvert, loss, k, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_culvert_outlet_control_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_culvert culvert = {
        .diameter = field_value(a[0], "diameter", i),
        .span = field_value(a[0], "span", i),
        .rise = field_value(a[0], "rise", i),
        .length = field_value(a[0], "length", i),
        .n = field_value(a[0], "n", i),
        .entrance_loss = field_value(a[0], "entrance_loss", i),
        .barrel = (int32_t)integer(field_value(a[0], "barrel", i), INT32_MIN, INT32_MAX),
    };
    const double headwater = number(a[1], i);
    const double k = number(a[2], i);
    const double g = number(a[3], i);
    const double outlet_depth = number(a[4], i);
    const double slope = number(a[5], i);
    return rm_fluidchannel_culvert_outlet_control_discharge(&culvert, headwater, k, g, outlet_depth, slope, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_culvert_outlet_control_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_culvert_f32 culvert = {
        .diameter = (float)field_value(a[0], "diameter", i),
        .span = (float)field_value(a[0], "span", i),
        .rise = (float)field_value(a[0], "rise", i),
        .length = (float)field_value(a[0], "length", i),
        .n = (float)field_value(a[0], "n", i),
        .entrance_loss = (float)field_value(a[0], "entrance_loss", i),
        .barrel = (int32_t)integer(field_value(a[0], "barrel", i), INT32_MIN, INT32_MAX),
    };
    const float headwater = (float)number(a[1], i);
    const float k = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    const float outlet_depth = (float)number(a[4], i);
    const float slope = (float)number(a[5], i);
    return rm_fluidchannel_culvert_outlet_control_discharge_f32(&culvert, headwater, k, g, outlet_depth, slope, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_minimum_specific_energy(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double discharge = number(a[1], i);
    const double g = number(a[2], i);
    return rm_fluidchannel_minimum_specific_energy(&section, discharge, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_minimum_specific_energy_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float discharge = (float)number(a[1], i);
    const float g = (float)number(a[2], i);
    return rm_fluidchannel_minimum_specific_energy_f32(&section, discharge, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_energy_discharge(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double depth = number(a[1], i);
    const double energy = number(a[2], i);
    const double g = number(a[3], i);
    return rm_fluidchannel_energy_discharge(&section, depth, energy, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_energy_discharge_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float depth = (float)number(a[1], i);
    const float energy = (float)number(a[2], i);
    const float g = (float)number(a[3], i);
    return rm_fluidchannel_energy_discharge_f32(&section, depth, energy, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_max_discharge_at_energy(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section section = {
        .width = field_value(a[0], "width", i),
        .bottom_width = field_value(a[0], "bottom_width", i),
        .side_slope = field_value(a[0], "side_slope", i),
        .diameter = field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const double energy = number(a[1], i);
    const double g = number(a[2], i);
    return rm_fluidchannel_max_discharge_at_energy(&section, energy, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_max_discharge_at_energy_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const rm_fluidchannel_section_f32 section = {
        .width = (float)field_value(a[0], "width", i),
        .bottom_width = (float)field_value(a[0], "bottom_width", i),
        .side_slope = (float)field_value(a[0], "side_slope", i),
        .diameter = (float)field_value(a[0], "diameter", i),
        .kind = (int32_t)integer(field_value(a[0], "kind", i), INT32_MIN, INT32_MAX),
    };
    const float energy = (float)number(a[1], i);
    const float g = (float)number(a[2], i);
    return rm_fluidchannel_max_discharge_at_energy_f32(&section, energy, g, &((float *)mxGetData(out))[i], detail);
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
static int32_t call_parabola_area(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double c = number(a[0], i);
    const double depth = number(a[1], i);
    return rm_fluidchannel_parabola_area(c, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_parabola_area_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float c = (float)number(a[0], i);
    const float depth = (float)number(a[1], i);
    return rm_fluidchannel_parabola_area_f32(c, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_parabola_wetted_perimeter(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double c = number(a[0], i);
    const double depth = number(a[1], i);
    return rm_fluidchannel_parabola_wetted_perimeter(c, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_parabola_wetted_perimeter_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float c = (float)number(a[0], i);
    const float depth = (float)number(a[1], i);
    return rm_fluidchannel_parabola_wetted_perimeter_f32(c, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_parabola_top_width(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double c = number(a[0], i);
    const double depth = number(a[1], i);
    return rm_fluidchannel_parabola_top_width(c, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_parabola_top_width_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float c = (float)number(a[0], i);
    const float depth = (float)number(a[1], i);
    return rm_fluidchannel_parabola_top_width_f32(c, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_parabola_hydraulic_radius(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double c = number(a[0], i);
    const double depth = number(a[1], i);
    return rm_fluidchannel_parabola_hydraulic_radius(c, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_parabola_hydraulic_radius_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float c = (float)number(a[0], i);
    const float depth = (float)number(a[1], i);
    return rm_fluidchannel_parabola_hydraulic_radius_f32(c, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_compound_flow_area(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double bank_height = number(a[2], i);
    const double left_width = number(a[3], i);
    const double right_width = number(a[4], i);
    const double depth = number(a[5], i);
    return rm_fluidchannel_compound_flow_area(bottom_width, side_slope, bank_height, left_width, right_width, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_compound_flow_area_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float bottom_width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float bank_height = (float)number(a[2], i);
    const float left_width = (float)number(a[3], i);
    const float right_width = (float)number(a[4], i);
    const float depth = (float)number(a[5], i);
    return rm_fluidchannel_compound_flow_area_f32(bottom_width, side_slope, bank_height, left_width, right_width, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_compound_wetted_perimeter(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double bank_height = number(a[2], i);
    const double left_width = number(a[3], i);
    const double right_width = number(a[4], i);
    const double depth = number(a[5], i);
    return rm_fluidchannel_compound_wetted_perimeter(bottom_width, side_slope, bank_height, left_width, right_width, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_compound_wetted_perimeter_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float bottom_width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float bank_height = (float)number(a[2], i);
    const float left_width = (float)number(a[3], i);
    const float right_width = (float)number(a[4], i);
    const float depth = (float)number(a[5], i);
    return rm_fluidchannel_compound_wetted_perimeter_f32(bottom_width, side_slope, bank_height, left_width, right_width, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_compound_top_width(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double bank_height = number(a[2], i);
    const double left_width = number(a[3], i);
    const double right_width = number(a[4], i);
    const double depth = number(a[5], i);
    return rm_fluidchannel_compound_top_width(bottom_width, side_slope, bank_height, left_width, right_width, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_compound_top_width_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float bottom_width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float bank_height = (float)number(a[2], i);
    const float left_width = (float)number(a[3], i);
    const float right_width = (float)number(a[4], i);
    const float depth = (float)number(a[5], i);
    return rm_fluidchannel_compound_top_width_f32(bottom_width, side_slope, bank_height, left_width, right_width, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_compound_hydraulic_radius(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double bank_height = number(a[2], i);
    const double left_width = number(a[3], i);
    const double right_width = number(a[4], i);
    const double depth = number(a[5], i);
    return rm_fluidchannel_compound_hydraulic_radius(bottom_width, side_slope, bank_height, left_width, right_width, depth, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_compound_hydraulic_radius_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float bottom_width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float bank_height = (float)number(a[2], i);
    const float left_width = (float)number(a[3], i);
    const float right_width = (float)number(a[4], i);
    const float depth = (float)number(a[5], i);
    return rm_fluidchannel_compound_hydraulic_radius_f32(bottom_width, side_slope, bank_height, left_width, right_width, depth, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_compound_conveyance_dcm(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double bank_height = number(a[2], i);
    const double left_width = number(a[3], i);
    const double right_width = number(a[4], i);
    const double depth = number(a[5], i);
    const double n_main = number(a[6], i);
    const double n_plain = number(a[7], i);
    const double k = number(a[8], i);
    return rm_fluidchannel_compound_conveyance_dcm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_compound_conveyance_dcm_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float bottom_width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float bank_height = (float)number(a[2], i);
    const float left_width = (float)number(a[3], i);
    const float right_width = (float)number(a[4], i);
    const float depth = (float)number(a[5], i);
    const float n_main = (float)number(a[6], i);
    const float n_plain = (float)number(a[7], i);
    const float k = (float)number(a[8], i);
    return rm_fluidchannel_compound_conveyance_dcm_f32(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_compound_conveyance_scm(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = number(a[0], i);
    const double side_slope = number(a[1], i);
    const double bank_height = number(a[2], i);
    const double left_width = number(a[3], i);
    const double right_width = number(a[4], i);
    const double depth = number(a[5], i);
    const double n_main = number(a[6], i);
    const double n_plain = number(a[7], i);
    const double k = number(a[8], i);
    return rm_fluidchannel_compound_conveyance_scm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_compound_conveyance_scm_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float bottom_width = (float)number(a[0], i);
    const float side_slope = (float)number(a[1], i);
    const float bank_height = (float)number(a[2], i);
    const float left_width = (float)number(a[3], i);
    const float right_width = (float)number(a[4], i);
    const float depth = (float)number(a[5], i);
    const float n_main = (float)number(a[6], i);
    const float n_plain = (float)number(a[7], i);
    const float k = (float)number(a[8], i);
    return rm_fluidchannel_compound_conveyance_scm_f32(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_shields_parameter(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double shear_stress = number(a[0], i);
    const double sediment_density = number(a[1], i);
    const double water_density = number(a[2], i);
    const double grain_diameter = number(a[3], i);
    const double g = number(a[4], i);
    return rm_fluidchannel_shields_parameter(shear_stress, sediment_density, water_density, grain_diameter, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_shields_parameter_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float shear_stress = (float)number(a[0], i);
    const float sediment_density = (float)number(a[1], i);
    const float water_density = (float)number(a[2], i);
    const float grain_diameter = (float)number(a[3], i);
    const float g = (float)number(a[4], i);
    return rm_fluidchannel_shields_parameter_f32(shear_stress, sediment_density, water_density, grain_diameter, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_critical_shear_stress(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double critical_shields = number(a[0], i);
    const double sediment_density = number(a[1], i);
    const double water_density = number(a[2], i);
    const double grain_diameter = number(a[3], i);
    const double g = number(a[4], i);
    return rm_fluidchannel_critical_shear_stress(critical_shields, sediment_density, water_density, grain_diameter, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_critical_shear_stress_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float critical_shields = (float)number(a[0], i);
    const float sediment_density = (float)number(a[1], i);
    const float water_density = (float)number(a[2], i);
    const float grain_diameter = (float)number(a[3], i);
    const float g = (float)number(a[4], i);
    return rm_fluidchannel_critical_shear_stress_f32(critical_shields, sediment_density, water_density, grain_diameter, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_bedload_mpm(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double shear_stress = number(a[0], i);
    const double critical_shields = number(a[1], i);
    const double sediment_density = number(a[2], i);
    const double water_density = number(a[3], i);
    const double grain_diameter = number(a[4], i);
    const double g = number(a[5], i);
    return rm_fluidchannel_bedload_mpm(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_bedload_mpm_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float shear_stress = (float)number(a[0], i);
    const float critical_shields = (float)number(a[1], i);
    const float sediment_density = (float)number(a[2], i);
    const float water_density = (float)number(a[3], i);
    const float grain_diameter = (float)number(a[4], i);
    const float g = (float)number(a[5], i);
    return rm_fluidchannel_bedload_mpm_f32(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, &((float *)mxGetData(out))[i], detail);
}
static int32_t call_bedload_eb(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const double shear_stress = number(a[0], i);
    const double critical_shields = number(a[1], i);
    const double sediment_density = number(a[2], i);
    const double water_density = number(a[3], i);
    const double grain_diameter = number(a[4], i);
    const double g = number(a[5], i);
    const double viscosity = number(a[6], i);
    return rm_fluidchannel_bedload_eb(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity, &((double *)mxGetData(out))[i], detail);
}
static int32_t call_bedload_eb_f32(const mxArray **a, mwIndex i, const mxArray *out, rm_fluidchannel_error_detail *detail) {
    const float shear_stress = (float)number(a[0], i);
    const float critical_shields = (float)number(a[1], i);
    const float sediment_density = (float)number(a[2], i);
    const float water_density = (float)number(a[3], i);
    const float grain_diameter = (float)number(a[4], i);
    const float g = (float)number(a[5], i);
    const float viscosity = (float)number(a[6], i);
    return rm_fluidchannel_bedload_eb_f32(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity, &((float *)mxGetData(out))[i], detail);
}
static const Entry entries[] = {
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
    {"culvert_full_flow_discharge", 4, call_culvert_full_flow_discharge, call_culvert_full_flow_discharge_f32},
    {"culvert_outlet_control_discharge", 6, call_culvert_outlet_control_discharge, call_culvert_outlet_control_discharge_f32},
    {"minimum_specific_energy", 3, call_minimum_specific_energy, call_minimum_specific_energy_f32},
    {"energy_discharge", 4, call_energy_discharge, call_energy_discharge_f32},
    {"max_discharge_at_energy", 3, call_max_discharge_at_energy, call_max_discharge_at_energy_f32},
    {"manning_roughness", 5, call_manning_roughness, call_manning_roughness_f32},
    {"chezy_coefficient", 4, call_chezy_coefficient, call_chezy_coefficient_f32},
    {"mean_boundary_shear_stress", 5, call_mean_boundary_shear_stress, call_mean_boundary_shear_stress_f32},
    {"trapezoidal_weir_discharge", 5, call_trapezoidal_weir_discharge, call_trapezoidal_weir_discharge_f32},
    {"trapezoidal_weir_head", 5, call_trapezoidal_weir_head, call_trapezoidal_weir_head_f32},
    {"v_notch_weir_head", 4, call_v_notch_weir_head, call_v_notch_weir_head_f32},
};
static const Entry expansion_entries[] = {
    {"parabola_area", 2, call_parabola_area, call_parabola_area_f32},
    {"parabola_wetted_perimeter", 2, call_parabola_wetted_perimeter, call_parabola_wetted_perimeter_f32},
    {"parabola_top_width", 2, call_parabola_top_width, call_parabola_top_width_f32},
    {"parabola_hydraulic_radius", 2, call_parabola_hydraulic_radius, call_parabola_hydraulic_radius_f32},
    {"compound_flow_area", 6, call_compound_flow_area, call_compound_flow_area_f32},
    {"compound_wetted_perimeter", 6, call_compound_wetted_perimeter, call_compound_wetted_perimeter_f32},
    {"compound_top_width", 6, call_compound_top_width, call_compound_top_width_f32},
    {"compound_hydraulic_radius", 6, call_compound_hydraulic_radius, call_compound_hydraulic_radius_f32},
    {"compound_conveyance_dcm", 9, call_compound_conveyance_dcm, call_compound_conveyance_dcm_f32},
    {"compound_conveyance_scm", 9, call_compound_conveyance_scm, call_compound_conveyance_scm_f32},
    {"shields_parameter", 5, call_shields_parameter, call_shields_parameter_f32},
    {"critical_shear_stress", 5, call_critical_shear_stress, call_critical_shear_stress_f32},
    {"bedload_mpm", 6, call_bedload_mpm, call_bedload_mpm_f32},
    {"bedload_eb", 7, call_bedload_eb, call_bedload_eb_f32},
};
static int32_t mcall_flow_area(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    r->count = 3;
    return rm_fluidchannel_flow_area_propagate(&section, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_wetted_perimeter(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    r->count = 3;
    return rm_fluidchannel_wetted_perimeter_propagate(&section, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_top_width(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    r->count = 3;
    return rm_fluidchannel_top_width_propagate(&section, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_hydraulic_radius(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    r->count = 3;
    return rm_fluidchannel_hydraulic_radius_propagate(&section, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_centroid_depth(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    r->count = 3;
    return rm_fluidchannel_centroid_depth_propagate(&section, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_specific_energy(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double g = scalar_slot(a[3], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_specific_energy_propagate(&section, depth, discharge, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_specific_force(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double g = scalar_slot(a[3], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_specific_force_propagate(&section, depth, discharge, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_sequent_depth(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double g = scalar_slot(a[3], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_sequent_depth_propagate(&section, depth, discharge, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_froude_number(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double g = scalar_slot(a[3], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_froude_number_propagate(&section, depth, discharge, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_energy_discharge(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double energy = scalar_slot(a[2], r, 3, "energy");
    const double g = scalar_slot(a[3], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_energy_discharge_propagate(&section, depth, energy, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_alternate_depth(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double g = scalar_slot(a[3], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_alternate_depth_propagate(&section, depth, discharge, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_jump_head_loss(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double g = scalar_slot(a[3], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_jump_head_loss_propagate(&section, depth, discharge, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_critical_depth(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double discharge = scalar_slot(a[1], r, 2, "discharge");
    const double g = scalar_slot(a[2], r, 3, "g");
    r->count = 4;
    return rm_fluidchannel_critical_depth_propagate(&section, discharge, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_minimum_specific_energy(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double discharge = scalar_slot(a[1], r, 2, "discharge");
    const double g = scalar_slot(a[2], r, 3, "g");
    r->count = 4;
    return rm_fluidchannel_minimum_specific_energy_propagate(&section, discharge, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_max_discharge_at_energy(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double energy = scalar_slot(a[1], r, 2, "energy");
    const double g = scalar_slot(a[2], r, 3, "g");
    r->count = 4;
    return rm_fluidchannel_max_discharge_at_energy_propagate(&section, energy, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_manning_discharge(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double n = scalar_slot(a[2], r, 3, "n");
    const double slope = scalar_slot(a[3], r, 4, "slope");
    const double k = scalar_slot(a[4], r, 5, "k");
    r->count = 6;
    return rm_fluidchannel_manning_discharge_propagate(&section, depth, n, slope, k, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_chezy_discharge(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double c = scalar_slot(a[2], r, 3, "c");
    const double slope = scalar_slot(a[3], r, 4, "slope");
    r->count = 5;
    return rm_fluidchannel_chezy_discharge_propagate(&section, depth, c, slope, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_critical_slope(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double discharge = scalar_slot(a[1], r, 2, "discharge");
    const double n = scalar_slot(a[2], r, 3, "n");
    const double k = scalar_slot(a[3], r, 4, "k");
    const double g = scalar_slot(a[4], r, 5, "g");
    r->count = 6;
    return rm_fluidchannel_critical_slope_propagate(&section, discharge, n, k, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_manning_roughness(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double slope = scalar_slot(a[3], r, 4, "slope");
    const double k = scalar_slot(a[4], r, 5, "k");
    r->count = 6;
    return rm_fluidchannel_manning_roughness_propagate(&section, depth, discharge, slope, k, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_chezy_coefficient(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double slope = scalar_slot(a[3], r, 4, "slope");
    r->count = 5;
    return rm_fluidchannel_chezy_coefficient_propagate(&section, depth, discharge, slope, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_mean_boundary_shear_stress(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double slope = scalar_slot(a[2], r, 3, "slope");
    const double density = scalar_slot(a[3], r, 4, "density");
    const double g = scalar_slot(a[4], r, 5, "g");
    r->count = 6;
    return rm_fluidchannel_mean_boundary_shear_stress_propagate(&section, depth, slope, density, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_friction_slope(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double n = scalar_slot(a[3], r, 4, "n");
    const double k = scalar_slot(a[4], r, 5, "k");
    r->count = 6;
    return rm_fluidchannel_friction_slope_propagate(&section, depth, discharge, n, k, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_gvf_slope(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double depth = scalar_slot(a[1], r, 2, "depth");
    const double discharge = scalar_slot(a[2], r, 3, "discharge");
    const double n = scalar_slot(a[3], r, 4, "n");
    const double slope = scalar_slot(a[4], r, 5, "slope");
    const double k = scalar_slot(a[5], r, 6, "k");
    const double g = scalar_slot(a[6], r, 7, "g");
    r->count = 8;
    return rm_fluidchannel_gvf_slope_propagate(&section, depth, discharge, n, slope, k, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_normal_depth(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double discharge = scalar_slot(a[1], r, 2, "discharge");
    const double n = scalar_slot(a[2], r, 3, "n");
    const double slope = scalar_slot(a[3], r, 4, "slope");
    const double k = scalar_slot(a[4], r, 5, "k");
    r->count = 6;
    return rm_fluidchannel_normal_depth_propagate(&section, discharge, n, slope, k, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_chezy_normal_depth(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    const double discharge = scalar_slot(a[1], r, 2, "discharge");
    const double c = scalar_slot(a[2], r, 3, "c");
    const double slope = scalar_slot(a[3], r, 4, "slope");
    r->count = 5;
    return rm_fluidchannel_chezy_normal_depth_propagate(&section, discharge, c, slope, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_standard_step_depth(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    section_slots(a[0], &section, r);
    rm_fluidchannel_reach reach = {0};
    reach_slots(a[1], &reach, r, 2);
    const double depth = scalar_slot(a[2], r, 7, "depth");
    const double dx = scalar_slot(a[3], r, 8, "dx");
    r->count = 9;
    return rm_fluidchannel_standard_step_depth_propagate(&section, &reach, depth, dx, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_culvert_full_flow_loss(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_culvert culvert = {0};
    culvert_slots(a[0], &culvert, r);
    const double discharge = scalar_slot(a[1], r, 5, "discharge");
    const double k = scalar_slot(a[2], r, 6, "k");
    const double g = scalar_slot(a[3], r, 7, "g");
    r->count = 8;
    return rm_fluidchannel_culvert_full_flow_loss_propagate(&culvert, discharge, k, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_culvert_full_flow_discharge(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_culvert culvert = {0};
    culvert_slots(a[0], &culvert, r);
    const double loss = scalar_slot(a[1], r, 5, "loss");
    const double k = scalar_slot(a[2], r, 6, "k");
    const double g = scalar_slot(a[3], r, 7, "g");
    r->count = 8;
    return rm_fluidchannel_culvert_full_flow_discharge_propagate(&culvert, loss, k, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_culvert_outlet_control_headwater(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_culvert culvert = {0};
    culvert_slots(a[0], &culvert, r);
    const double discharge = scalar_slot(a[1], r, 5, "discharge");
    const double k = scalar_slot(a[2], r, 6, "k");
    const double g = scalar_slot(a[3], r, 7, "g");
    const double outlet_depth = scalar_slot(a[4], r, 8, "outlet_depth");
    const double slope = scalar_slot(a[5], r, 9, "slope");
    r->count = 10;
    return rm_fluidchannel_culvert_outlet_control_headwater_propagate(&culvert, discharge, k, g, outlet_depth, slope, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_culvert_outlet_control_discharge(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_culvert culvert = {0};
    culvert_slots(a[0], &culvert, r);
    const double headwater = scalar_slot(a[1], r, 5, "headwater");
    const double k = scalar_slot(a[2], r, 6, "k");
    const double g = scalar_slot(a[3], r, 7, "g");
    const double outlet_depth = scalar_slot(a[4], r, 8, "outlet_depth");
    const double slope = scalar_slot(a[5], r, 9, "slope");
    r->count = 10;
    return rm_fluidchannel_culvert_outlet_control_discharge_propagate(&culvert, headwater, k, g, outlet_depth, slope, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_rectangular_weir_discharge(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double width = scalar_slot(a[0], r, 0, "width");
    const double head = scalar_slot(a[1], r, 1, "head");
    const double cd = scalar_slot(a[2], r, 2, "cd");
    const double g = scalar_slot(a[3], r, 3, "g");
    r->count = 4;
    return rm_fluidchannel_rectangular_weir_discharge_propagate(width, head, cd, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_v_notch_weir_discharge(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double angle = scalar_slot(a[0], r, 0, "angle");
    const double head = scalar_slot(a[1], r, 1, "head");
    const double cd = scalar_slot(a[2], r, 2, "cd");
    const double g = scalar_slot(a[3], r, 3, "g");
    r->count = 4;
    return rm_fluidchannel_v_notch_weir_discharge_propagate(angle, head, cd, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_broad_crested_weir_discharge(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double width = scalar_slot(a[0], r, 0, "width");
    const double head = scalar_slot(a[1], r, 1, "head");
    const double cd = scalar_slot(a[2], r, 2, "cd");
    const double g = scalar_slot(a[3], r, 3, "g");
    r->count = 4;
    return rm_fluidchannel_broad_crested_weir_discharge_propagate(width, head, cd, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_rectangular_weir_head(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double width = scalar_slot(a[0], r, 0, "width");
    const double discharge = scalar_slot(a[1], r, 1, "discharge");
    const double cd = scalar_slot(a[2], r, 2, "cd");
    const double g = scalar_slot(a[3], r, 3, "g");
    r->count = 4;
    return rm_fluidchannel_rectangular_weir_head_propagate(width, discharge, cd, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_trapezoidal_weir_discharge(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double width = scalar_slot(a[0], r, 0, "width");
    const double side_slope = scalar_slot(a[1], r, 1, "side_slope");
    const double head = scalar_slot(a[2], r, 2, "head");
    const double cd = scalar_slot(a[3], r, 3, "cd");
    const double g = scalar_slot(a[4], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_trapezoidal_weir_discharge_propagate(width, side_slope, head, cd, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_trapezoidal_weir_head(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double width = scalar_slot(a[0], r, 0, "width");
    const double side_slope = scalar_slot(a[1], r, 1, "side_slope");
    const double discharge = scalar_slot(a[2], r, 2, "discharge");
    const double cd = scalar_slot(a[3], r, 3, "cd");
    const double g = scalar_slot(a[4], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_trapezoidal_weir_head_propagate(width, side_slope, discharge, cd, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_v_notch_weir_head(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double angle = scalar_slot(a[0], r, 0, "angle");
    const double discharge = scalar_slot(a[1], r, 1, "discharge");
    const double cd = scalar_slot(a[2], r, 2, "cd");
    const double g = scalar_slot(a[3], r, 3, "g");
    r->count = 4;
    return rm_fluidchannel_v_notch_weir_head_propagate(angle, discharge, cd, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_parabola_area(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double c = scalar_slot(a[0], r, 0, "c");
    const double depth = scalar_slot(a[1], r, 1, "depth");
    r->count = 2;
    return rm_fluidchannel_parabola_area_propagate(c, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_parabola_wetted_perimeter(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double c = scalar_slot(a[0], r, 0, "c");
    const double depth = scalar_slot(a[1], r, 1, "depth");
    r->count = 2;
    return rm_fluidchannel_parabola_wetted_perimeter_propagate(c, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_parabola_top_width(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double c = scalar_slot(a[0], r, 0, "c");
    const double depth = scalar_slot(a[1], r, 1, "depth");
    r->count = 2;
    return rm_fluidchannel_parabola_top_width_propagate(c, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_parabola_hydraulic_radius(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double c = scalar_slot(a[0], r, 0, "c");
    const double depth = scalar_slot(a[1], r, 1, "depth");
    r->count = 2;
    return rm_fluidchannel_parabola_hydraulic_radius_propagate(c, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_compound_flow_area(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = scalar_slot(a[0], r, 0, "bottom_width");
    const double side_slope = scalar_slot(a[1], r, 1, "side_slope");
    const double bank_height = scalar_slot(a[2], r, 2, "bank_height");
    const double left_width = scalar_slot(a[3], r, 3, "left_width");
    const double right_width = scalar_slot(a[4], r, 4, "right_width");
    const double depth = scalar_slot(a[5], r, 5, "depth");
    r->count = 6;
    return rm_fluidchannel_compound_flow_area_propagate(bottom_width, side_slope, bank_height, left_width, right_width, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_compound_wetted_perimeter(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = scalar_slot(a[0], r, 0, "bottom_width");
    const double side_slope = scalar_slot(a[1], r, 1, "side_slope");
    const double bank_height = scalar_slot(a[2], r, 2, "bank_height");
    const double left_width = scalar_slot(a[3], r, 3, "left_width");
    const double right_width = scalar_slot(a[4], r, 4, "right_width");
    const double depth = scalar_slot(a[5], r, 5, "depth");
    r->count = 6;
    return rm_fluidchannel_compound_wetted_perimeter_propagate(bottom_width, side_slope, bank_height, left_width, right_width, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_compound_top_width(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = scalar_slot(a[0], r, 0, "bottom_width");
    const double side_slope = scalar_slot(a[1], r, 1, "side_slope");
    const double bank_height = scalar_slot(a[2], r, 2, "bank_height");
    const double left_width = scalar_slot(a[3], r, 3, "left_width");
    const double right_width = scalar_slot(a[4], r, 4, "right_width");
    const double depth = scalar_slot(a[5], r, 5, "depth");
    r->count = 6;
    return rm_fluidchannel_compound_top_width_propagate(bottom_width, side_slope, bank_height, left_width, right_width, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_compound_hydraulic_radius(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = scalar_slot(a[0], r, 0, "bottom_width");
    const double side_slope = scalar_slot(a[1], r, 1, "side_slope");
    const double bank_height = scalar_slot(a[2], r, 2, "bank_height");
    const double left_width = scalar_slot(a[3], r, 3, "left_width");
    const double right_width = scalar_slot(a[4], r, 4, "right_width");
    const double depth = scalar_slot(a[5], r, 5, "depth");
    r->count = 6;
    return rm_fluidchannel_compound_hydraulic_radius_propagate(bottom_width, side_slope, bank_height, left_width, right_width, depth, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_compound_conveyance_dcm(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = scalar_slot(a[0], r, 0, "bottom_width");
    const double side_slope = scalar_slot(a[1], r, 1, "side_slope");
    const double bank_height = scalar_slot(a[2], r, 2, "bank_height");
    const double left_width = scalar_slot(a[3], r, 3, "left_width");
    const double right_width = scalar_slot(a[4], r, 4, "right_width");
    const double depth = scalar_slot(a[5], r, 5, "depth");
    const double n_main = scalar_slot(a[6], r, 6, "n_main");
    const double n_plain = scalar_slot(a[7], r, 7, "n_plain");
    const double k = scalar_slot(a[8], r, 8, "k");
    r->count = 9;
    return rm_fluidchannel_compound_conveyance_dcm_propagate(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_compound_conveyance_scm(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double bottom_width = scalar_slot(a[0], r, 0, "bottom_width");
    const double side_slope = scalar_slot(a[1], r, 1, "side_slope");
    const double bank_height = scalar_slot(a[2], r, 2, "bank_height");
    const double left_width = scalar_slot(a[3], r, 3, "left_width");
    const double right_width = scalar_slot(a[4], r, 4, "right_width");
    const double depth = scalar_slot(a[5], r, 5, "depth");
    const double n_main = scalar_slot(a[6], r, 6, "n_main");
    const double n_plain = scalar_slot(a[7], r, 7, "n_plain");
    const double k = scalar_slot(a[8], r, 8, "k");
    r->count = 9;
    return rm_fluidchannel_compound_conveyance_scm_propagate(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_shields_parameter(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double shear_stress = scalar_slot(a[0], r, 0, "shear_stress");
    const double sediment_density = scalar_slot(a[1], r, 1, "sediment_density");
    const double water_density = scalar_slot(a[2], r, 2, "water_density");
    const double grain_diameter = scalar_slot(a[3], r, 3, "grain_diameter");
    const double g = scalar_slot(a[4], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_shields_parameter_propagate(shear_stress, sediment_density, water_density, grain_diameter, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_critical_shear_stress(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double critical_shields = scalar_slot(a[0], r, 0, "critical_shields");
    const double sediment_density = scalar_slot(a[1], r, 1, "sediment_density");
    const double water_density = scalar_slot(a[2], r, 2, "water_density");
    const double grain_diameter = scalar_slot(a[3], r, 3, "grain_diameter");
    const double g = scalar_slot(a[4], r, 4, "g");
    r->count = 5;
    return rm_fluidchannel_critical_shear_stress_propagate(critical_shields, sediment_density, water_density, grain_diameter, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_bedload_mpm(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double shear_stress = scalar_slot(a[0], r, 0, "shear_stress");
    const double critical_shields = scalar_slot(a[1], r, 1, "critical_shields");
    const double sediment_density = scalar_slot(a[2], r, 2, "sediment_density");
    const double water_density = scalar_slot(a[3], r, 3, "water_density");
    const double grain_diameter = scalar_slot(a[4], r, 4, "grain_diameter");
    const double g = scalar_slot(a[5], r, 5, "g");
    r->count = 6;
    return rm_fluidchannel_bedload_mpm_propagate(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static int32_t mcall_bedload_eb(const mxArray **a, Record *r, rm_fluidchannel_error_detail *detail) {
    const double shear_stress = scalar_slot(a[0], r, 0, "shear_stress");
    const double critical_shields = scalar_slot(a[1], r, 1, "critical_shields");
    const double sediment_density = scalar_slot(a[2], r, 2, "sediment_density");
    const double water_density = scalar_slot(a[3], r, 3, "water_density");
    const double grain_diameter = scalar_slot(a[4], r, 4, "grain_diameter");
    const double g = scalar_slot(a[5], r, 5, "g");
    const double viscosity = scalar_slot(a[6], r, 6, "viscosity");
    r->count = 7;
    return rm_fluidchannel_bedload_eb_propagate(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity, r->sd, NULL, &r->value, &r->std_dev, &r->note, r->grad, detail);
}
static const MeasuredEntry measured_entries[] = {
    {"flow_area", mcall_flow_area},
    {"wetted_perimeter", mcall_wetted_perimeter},
    {"top_width", mcall_top_width},
    {"hydraulic_radius", mcall_hydraulic_radius},
    {"centroid_depth", mcall_centroid_depth},
    {"specific_energy", mcall_specific_energy},
    {"specific_force", mcall_specific_force},
    {"sequent_depth", mcall_sequent_depth},
    {"froude_number", mcall_froude_number},
    {"energy_discharge", mcall_energy_discharge},
    {"alternate_depth", mcall_alternate_depth},
    {"jump_head_loss", mcall_jump_head_loss},
    {"critical_depth", mcall_critical_depth},
    {"minimum_specific_energy", mcall_minimum_specific_energy},
    {"max_discharge_at_energy", mcall_max_discharge_at_energy},
    {"manning_discharge", mcall_manning_discharge},
    {"chezy_discharge", mcall_chezy_discharge},
    {"critical_slope", mcall_critical_slope},
    {"manning_roughness", mcall_manning_roughness},
    {"chezy_coefficient", mcall_chezy_coefficient},
    {"mean_boundary_shear_stress", mcall_mean_boundary_shear_stress},
    {"friction_slope", mcall_friction_slope},
    {"gvf_slope", mcall_gvf_slope},
    {"normal_depth", mcall_normal_depth},
    {"chezy_normal_depth", mcall_chezy_normal_depth},
    {"standard_step_depth", mcall_standard_step_depth},
    {"culvert_full_flow_loss", mcall_culvert_full_flow_loss},
    {"culvert_full_flow_discharge", mcall_culvert_full_flow_discharge},
    {"culvert_outlet_control_headwater", mcall_culvert_outlet_control_headwater},
    {"culvert_outlet_control_discharge", mcall_culvert_outlet_control_discharge},
    {"rectangular_weir_discharge", mcall_rectangular_weir_discharge},
    {"v_notch_weir_discharge", mcall_v_notch_weir_discharge},
    {"broad_crested_weir_discharge", mcall_broad_crested_weir_discharge},
    {"rectangular_weir_head", mcall_rectangular_weir_head},
    {"trapezoidal_weir_discharge", mcall_trapezoidal_weir_discharge},
    {"trapezoidal_weir_head", mcall_trapezoidal_weir_head},
    {"v_notch_weir_head", mcall_v_notch_weir_head},
    {"parabola_area", mcall_parabola_area},
    {"parabola_wetted_perimeter", mcall_parabola_wetted_perimeter},
    {"parabola_top_width", mcall_parabola_top_width},
    {"parabola_hydraulic_radius", mcall_parabola_hydraulic_radius},
    {"compound_flow_area", mcall_compound_flow_area},
    {"compound_wetted_perimeter", mcall_compound_wetted_perimeter},
    {"compound_top_width", mcall_compound_top_width},
    {"compound_hydraulic_radius", mcall_compound_hydraulic_radius},
    {"compound_conveyance_dcm", mcall_compound_conveyance_dcm},
    {"compound_conveyance_scm", mcall_compound_conveyance_scm},
    {"shields_parameter", mcall_shields_parameter},
    {"critical_shear_stress", mcall_critical_shear_stress},
    {"bedload_mpm", mcall_bedload_mpm},
    {"bedload_eb", mcall_bedload_eb},
};
static MeasuredCall find_measured(const char *command) {
    for (size_t j = 0; j < sizeof(measured_entries) / sizeof(measured_entries[0]); ++j) {
        if (strcmp(command, measured_entries[j].name) == 0) {
            return measured_entries[j].call;
        }
    }
    return NULL;
}
