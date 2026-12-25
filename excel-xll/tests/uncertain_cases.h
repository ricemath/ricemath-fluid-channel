/* Written by tools/gen_xll_uncertain.py: do not edit. Each case: UDF against the C call. */
static int ucase_flow_area(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_flow_area_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_flow_area_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_flow_area_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("flow_area", bad, status, &out, call(&range[0], &range[1], depth, depth_sd));
}
static int ucase_wetted_perimeter(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_wetted_perimeter_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_wetted_perimeter_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_wetted_perimeter_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("wetted_perimeter", bad, status, &out, call(&range[0], &range[1], depth, depth_sd));
}
static int ucase_top_width(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_top_width_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_top_width_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_top_width_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("top_width", bad, status, &out, call(&range[0], &range[1], depth, depth_sd));
}
static int ucase_hydraulic_radius(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_hydraulic_radius_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_hydraulic_radius_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_hydraulic_radius_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("hydraulic_radius", bad, status, &out, call(&range[0], &range[1], depth, depth_sd));
}
static int ucase_centroid_depth(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_centroid_depth_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_centroid_depth_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_centroid_depth_u(&s, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("centroid_depth", bad, status, &out, call(&range[0], &range[1], depth, depth_sd));
}
static int ucase_specific_energy(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_specific_energy_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_specific_energy_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_specific_energy_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("specific_energy", bad, status, &out, call(&range[0], &range[1], depth, discharge, g, depth_sd, discharge_sd, g_sd));
}
static int ucase_specific_force(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_specific_force_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_specific_force_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_specific_force_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("specific_force", bad, status, &out, call(&range[0], &range[1], depth, discharge, g, depth_sd, discharge_sd, g_sd));
}
static int ucase_sequent_depth(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_sequent_depth_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_sequent_depth_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_sequent_depth_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("sequent_depth", bad, status, &out, call(&range[0], &range[1], depth, discharge, g, depth_sd, discharge_sd, g_sd));
}
static int ucase_froude_number(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_froude_number_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_froude_number_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_froude_number_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("froude_number", bad, status, &out, call(&range[0], &range[1], depth, discharge, g, depth_sd, discharge_sd, g_sd));
}
static int ucase_energy_discharge(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double energy, double g, double depth_sd, double energy_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_energy_discharge_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_energy_discharge_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double energy = 1.5; double energy_sd = 0.015;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_energy_discharge_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){energy, energy_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("energy_discharge", bad, status, &out, call(&range[0], &range[1], depth, energy, g, depth_sd, energy_sd, g_sd));
}
static int ucase_alternate_depth(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_alternate_depth_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_alternate_depth_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_alternate_depth_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("alternate_depth", bad, status, &out, call(&range[0], &range[1], depth, discharge, g, depth_sd, discharge_sd, g_sd));
}
static int ucase_jump_head_loss(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double g, double depth_sd, double discharge_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_jump_head_loss_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_jump_head_loss_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_jump_head_loss_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("jump_head_loss", bad, status, &out, call(&range[0], &range[1], depth, discharge, g, depth_sd, discharge_sd, g_sd));
}
static int ucase_critical_depth(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double discharge, double g, double discharge_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_critical_depth_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_critical_depth_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double discharge = 2.0; double discharge_sd = 0.02;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_critical_depth_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("critical_depth", bad, status, &out, call(&range[0], &range[1], discharge, g, discharge_sd, g_sd));
}
static int ucase_minimum_specific_energy(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double discharge, double g, double discharge_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_minimum_specific_energy_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_minimum_specific_energy_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double discharge = 2.0; double discharge_sd = 0.02;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_minimum_specific_energy_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("minimum_specific_energy", bad, status, &out, call(&range[0], &range[1], discharge, g, discharge_sd, g_sd));
}
static int ucase_max_discharge_at_energy(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double energy, double g, double energy_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_max_discharge_at_energy_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_max_discharge_at_energy_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double energy = 1.5; double energy_sd = 0.015;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_max_discharge_at_energy_u(&s, (rm_measured){energy, energy_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("max_discharge_at_energy", bad, status, &out, call(&range[0], &range[1], energy, g, energy_sd, g_sd));
}
static int ucase_manning_discharge(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double n, double slope, double k, double depth_sd, double n_sd, double slope_sd, double k_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_manning_discharge_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_manning_discharge_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double n = 0.013; double n_sd = 0.00013;
    double slope = 0.002; double slope_sd = 2e-05;
    double k = 1.0; double k_sd = 0.01;
    if (bad != 0) { k_sd = -1.0; }
    int32_t status = rm_fluidchannel_manning_discharge_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){n, n_sd}, (rm_measured){slope, slope_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return ucase_check("manning_discharge", bad, status, &out, call(&range[0], &range[1], depth, n, slope, k, depth_sd, n_sd, slope_sd, k_sd));
}
static int ucase_chezy_discharge(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double c, double slope, double depth_sd, double c_sd, double slope_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_chezy_discharge_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_chezy_discharge_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double c = 30.0; double c_sd = 0.3;
    double slope = 0.002; double slope_sd = 2e-05;
    if (bad != 0) { slope_sd = -1.0; }
    int32_t status = rm_fluidchannel_chezy_discharge_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){c, c_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return ucase_check("chezy_discharge", bad, status, &out, call(&range[0], &range[1], depth, c, slope, depth_sd, c_sd, slope_sd));
}
static int ucase_critical_slope(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double discharge, double n, double k, double g, double discharge_sd, double n_sd, double k_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_critical_slope_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_critical_slope_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double discharge = 2.0; double discharge_sd = 0.02;
    double n = 0.013; double n_sd = 0.00013;
    double k = 1.0; double k_sd = 0.01;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_critical_slope_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){n, n_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("critical_slope", bad, status, &out, call(&range[0], &range[1], discharge, n, k, g, discharge_sd, n_sd, k_sd, g_sd));
}
static int ucase_manning_roughness(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double slope, double k, double depth_sd, double discharge_sd, double slope_sd, double k_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_manning_roughness_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_manning_roughness_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double slope = 0.002; double slope_sd = 2e-05;
    double k = 1.0; double k_sd = 0.01;
    if (bad != 0) { k_sd = -1.0; }
    int32_t status = rm_fluidchannel_manning_roughness_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){slope, slope_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return ucase_check("manning_roughness", bad, status, &out, call(&range[0], &range[1], depth, discharge, slope, k, depth_sd, discharge_sd, slope_sd, k_sd));
}
static int ucase_chezy_coefficient(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double slope, double depth_sd, double discharge_sd, double slope_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_chezy_coefficient_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_chezy_coefficient_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double slope = 0.002; double slope_sd = 2e-05;
    if (bad != 0) { slope_sd = -1.0; }
    int32_t status = rm_fluidchannel_chezy_coefficient_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return ucase_check("chezy_coefficient", bad, status, &out, call(&range[0], &range[1], depth, discharge, slope, depth_sd, discharge_sd, slope_sd));
}
static int ucase_mean_boundary_shear_stress(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double slope, double density, double g, double depth_sd, double slope_sd, double density_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_mean_boundary_shear_stress_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_mean_boundary_shear_stress_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double slope = 0.002; double slope_sd = 2e-05;
    double density = 1000.0; double density_sd = 10.0;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_mean_boundary_shear_stress_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){slope, slope_sd}, (rm_measured){density, density_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("mean_boundary_shear_stress", bad, status, &out, call(&range[0], &range[1], depth, slope, density, g, depth_sd, slope_sd, density_sd, g_sd));
}
static int ucase_friction_slope(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double n, double k, double depth_sd, double discharge_sd, double n_sd, double k_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_friction_slope_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_friction_slope_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double n = 0.013; double n_sd = 0.00013;
    double k = 1.0; double k_sd = 0.01;
    if (bad != 0) { k_sd = -1.0; }
    int32_t status = rm_fluidchannel_friction_slope_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){n, n_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return ucase_check("friction_slope", bad, status, &out, call(&range[0], &range[1], depth, discharge, n, k, depth_sd, discharge_sd, n_sd, k_sd));
}
static int ucase_gvf_slope(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double depth, double discharge, double n, double slope, double k, double g, double depth_sd, double discharge_sd, double n_sd, double slope_sd, double k_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_gvf_slope_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_gvf_slope_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double depth = 0.3; double depth_sd = 0.003;
    double discharge = 2.0; double discharge_sd = 0.02;
    double n = 0.013; double n_sd = 0.00013;
    double slope = 0.002; double slope_sd = 2e-05;
    double k = 1.0; double k_sd = 0.01;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_gvf_slope_u(&s, (rm_measured){depth, depth_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){n, n_sd}, (rm_measured){slope, slope_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("gvf_slope", bad, status, &out, call(&range[0], &range[1], depth, discharge, n, slope, k, g, depth_sd, discharge_sd, n_sd, slope_sd, k_sd, g_sd));
}
static int ucase_normal_depth(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double discharge, double n, double slope, double k, double discharge_sd, double n_sd, double slope_sd, double k_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_normal_depth_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_normal_depth_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double discharge = 2.0; double discharge_sd = 0.02;
    double n = 0.013; double n_sd = 0.00013;
    double slope = 0.002; double slope_sd = 2e-05;
    double k = 1.0; double k_sd = 0.01;
    if (bad != 0) { k_sd = -1.0; }
    int32_t status = rm_fluidchannel_normal_depth_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){n, n_sd}, (rm_measured){slope, slope_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return ucase_check("normal_depth", bad, status, &out, call(&range[0], &range[1], discharge, n, slope, k, discharge_sd, n_sd, slope_sd, k_sd));
}
static int ucase_chezy_normal_depth(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double discharge, double c, double slope, double discharge_sd, double c_sd, double slope_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_chezy_normal_depth_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_chezy_normal_depth_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    double discharge = 2.0; double discharge_sd = 0.02;
    double c = 30.0; double c_sd = 0.3;
    double slope = 0.002; double slope_sd = 2e-05;
    if (bad != 0) { slope_sd = -1.0; }
    int32_t status = rm_fluidchannel_chezy_normal_depth_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){c, c_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return ucase_check("chezy_normal_depth", bad, status, &out, call(&range[0], &range[1], discharge, c, slope, discharge_sd, c_sd, slope_sd));
}
static int ucase_standard_step_depth(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double discharge, double n, double slope, double k, double g, double depth, double dx, double discharge_sd, double n_sd, double slope_sd, double k_sd, double g_sd, double depth_sd, double dx_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_standard_step_depth_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_standard_step_depth_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[5] = {3.0, 0.0, 0.0, 0.0, 0.0};
    static const double deviations[5] = {0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 5); make_range(&range[1], cells[1], deviations, 5);
    rm_fluidchannel_section_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, (int32_t)fields[4]};
    rm_fluidchannel_reach_u r = {{2.0, 0.02}, {0.013, 0.00013}, {0.002, 2e-05}, {1.0, 0.01}, {9.81, 0.0981}};
    double discharge = 2.0; double discharge_sd = 0.02;
    double n = 0.013; double n_sd = 0.00013;
    double slope = 0.002; double slope_sd = 2e-05;
    double k = 1.0; double k_sd = 0.01;
    double g = 9.81; double g_sd = 0.0981;
    double depth = 0.3; double depth_sd = 0.003;
    double dx = 5.0; double dx_sd = 0.05;
    if (bad != 0) { dx_sd = -1.0; }
    int32_t status = rm_fluidchannel_standard_step_depth_u(&s, &r, (rm_measured){depth, depth_sd}, (rm_measured){dx, dx_sd}, &out, NULL);
    return ucase_check("standard_step_depth", bad, status, &out, call(&range[0], &range[1], discharge, n, slope, k, g, depth, dx, discharge_sd, n_sd, slope_sd, k_sd, g_sd, depth_sd, dx_sd));
}
static int ucase_culvert_full_flow_loss(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double discharge, double k, double g, double discharge_sd, double k_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_culvert_full_flow_loss_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_culvert_full_flow_loss_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[7] = {1.2, 0.0, 0.0, 30.0, 0.013, 0.5, 0.0};
    static const double deviations[7] = {0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 7); make_range(&range[1], cells[1], deviations, 7);
    rm_fluidchannel_culvert_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, {fields[4], deviations[4]}, {fields[5], deviations[5]}, (int32_t)fields[6]};
    double discharge = 2.0; double discharge_sd = 0.02;
    double k = 1.0; double k_sd = 0.01;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_culvert_full_flow_loss_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("culvert_full_flow_loss", bad, status, &out, call(&range[0], &range[1], discharge, k, g, discharge_sd, k_sd, g_sd));
}
static int ucase_culvert_full_flow_discharge(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double loss, double k, double g, double loss_sd, double k_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_culvert_full_flow_discharge_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_culvert_full_flow_discharge_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[7] = {1.2, 0.0, 0.0, 30.0, 0.013, 0.5, 0.0};
    static const double deviations[7] = {0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 7); make_range(&range[1], cells[1], deviations, 7);
    rm_fluidchannel_culvert_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, {fields[4], deviations[4]}, {fields[5], deviations[5]}, (int32_t)fields[6]};
    double loss = 0.5; double loss_sd = 0.005;
    double k = 1.0; double k_sd = 0.01;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_culvert_full_flow_discharge_u(&s, (rm_measured){loss, loss_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("culvert_full_flow_discharge", bad, status, &out, call(&range[0], &range[1], loss, k, g, loss_sd, k_sd, g_sd));
}
static int ucase_culvert_outlet_control_headwater(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double discharge, double k, double g, double outlet_depth, double slope, double discharge_sd, double k_sd, double g_sd, double outlet_depth_sd, double slope_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_culvert_outlet_control_headwater_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_culvert_outlet_control_headwater_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[7] = {1.2, 0.0, 0.0, 30.0, 0.013, 0.5, 0.0};
    static const double deviations[7] = {0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 7); make_range(&range[1], cells[1], deviations, 7);
    rm_fluidchannel_culvert_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, {fields[4], deviations[4]}, {fields[5], deviations[5]}, (int32_t)fields[6]};
    double discharge = 2.0; double discharge_sd = 0.02;
    double k = 1.0; double k_sd = 0.01;
    double g = 9.81; double g_sd = 0.0981;
    double outlet_depth = 0.3; double outlet_depth_sd = 0.003;
    double slope = 0.002; double slope_sd = 2e-05;
    if (bad != 0) { slope_sd = -1.0; }
    int32_t status = rm_fluidchannel_culvert_outlet_control_headwater_u(&s, (rm_measured){discharge, discharge_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, (rm_measured){outlet_depth, outlet_depth_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return ucase_check("culvert_outlet_control_headwater", bad, status, &out, call(&range[0], &range[1], discharge, k, g, outlet_depth, slope, discharge_sd, k_sd, g_sd, outlet_depth_sd, slope_sd));
}
static int ucase_culvert_outlet_control_discharge(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *, double headwater, double k, double g, double outlet_depth, double slope, double headwater_sd, double k_sd, double g_sd, double outlet_depth_sd, double slope_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_culvert_outlet_control_discharge_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_culvert_outlet_control_discharge_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    static const double fields[7] = {1.2, 0.0, 0.0, 30.0, 0.013, 0.5, 0.0};
    static const double deviations[7] = {0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01};
    make_range(&range[0], cells[0], fields, 7); make_range(&range[1], cells[1], deviations, 7);
    rm_fluidchannel_culvert_u s = {{fields[0], deviations[0]}, {fields[1], deviations[1]}, {fields[2], deviations[2]}, {fields[3], deviations[3]}, {fields[4], deviations[4]}, {fields[5], deviations[5]}, (int32_t)fields[6]};
    double headwater = 2.0; double headwater_sd = 0.02;
    double k = 1.0; double k_sd = 0.01;
    double g = 9.81; double g_sd = 0.0981;
    double outlet_depth = 0.3; double outlet_depth_sd = 0.003;
    double slope = 0.002; double slope_sd = 2e-05;
    if (bad != 0) { slope_sd = -1.0; }
    int32_t status = rm_fluidchannel_culvert_outlet_control_discharge_u(&s, (rm_measured){headwater, headwater_sd}, (rm_measured){k, k_sd}, (rm_measured){g, g_sd}, (rm_measured){outlet_depth, outlet_depth_sd}, (rm_measured){slope, slope_sd}, &out, NULL);
    return ucase_check("culvert_outlet_control_discharge", bad, status, &out, call(&range[0], &range[1], headwater, k, g, outlet_depth, slope, headwater_sd, k_sd, g_sd, outlet_depth_sd, slope_sd));
}
static int ucase_rectangular_weir_discharge(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double width, double head, double cd, double g, double width_sd, double head_sd, double cd_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_rectangular_weir_discharge_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_rectangular_weir_discharge_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double width = 3.0; double width_sd = 0.03;
    double head = 0.4; double head_sd = 0.004;
    double cd = 0.6; double cd_sd = 0.006;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_rectangular_weir_discharge_u((rm_measured){width, width_sd}, (rm_measured){head, head_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("rectangular_weir_discharge", bad, status, &out, call(width, head, cd, g, width_sd, head_sd, cd_sd, g_sd));
}
static int ucase_v_notch_weir_discharge(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double angle, double head, double cd, double g, double angle_sd, double head_sd, double cd_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_v_notch_weir_discharge_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_v_notch_weir_discharge_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double angle = 1.5; double angle_sd = 0.015;
    double head = 0.4; double head_sd = 0.004;
    double cd = 0.6; double cd_sd = 0.006;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_v_notch_weir_discharge_u((rm_measured){angle, angle_sd}, (rm_measured){head, head_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("v_notch_weir_discharge", bad, status, &out, call(angle, head, cd, g, angle_sd, head_sd, cd_sd, g_sd));
}
static int ucase_broad_crested_weir_discharge(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double width, double head, double cd, double g, double width_sd, double head_sd, double cd_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_broad_crested_weir_discharge_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_broad_crested_weir_discharge_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double width = 3.0; double width_sd = 0.03;
    double head = 0.4; double head_sd = 0.004;
    double cd = 0.6; double cd_sd = 0.006;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_broad_crested_weir_discharge_u((rm_measured){width, width_sd}, (rm_measured){head, head_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("broad_crested_weir_discharge", bad, status, &out, call(width, head, cd, g, width_sd, head_sd, cd_sd, g_sd));
}
static int ucase_rectangular_weir_head(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double width, double discharge, double cd, double g, double width_sd, double discharge_sd, double cd_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_rectangular_weir_head_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_rectangular_weir_head_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double width = 3.0; double width_sd = 0.03;
    double discharge = 2.0; double discharge_sd = 0.02;
    double cd = 0.6; double cd_sd = 0.006;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_rectangular_weir_head_u((rm_measured){width, width_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("rectangular_weir_head", bad, status, &out, call(width, discharge, cd, g, width_sd, discharge_sd, cd_sd, g_sd));
}
static int ucase_trapezoidal_weir_discharge(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double width, double side_slope, double head, double cd, double g, double width_sd, double side_slope_sd, double head_sd, double cd_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_trapezoidal_weir_discharge_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_trapezoidal_weir_discharge_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double width = 3.0; double width_sd = 0.03;
    double side_slope = 1.0; double side_slope_sd = 0.01;
    double head = 0.4; double head_sd = 0.004;
    double cd = 0.6; double cd_sd = 0.006;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_trapezoidal_weir_discharge_u((rm_measured){width, width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){head, head_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("trapezoidal_weir_discharge", bad, status, &out, call(width, side_slope, head, cd, g, width_sd, side_slope_sd, head_sd, cd_sd, g_sd));
}
static int ucase_trapezoidal_weir_head(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double width, double side_slope, double discharge, double cd, double g, double width_sd, double side_slope_sd, double discharge_sd, double cd_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_trapezoidal_weir_head_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_trapezoidal_weir_head_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double width = 3.0; double width_sd = 0.03;
    double side_slope = 1.0; double side_slope_sd = 0.01;
    double discharge = 2.0; double discharge_sd = 0.02;
    double cd = 0.6; double cd_sd = 0.006;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_trapezoidal_weir_head_u((rm_measured){width, width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("trapezoidal_weir_head", bad, status, &out, call(width, side_slope, discharge, cd, g, width_sd, side_slope_sd, discharge_sd, cd_sd, g_sd));
}
static int ucase_v_notch_weir_head(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double angle, double discharge, double cd, double g, double angle_sd, double discharge_sd, double cd_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_v_notch_weir_head_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_v_notch_weir_head_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double angle = 1.5; double angle_sd = 0.015;
    double discharge = 2.0; double discharge_sd = 0.02;
    double cd = 0.6; double cd_sd = 0.006;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_v_notch_weir_head_u((rm_measured){angle, angle_sd}, (rm_measured){discharge, discharge_sd}, (rm_measured){cd, cd_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("v_notch_weir_head", bad, status, &out, call(angle, discharge, cd, g, angle_sd, discharge_sd, cd_sd, g_sd));
}
static int ucase_parabola_area(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double c, double depth, double c_sd, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_parabola_area_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_parabola_area_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double c = 30.0; double c_sd = 0.3;
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_parabola_area_u((rm_measured){c, c_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("parabola_area", bad, status, &out, call(c, depth, c_sd, depth_sd));
}
static int ucase_parabola_wetted_perimeter(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double c, double depth, double c_sd, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_parabola_wetted_perimeter_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_parabola_wetted_perimeter_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double c = 30.0; double c_sd = 0.3;
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_parabola_wetted_perimeter_u((rm_measured){c, c_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("parabola_wetted_perimeter", bad, status, &out, call(c, depth, c_sd, depth_sd));
}
static int ucase_parabola_top_width(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double c, double depth, double c_sd, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_parabola_top_width_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_parabola_top_width_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double c = 30.0; double c_sd = 0.3;
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_parabola_top_width_u((rm_measured){c, c_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("parabola_top_width", bad, status, &out, call(c, depth, c_sd, depth_sd));
}
static int ucase_parabola_hydraulic_radius(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double c, double depth, double c_sd, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_parabola_hydraulic_radius_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_parabola_hydraulic_radius_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double c = 30.0; double c_sd = 0.3;
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_parabola_hydraulic_radius_u((rm_measured){c, c_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("parabola_hydraulic_radius", bad, status, &out, call(c, depth, c_sd, depth_sd));
}
static int ucase_compound_flow_area(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_compound_flow_area_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_compound_flow_area_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double bottom_width = 2.0; double bottom_width_sd = 0.02;
    double side_slope = 1.0; double side_slope_sd = 0.01;
    double bank_height = 1.0; double bank_height_sd = 0.01;
    double left_width = 3.0; double left_width_sd = 0.03;
    double right_width = 3.0; double right_width_sd = 0.03;
    double depth = 1.5; double depth_sd = 0.015;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_compound_flow_area_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("compound_flow_area", bad, status, &out, call(bottom_width, side_slope, bank_height, left_width, right_width, depth, bottom_width_sd, side_slope_sd, bank_height_sd, left_width_sd, right_width_sd, depth_sd));
}
static int ucase_compound_wetted_perimeter(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_compound_wetted_perimeter_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_compound_wetted_perimeter_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double bottom_width = 2.0; double bottom_width_sd = 0.02;
    double side_slope = 1.0; double side_slope_sd = 0.01;
    double bank_height = 1.0; double bank_height_sd = 0.01;
    double left_width = 3.0; double left_width_sd = 0.03;
    double right_width = 3.0; double right_width_sd = 0.03;
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_compound_wetted_perimeter_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("compound_wetted_perimeter", bad, status, &out, call(bottom_width, side_slope, bank_height, left_width, right_width, depth, bottom_width_sd, side_slope_sd, bank_height_sd, left_width_sd, right_width_sd, depth_sd));
}
static int ucase_compound_top_width(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_compound_top_width_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_compound_top_width_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double bottom_width = 2.0; double bottom_width_sd = 0.02;
    double side_slope = 1.0; double side_slope_sd = 0.01;
    double bank_height = 1.0; double bank_height_sd = 0.01;
    double left_width = 3.0; double left_width_sd = 0.03;
    double right_width = 3.0; double right_width_sd = 0.03;
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_compound_top_width_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("compound_top_width", bad, status, &out, call(bottom_width, side_slope, bank_height, left_width, right_width, depth, bottom_width_sd, side_slope_sd, bank_height_sd, left_width_sd, right_width_sd, depth_sd));
}
static int ucase_compound_hydraulic_radius(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_compound_hydraulic_radius_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_compound_hydraulic_radius_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double bottom_width = 2.0; double bottom_width_sd = 0.02;
    double side_slope = 1.0; double side_slope_sd = 0.01;
    double bank_height = 1.0; double bank_height_sd = 0.01;
    double left_width = 3.0; double left_width_sd = 0.03;
    double right_width = 3.0; double right_width_sd = 0.03;
    double depth = 0.3; double depth_sd = 0.003;
    if (bad != 0) { depth_sd = -1.0; }
    int32_t status = rm_fluidchannel_compound_hydraulic_radius_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, &out, NULL);
    return ucase_check("compound_hydraulic_radius", bad, status, &out, call(bottom_width, side_slope, bank_height, left_width, right_width, depth, bottom_width_sd, side_slope_sd, bank_height_sd, left_width_sd, right_width_sd, depth_sd));
}
static int ucase_compound_conveyance_dcm(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double n_main, double n_plain, double k, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd, double n_main_sd, double n_plain_sd, double k_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_compound_conveyance_dcm_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_compound_conveyance_dcm_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double bottom_width = 2.0; double bottom_width_sd = 0.02;
    double side_slope = 1.0; double side_slope_sd = 0.01;
    double bank_height = 1.0; double bank_height_sd = 0.01;
    double left_width = 3.0; double left_width_sd = 0.03;
    double right_width = 3.0; double right_width_sd = 0.03;
    double depth = 0.3; double depth_sd = 0.003;
    double n_main = 0.03; double n_main_sd = 0.0003;
    double n_plain = 0.04; double n_plain_sd = 0.0004;
    double k = 1.0; double k_sd = 0.01;
    if (bad != 0) { k_sd = -1.0; }
    int32_t status = rm_fluidchannel_compound_conveyance_dcm_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, (rm_measured){n_main, n_main_sd}, (rm_measured){n_plain, n_plain_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return ucase_check("compound_conveyance_dcm", bad, status, &out, call(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, bottom_width_sd, side_slope_sd, bank_height_sd, left_width_sd, right_width_sd, depth_sd, n_main_sd, n_plain_sd, k_sd));
}
static int ucase_compound_conveyance_scm(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double n_main, double n_plain, double k, double bottom_width_sd, double side_slope_sd, double bank_height_sd, double left_width_sd, double right_width_sd, double depth_sd, double n_main_sd, double n_plain_sd, double k_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_compound_conveyance_scm_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_compound_conveyance_scm_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double bottom_width = 2.0; double bottom_width_sd = 0.02;
    double side_slope = 1.0; double side_slope_sd = 0.01;
    double bank_height = 1.0; double bank_height_sd = 0.01;
    double left_width = 3.0; double left_width_sd = 0.03;
    double right_width = 3.0; double right_width_sd = 0.03;
    double depth = 0.3; double depth_sd = 0.003;
    double n_main = 0.03; double n_main_sd = 0.0003;
    double n_plain = 0.04; double n_plain_sd = 0.0004;
    double k = 1.0; double k_sd = 0.01;
    if (bad != 0) { k_sd = -1.0; }
    int32_t status = rm_fluidchannel_compound_conveyance_scm_u((rm_measured){bottom_width, bottom_width_sd}, (rm_measured){side_slope, side_slope_sd}, (rm_measured){bank_height, bank_height_sd}, (rm_measured){left_width, left_width_sd}, (rm_measured){right_width, right_width_sd}, (rm_measured){depth, depth_sd}, (rm_measured){n_main, n_main_sd}, (rm_measured){n_plain, n_plain_sd}, (rm_measured){k, k_sd}, &out, NULL);
    return ucase_check("compound_conveyance_scm", bad, status, &out, call(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, bottom_width_sd, side_slope_sd, bank_height_sd, left_width_sd, right_width_sd, depth_sd, n_main_sd, n_plain_sd, k_sd));
}
static int ucase_shields_parameter(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double shear_stress, double sediment_density, double water_density, double grain_diameter, double g, double shear_stress_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_shields_parameter_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_shields_parameter_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double shear_stress = 5.0; double shear_stress_sd = 0.05;
    double sediment_density = 2650.0; double sediment_density_sd = 26.5;
    double water_density = 1000.0; double water_density_sd = 10.0;
    double grain_diameter = 0.002; double grain_diameter_sd = 2e-05;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_shields_parameter_u((rm_measured){shear_stress, shear_stress_sd}, (rm_measured){sediment_density, sediment_density_sd}, (rm_measured){water_density, water_density_sd}, (rm_measured){grain_diameter, grain_diameter_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("shields_parameter", bad, status, &out, call(shear_stress, sediment_density, water_density, grain_diameter, g, shear_stress_sd, sediment_density_sd, water_density_sd, grain_diameter_sd, g_sd));
}
static int ucase_critical_shear_stress(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double critical_shields_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_critical_shear_stress_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_critical_shear_stress_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double critical_shields = 0.05; double critical_shields_sd = 0.0005;
    double sediment_density = 2650.0; double sediment_density_sd = 26.5;
    double water_density = 1000.0; double water_density_sd = 10.0;
    double grain_diameter = 0.002; double grain_diameter_sd = 2e-05;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_critical_shear_stress_u((rm_measured){critical_shields, critical_shields_sd}, (rm_measured){sediment_density, sediment_density_sd}, (rm_measured){water_density, water_density_sd}, (rm_measured){grain_diameter, grain_diameter_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("critical_shear_stress", bad, status, &out, call(critical_shields, sediment_density, water_density, grain_diameter, g, critical_shields_sd, sediment_density_sd, water_density_sd, grain_diameter_sd, g_sd));
}
static int ucase_bedload_mpm(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double shear_stress, double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double shear_stress_sd, double critical_shields_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_bedload_mpm_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_bedload_mpm_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double shear_stress = 5.0; double shear_stress_sd = 0.05;
    double critical_shields = 0.05; double critical_shields_sd = 0.0005;
    double sediment_density = 2650.0; double sediment_density_sd = 26.5;
    double water_density = 1000.0; double water_density_sd = 10.0;
    double grain_diameter = 0.002; double grain_diameter_sd = 2e-05;
    double g = 9.81; double g_sd = 0.0981;
    if (bad != 0) { g_sd = -1.0; }
    int32_t status = rm_fluidchannel_bedload_mpm_u((rm_measured){shear_stress, shear_stress_sd}, (rm_measured){critical_shields, critical_shields_sd}, (rm_measured){sediment_density, sediment_density_sd}, (rm_measured){water_density, water_density_sd}, (rm_measured){grain_diameter, grain_diameter_sd}, (rm_measured){g, g_sd}, &out, NULL);
    return ucase_check("bedload_mpm", bad, status, &out, call(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, shear_stress_sd, critical_shields_sd, sediment_density_sd, water_density_sd, grain_diameter_sd, g_sd));
}
static int ucase_bedload_eb(HMODULE module, int bad) {
    XLOPER12 *(WINAPI *call)(double shear_stress, double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double viscosity, double shear_stress_sd, double critical_shields_sd, double sediment_density_sd, double water_density_sd, double grain_diameter_sd, double g_sd, double viscosity_sd) = NULL;
    FARPROC address = GetProcAddress(module, "xll_bedload_eb_U");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_bedload_eb_U\n"); return 1; }
    rm_measured_out out = {0}; XLOPER12 cells[2][7]; XLOPER12 range[2]; (void)cells; (void)range;
    double shear_stress = 5.0; double shear_stress_sd = 0.05;
    double critical_shields = 0.05; double critical_shields_sd = 0.0005;
    double sediment_density = 2650.0; double sediment_density_sd = 26.5;
    double water_density = 1000.0; double water_density_sd = 10.0;
    double grain_diameter = 0.002; double grain_diameter_sd = 2e-05;
    double g = 9.81; double g_sd = 0.0981;
    double viscosity = 1e-06; double viscosity_sd = 1e-08;
    if (bad != 0) { viscosity_sd = -1.0; }
    int32_t status = rm_fluidchannel_bedload_eb_u((rm_measured){shear_stress, shear_stress_sd}, (rm_measured){critical_shields, critical_shields_sd}, (rm_measured){sediment_density, sediment_density_sd}, (rm_measured){water_density, water_density_sd}, (rm_measured){grain_diameter, grain_diameter_sd}, (rm_measured){g, g_sd}, (rm_measured){viscosity, viscosity_sd}, &out, NULL);
    return ucase_check("bedload_eb", bad, status, &out, call(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity, shear_stress_sd, critical_shields_sd, sediment_density_sd, water_density_sd, grain_diameter_sd, g_sd, viscosity_sd));
}
static int uncertain_cases(HMODULE module) {
    int failures = 0;
    failures += ucase_flow_area(module, 0) + ucase_flow_area(module, 1);
    failures += ucase_wetted_perimeter(module, 0) + ucase_wetted_perimeter(module, 1);
    failures += ucase_top_width(module, 0) + ucase_top_width(module, 1);
    failures += ucase_hydraulic_radius(module, 0) + ucase_hydraulic_radius(module, 1);
    failures += ucase_centroid_depth(module, 0) + ucase_centroid_depth(module, 1);
    failures += ucase_specific_energy(module, 0) + ucase_specific_energy(module, 1);
    failures += ucase_specific_force(module, 0) + ucase_specific_force(module, 1);
    failures += ucase_sequent_depth(module, 0) + ucase_sequent_depth(module, 1);
    failures += ucase_froude_number(module, 0) + ucase_froude_number(module, 1);
    failures += ucase_energy_discharge(module, 0) + ucase_energy_discharge(module, 1);
    failures += ucase_alternate_depth(module, 0) + ucase_alternate_depth(module, 1);
    failures += ucase_jump_head_loss(module, 0) + ucase_jump_head_loss(module, 1);
    failures += ucase_critical_depth(module, 0) + ucase_critical_depth(module, 1);
    failures += ucase_minimum_specific_energy(module, 0) + ucase_minimum_specific_energy(module, 1);
    failures += ucase_max_discharge_at_energy(module, 0) + ucase_max_discharge_at_energy(module, 1);
    failures += ucase_manning_discharge(module, 0) + ucase_manning_discharge(module, 1);
    failures += ucase_chezy_discharge(module, 0) + ucase_chezy_discharge(module, 1);
    failures += ucase_critical_slope(module, 0) + ucase_critical_slope(module, 1);
    failures += ucase_manning_roughness(module, 0) + ucase_manning_roughness(module, 1);
    failures += ucase_chezy_coefficient(module, 0) + ucase_chezy_coefficient(module, 1);
    failures += ucase_mean_boundary_shear_stress(module, 0) + ucase_mean_boundary_shear_stress(module, 1);
    failures += ucase_friction_slope(module, 0) + ucase_friction_slope(module, 1);
    failures += ucase_gvf_slope(module, 0) + ucase_gvf_slope(module, 1);
    failures += ucase_normal_depth(module, 0) + ucase_normal_depth(module, 1);
    failures += ucase_chezy_normal_depth(module, 0) + ucase_chezy_normal_depth(module, 1);
    failures += ucase_standard_step_depth(module, 0) + ucase_standard_step_depth(module, 1);
    failures += ucase_culvert_full_flow_loss(module, 0) + ucase_culvert_full_flow_loss(module, 1);
    failures += ucase_culvert_full_flow_discharge(module, 0) + ucase_culvert_full_flow_discharge(module, 1);
    failures += ucase_culvert_outlet_control_headwater(module, 0) + ucase_culvert_outlet_control_headwater(module, 1);
    failures += ucase_culvert_outlet_control_discharge(module, 0) + ucase_culvert_outlet_control_discharge(module, 1);
    failures += ucase_rectangular_weir_discharge(module, 0) + ucase_rectangular_weir_discharge(module, 1);
    failures += ucase_v_notch_weir_discharge(module, 0) + ucase_v_notch_weir_discharge(module, 1);
    failures += ucase_broad_crested_weir_discharge(module, 0) + ucase_broad_crested_weir_discharge(module, 1);
    failures += ucase_rectangular_weir_head(module, 0) + ucase_rectangular_weir_head(module, 1);
    failures += ucase_trapezoidal_weir_discharge(module, 0) + ucase_trapezoidal_weir_discharge(module, 1);
    failures += ucase_trapezoidal_weir_head(module, 0) + ucase_trapezoidal_weir_head(module, 1);
    failures += ucase_v_notch_weir_head(module, 0) + ucase_v_notch_weir_head(module, 1);
    failures += ucase_parabola_area(module, 0) + ucase_parabola_area(module, 1);
    failures += ucase_parabola_wetted_perimeter(module, 0) + ucase_parabola_wetted_perimeter(module, 1);
    failures += ucase_parabola_top_width(module, 0) + ucase_parabola_top_width(module, 1);
    failures += ucase_parabola_hydraulic_radius(module, 0) + ucase_parabola_hydraulic_radius(module, 1);
    failures += ucase_compound_flow_area(module, 0) + ucase_compound_flow_area(module, 1);
    failures += ucase_compound_wetted_perimeter(module, 0) + ucase_compound_wetted_perimeter(module, 1);
    failures += ucase_compound_top_width(module, 0) + ucase_compound_top_width(module, 1);
    failures += ucase_compound_hydraulic_radius(module, 0) + ucase_compound_hydraulic_radius(module, 1);
    failures += ucase_compound_conveyance_dcm(module, 0) + ucase_compound_conveyance_dcm(module, 1);
    failures += ucase_compound_conveyance_scm(module, 0) + ucase_compound_conveyance_scm(module, 1);
    failures += ucase_shields_parameter(module, 0) + ucase_shields_parameter(module, 1);
    failures += ucase_critical_shear_stress(module, 0) + ucase_critical_shear_stress(module, 1);
    failures += ucase_bedload_mpm(module, 0) + ucase_bedload_mpm(module, 1);
    failures += ucase_bedload_eb(module, 0) + ucase_bedload_eb(module, 1);
    return failures;
}
