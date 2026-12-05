/* Included by harness.c so the fixed gate also compiles and lints replay. */
#include <stdlib.h>
#include <errno.h>
static const char *const required_exports[] = {
    "manning_discharge",
    "chezy_discharge",
    "critical_slope",
    "normal_depth",
    "chezy_normal_depth",
    "friction_slope",
    "gvf_slope",
    "standard_step_depth",
    "direct_step_length",
    "culvert_full_flow_loss",
    "culvert_outlet_control_headwater",
    "flow_area",
    "wetted_perimeter",
    "top_width",
    "hydraulic_radius",
    "centroid_depth",
    "froude_number",
    "critical_depth",
    "specific_energy",
    "alternate_depth",
    "specific_force",
    "sequent_depth",
    "jump_head_loss",
    "rectangular_weir_discharge",
    "v_notch_weir_discharge",
    "broad_crested_weir_discharge",
    "rectangular_weir_head",
};
static void test_coverage(HMODULE module) {
    for (size_t i = 0; i < sizeof(required_exports) / sizeof(required_exports[0]); ++i) {
        char symbol[128]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", required_exports[i]);
        int found = 0;
        for (size_t j = 0; j < sizeof(rows) / sizeof(rows[0]); ++j) { if (strcmp(rows[j].symbol, symbol) == 0) { found = 1; } }
        if (found == 0 || GetProcAddress(module, symbol) == NULL) {
            (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_%s\n", required_exports[i]); ++failures;
        }
    }
}
