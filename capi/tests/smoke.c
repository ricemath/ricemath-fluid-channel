#include "ricemath_fluidchannel_expansion.h"
#include <float.h>
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static unsigned checks = 0;
static int failed = 0;

static void check(int passed, const char *function, const char *name)
{
    ++checks;
    if (!passed) {
        printf("FAIL: %s: %s\n", function, name);
        failed = 1;
    }
}

#define CHECK(expr) check((expr), __func__, #expr)
#define API_INNER(name, suffix) rm_fluidchannel_##name##suffix
#define API(name, suffix) API_INNER(name, suffix)
#define OFFSET(type, member, expected) CHECK(offsetof(type, member) == (expected))
#define VALUE(suffix, T, name, ...) do { \
    out = (T)NAN; \
    CHECK(API(name, suffix)(__VA_ARGS__, &out, NULL) == 0); \
    CHECK(isfinite(out)); \
} while (0)
#define ERROR(suffix, T, code, name, ...) do { \
    out = (T)77; \
    CHECK(API(name, suffix)(__VA_ARGS__, &out, NULL) == (code)); \
    CHECK(out == (T)77); \
} while (0)
#define NULL_OUT(suffix, code, name, ...) \
    CHECK(API(name, suffix)(__VA_ARGS__, NULL, NULL) == (code))

/* Given either scalar ABI, when called from C99, then all layouts and calls agree. */
#define SUITE(suffix, T, epsilon, tolerance) \
static void layout##suffix(void) \
{ \
    typedef API(section, suffix) S; \
    typedef API(reach, suffix) R; \
    typedef API(culvert, suffix) C; \
    const size_t unit = sizeof(T); \
    CHECK(sizeof(S) == 5 * unit); \
    OFFSET(S, width, 0); \
    OFFSET(S, bottom_width, unit); \
    OFFSET(S, side_slope, 2 * unit); \
    OFFSET(S, diameter, 3 * unit); \
    OFFSET(S, kind, 4 * unit); \
    CHECK(sizeof(((S *)0)->kind) == sizeof(int32_t)); \
    CHECK(sizeof(R) == 5 * unit); \
    OFFSET(R, discharge, 0); \
    OFFSET(R, n, unit); \
    OFFSET(R, slope, 2 * unit); \
    OFFSET(R, k, 3 * unit); \
    OFFSET(R, g, 4 * unit); \
    CHECK(sizeof(C) == 7 * unit); \
    OFFSET(C, diameter, 0); \
    OFFSET(C, span, unit); \
    OFFSET(C, rise, 2 * unit); \
    OFFSET(C, length, 3 * unit); \
    OFFSET(C, n, 4 * unit); \
    OFFSET(C, entrance_loss, 5 * unit); \
    OFFSET(C, barrel, 6 * unit); \
} \
static void geometry##suffix(void) \
{ \
    const API(section, suffix) rectangle = {3, 0, 0, 0, 0}; \
    const API(section, suffix) trap = {0, 2, (T)1.5, 0, 1}; \
    const API(section, suffix) critical = {2, 0, 0, 0, 0}; \
    T out; \
    VALUE(suffix, T, flow_area, &trap, 1); \
    CHECK(out == (T)3.5); \
    VALUE(suffix, T, critical_depth, &critical, 8, 8); \
    CHECK(fabs((double)out - 1.259921049894873) < (tolerance)); \
    VALUE(suffix, T, wetted_perimeter, &rectangle, 1); \
    VALUE(suffix, T, top_width, &rectangle, 1); \
    VALUE(suffix, T, hydraulic_radius, &rectangle, 1); \
    VALUE(suffix, T, centroid_depth, &rectangle, 1); \
    VALUE(suffix, T, froude_number, &rectangle, 1, 1, (T)9.81); \
    VALUE(suffix, T, specific_energy, &rectangle, 1, 1, (T)9.81); \
    VALUE(suffix, T, minimum_specific_energy, &rectangle, 1, (T)9.81); \
    VALUE(suffix, T, energy_discharge, &rectangle, 1, 2, (T)9.81); \
    VALUE(suffix, T, max_discharge_at_energy, &rectangle, 2, (T)9.81); \
    VALUE(suffix, T, alternate_depth, &rectangle, 1, 1, (T)9.81); \
    VALUE(suffix, T, specific_force, &rectangle, 1, 1, (T)9.81); \
    VALUE(suffix, T, sequent_depth, &rectangle, 1, 1, (T)9.81); \
    VALUE(suffix, T, jump_head_loss, &rectangle, 1, 1, (T)9.81); \
} \
static void added##suffix(void) \
{ \
    const API(section, suffix) rectangle = {3, 0, 0, 0, 0}; \
    API(reach, suffix) reach = {1, (T)0.013, (T)0.001, 1, (T)9.80665}; \
    T out; \
    const API(section, suffix) unit_radius = {4, 0, 0, 0, 0}; \
    int32_t profile_class = 77; \
    const T stations[] = {10, 20}; \
    T depths[] = {77, 77}; \
    CHECK(API(profile_class, suffix)(&rectangle, 1, 1, reach.n, 0, 1, reach.g, &profile_class, NULL) == 0 && profile_class == 9); \
    CHECK(API(profile_class, suffix)(&rectangle, 0, 1, reach.n, 0, 1, reach.g, &profile_class, NULL) == 513); \
    CHECK(API(standard_step_profile, suffix)(&rectangle, &reach, 1, stations, 2, 2, depths, NULL) == 0); \
    CHECK(API(standard_step_depth, suffix)(&rectangle, &reach, 1, 10, &out, NULL) == 0 && out == depths[0]); \
    CHECK(API(standard_step_profile, suffix)(&rectangle, &reach, 1, stations, 0, 2, depths, NULL) == 1025); \
    VALUE(suffix, T, manning_roughness, &unit_radius, 2, 8, 1, 1); \
    CHECK(out == (T)1); \
    ERROR(suffix, T, 1025, manning_roughness, &rectangle, 1, 1, 0, 1); \
    VALUE(suffix, T, chezy_coefficient, &unit_radius, 2, 8, 1); \
    CHECK(out == (T)1); \
    ERROR(suffix, T, 1025, chezy_coefficient, &rectangle, 1, 1, 0); \
    VALUE(suffix, T, mean_boundary_shear_stress, &rectangle, 1, 0, 1000, reach.g); \
    CHECK(out == (T)0); \
    ERROR(suffix, T, 1025, mean_boundary_shear_stress, &rectangle, 1, 0, 0, reach.g); \
    VALUE(suffix, T, trapezoidal_weir_discharge, 2, 1, 0, (T)0.62, reach.g); \
    CHECK(out == (T)0); \
    ERROR(suffix, T, 257, trapezoidal_weir_discharge, 0, 1, 0, (T)0.62, reach.g); \
    VALUE(suffix, T, trapezoidal_weir_head, 2, 1, 0, (T)0.62, reach.g); \
    CHECK(out == (T)0); \
    ERROR(suffix, T, 257, trapezoidal_weir_head, 0, 1, 0, (T)0.62, reach.g); \
    VALUE(suffix, T, v_notch_weir_head, 1, 0, (T)0.62, reach.g); \
    CHECK(out == (T)0); \
    ERROR(suffix, T, 257, v_notch_weir_head, 0, 0, (T)0.62, reach.g); \
} \
static void flow##suffix(void) \
{ \
    const API(section, suffix) rectangle = {3, 0, 0, 0, 0}; \
    API(reach, suffix) reach = {1, (T)0.013, (T)0.001, 1, (T)9.80665}; \
    T out; \
    VALUE(suffix, T, standard_step_depth, &rectangle, &reach, 1, 10); \
    CHECK(out > (T)0.98 && out < (T)1); \
    reach.g = (T)9.81; \
    VALUE(suffix, T, direct_step_length, &rectangle, &reach, 1, 1, 8); \
    CHECK(fabs((double)out) < (double)(epsilon)); \
    VALUE(suffix, T, manning_discharge, &rectangle, 1, reach.n, reach.slope, 1); \
    { \
        int32_t classification = 0; \
        CHECK(API(profile_class, suffix)(&rectangle, 1, 1, reach.n, reach.slope, 1, reach.g, &classification, NULL) == 0); \
        CHECK(classification >= 1 && classification <= 12); \
    } \
    VALUE(suffix, T, manning_roughness, &rectangle, 1, 1, reach.slope, 1); \
    VALUE(suffix, T, chezy_coefficient, &rectangle, 1, 1, reach.slope); \
    VALUE(suffix, T, mean_boundary_shear_stress, &rectangle, 1, reach.slope, 1000, reach.g); \
    { \
        const T stations[2] = {10, 20}; T depths[2] = {0, 0}; \
        CHECK(API(standard_step_profile, suffix)(&rectangle, &reach, 1, stations, 2, 2, depths, NULL) == 0); \
        CHECK(depths[1] < depths[0] && depths[0] < 1); \
        CHECK(API(standard_step_profile, suffix)(&rectangle, &reach, 1, stations, 2, 1, depths, NULL) == 1537); \
        CHECK(API(standard_step_profile, suffix)(NULL, NULL, 1, NULL, 0, 0, NULL, NULL) == 261); \
    } \
    VALUE(suffix, T, chezy_discharge, &rectangle, 1, 50, reach.slope); \
    VALUE(suffix, T, critical_slope, &rectangle, 1, reach.n, 1, reach.g); \
    VALUE(suffix, T, manning_roughness, &rectangle, 1, 1, reach.slope, 1); \
    VALUE(suffix, T, chezy_coefficient, &rectangle, 1, 1, reach.slope); \
    VALUE(suffix, T, mean_boundary_shear_stress, &rectangle, 1, reach.slope, 1000, reach.g); \
    VALUE(suffix, T, normal_depth, &rectangle, 1, reach.n, reach.slope, 1); \
    VALUE(suffix, T, chezy_normal_depth, &rectangle, 1, 50, reach.slope); \
    VALUE(suffix, T, friction_slope, &rectangle, 1, 1, reach.n, 1); \
    VALUE(suffix, T, gvf_slope, &rectangle, 1, 1, reach.n, reach.slope, 1, reach.g); \
} \
static void structures##suffix(void) \
{ \
    API(culvert, suffix) culvert = {(T)1.2, 2, (T)1.5, 30, (T)0.013, (T)0.5, 0}; \
    T out; \
    VALUE(suffix, T, rectangular_weir_discharge, 2, (T)0.3, (T)0.6, (T)9.81); \
    VALUE(suffix, T, v_notch_weir_discharge, (T)1.5, (T)0.3, (T)0.6, (T)9.81); \
    VALUE(suffix, T, broad_crested_weir_discharge, 2, (T)0.3, (T)0.6, (T)9.81); \
    VALUE(suffix, T, trapezoidal_weir_discharge, 2, 1, (T)0.3, (T)0.6, (T)9.81); \
    VALUE(suffix, T, trapezoidal_weir_head, 2, 1, (T)0.5, (T)0.6, (T)9.81); \
    VALUE(suffix, T, v_notch_weir_head, (T)1.5, (T)0.5, (T)0.6, (T)9.81); \
    VALUE(suffix, T, rectangular_weir_head, 2, (T)0.5, (T)0.6, (T)9.81); \
    VALUE(suffix, T, trapezoidal_weir_discharge, 2, 1, (T)0.3, (T)0.6, (T)9.81); \
    VALUE(suffix, T, trapezoidal_weir_head, 2, 1, (T)0.5, (T)0.6, (T)9.81); \
    VALUE(suffix, T, v_notch_weir_head, (T)1.5, (T)0.5, (T)0.6, (T)9.81); \
    VALUE(suffix, T, culvert_full_flow_loss, &culvert, 2, 1, (T)9.81); \
    VALUE(suffix, T, culvert_outlet_control_headwater, &culvert, 2, 1, (T)9.81, 1, (T)0.01); \
    VALUE(suffix, T, culvert_full_flow_discharge, &culvert, 2, 1, (T)9.81); \
    VALUE(suffix, T, culvert_outlet_control_discharge, &culvert, 3, 1, (T)9.81, 1, (T)0.01); \
    culvert.barrel = 1; \
    VALUE(suffix, T, culvert_full_flow_loss, &culvert, 2, 1, (T)9.81); \
    VALUE(suffix, T, culvert_outlet_control_headwater, &culvert, 2, 1, (T)9.81, 1, (T)0.01); \
} \
static void errors##suffix(void) \
{ \
    API(section, suffix) section = {3, 0, 0, 0, 4}; \
    const API(section, suffix) circle = {0, 0, 0, (T)1.2, 3}; \
    const API(reach, suffix) reach = {1, (T)0.013, (T)0.001, 1, (T)9.80665}; \
    const API(culvert, suffix) culvert = {(T)1.2, 2, (T)1.5, 30, (T)0.013, (T)0.5, 2}; \
    T out; \
    ERROR(suffix, T, 257, flow_area, &section, 1); \
    section.kind = 0; \
    section.width = 0; \
    ERROR(suffix, T, 257, flow_area, &section, 1); \
    section.width = 3; \
    ERROR(suffix, T, 257, culvert_full_flow_loss, &culvert, 2, 1, (T)9.81); \
    ERROR(suffix, T, 1026, standard_step_depth, &section, &reach, 1, -10); \
    ERROR(suffix, T, 1, direct_step_length, &circle, &reach, (T)1.5, 1, 8); \
} \
static void nulls##suffix(void) \
{ \
    const API(section, suffix) section = {3, 0, 0, 0, 0}; \
    const API(reach, suffix) reach = {1, (T)0.013, (T)0.001, 1, (T)9.80665}; \
    const API(culvert, suffix) culvert = {(T)1.2, 2, (T)1.5, 30, (T)0.013, (T)0.5, 0}; \
    T out; \
    ERROR(suffix, T, 261, flow_area, NULL, 1); \
    NULL_OUT(suffix, 773, flow_area, &section, 1); \
    NULL_OUT(suffix, 1285, rectangular_weir_discharge, 2, (T)0.3, (T)0.6, (T)9.81); \
    NULL_OUT(suffix, 1285, froude_number, &section, 1, 1, (T)9.81); \
    NULL_OUT(suffix, 2053, gvf_slope, &section, 1, 1, reach.n, reach.slope, 1, reach.g); \
    ERROR(suffix, T, 261, standard_step_depth, NULL, &reach, 1, 10); \
    ERROR(suffix, T, 517, standard_step_depth, &section, NULL, 1, 10); \
    NULL_OUT(suffix, 1285, standard_step_depth, &section, &reach, 1, 10); \
    ERROR(suffix, T, 517, direct_step_length, &section, NULL, 1, 1, 8); \
    NULL_OUT(suffix, 1541, direct_step_length, &section, &reach, 1, 1, 8); \
    ERROR(suffix, T, 261, culvert_full_flow_loss, NULL, 2, 1, (T)9.81); \
    NULL_OUT(suffix, 1285, culvert_full_flow_loss, &culvert, 2, 1, (T)9.81); \
    NULL_OUT(suffix, 1797, culvert_outlet_control_headwater, &culvert, 2, 1, (T)9.81, 1, (T)0.01); \
}

SUITE(, double, DBL_EPSILON, 1e-14)
SUITE(_f32, float, FLT_EPSILON, 1e-6)

static void details(void)
{
    rm_fluidchannel_error_detail d;
    rm_fluidchannel_error_detail zero;
    rm_fluidchannel_section section = {0, 0, 0, 0, 0};
    const rm_fluidchannel_section circle = {0, 0, 0, 1.2, 3};
    const rm_fluidchannel_reach reach = {1, 0.013, 0.001, 1, 9.80665};
    double out = 77;
    memset(&zero, 0, sizeof zero);
    CHECK(sizeof(d) == 208);
    OFFSET(rm_fluidchannel_error_detail, code, 0);
    OFFSET(rm_fluidchannel_error_detail, set, 4);
    OFFSET(rm_fluidchannel_error_detail, expected, 8);
    OFFSET(rm_fluidchannel_error_detail, found, 16);
    OFFSET(rm_fluidchannel_error_detail, index, 24);
    OFFSET(rm_fluidchannel_error_detail, expected_value, 32);
    OFFSET(rm_fluidchannel_error_detail, found_value, 40);
    OFFSET(rm_fluidchannel_error_detail, field, 48);
    OFFSET(rm_fluidchannel_error_detail, reason, 80);
    memset(&d, 0x5A, sizeof d);
    CHECK(rm_fluidchannel_flow_area(&section, 1, &out, &d) == 257);
    CHECK(d.code == 257 && d.set == 0);
    CHECK(strcmp(d.field, "width") == 0);
    CHECK(strcmp(d.reason, "must be greater than 0") == 0);
    section.width = 3;
    memset(&d, 0x5A, sizeof d);
    CHECK(rm_fluidchannel_standard_step_depth(&section, &reach, 1, -10, &out, &d) == 1026);
    CHECK(d.code == 1026 && strcmp(d.field, "dx") == 0);
    memset(&d, 0x5A, sizeof d);
    CHECK(rm_fluidchannel_direct_step_length(&circle, &reach, 1.5, 1, 8, &out, &d) == 1);
    CHECK(d.code == 1 && strcmp(d.field, "depth") == 0);
    memset(&d, 0x5A, sizeof d);
    CHECK(rm_fluidchannel_flow_area(&section, 1, &out, &d) == 0);
    CHECK(memcmp((const unsigned char *)&d, (const unsigned char *)&zero, sizeof d) == 0);
}

static void strings(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "out_of_range", "no_value", "no_convergence",
        "null_pointer", "panic", "unknown_error"
    };
    int32_t kind;
    CHECK(rm_fluidchannel_error_kind(773) == 5);
    CHECK(strcmp(rm_fluidchannel_error_kind_name(773), "null_pointer") == 0);
    for (kind = 0; kind < 8; ++kind) {
        CHECK(strcmp(rm_fluidchannel_error_kind_name(kind), names[kind]) == 0);
    }
    CHECK(strcmp(rm_fluidchannel_error_kind_name(99), "unknown") == 0);
    CHECK(rm_fluidchannel_version()[0] != '\0');
}

static void expansion(void)
{
    rm_fluidchannel_error_detail d;
    double out = 0;
    float out_f = 0;
    CHECK(rm_fluidchannel_parabola_area(1.5, 4.0, &out, &d) == 0 && out > 15.999 && out < 16.001);
    CHECK(rm_fluidchannel_parabola_top_width_f32(1.5F, 4.0F, &out_f, &d) == 0 && out_f > 5.999F);
    CHECK(rm_fluidchannel_compound_flow_area(4, 0, 1, 10, 6, 1.5, &out, &d) == 0 && out > 13.999);
    CHECK(rm_fluidchannel_critical_shear_stress(0.047, 2650, 1000, 0.002, 9.81, &out, &d) == 0 && out > 1.52);
    CHECK(rm_fluidchannel_parabola_area(0, 4.0, &out, &d) == 257 && strcmp(d.field, "c") == 0);
    CHECK(rm_fluidchannel_parabola_area(1.5, 4.0, NULL, &d) == 5 + 256 * 3);
}

/* Given C number types, when forms run, then exact values and errors cross the ABI. */
static void number_types(void)
{
    double out = 71;
    rm_ratio exact = {0, 1};
    rm_ratio one = {1, 1};
    rm_ratio big = {INT64_C(9007199254740993), 1};
    CHECK(rm_fluidchannel_parabola_top_width_ratio(one, one, &out, NULL) == 0);
    CHECK(out == 2);
    CHECK(rm_fluidchannel_parabola_top_width_i64(1, 1, &out, NULL) == 0);
    CHECK(out == 2);
    CHECK(rm_fluidchannel_error_kind(
        rm_fluidchannel_parabola_top_width_ratio(big, one, &out, NULL)) == 1);
    CHECK(out == 2);
    CHECK(rm_fluidchannel_critical_shear_stress_i64(1, 3, 1, 1, 1, &exact, NULL) == 0);
    CHECK(exact.num == 2 && exact.den == 1);
}

int main(void)
{
    number_types();
    expansion();
    layout();
    layout_f32();
    geometry();
    geometry_f32();
    added();
    added_f32();
    flow();
    flow_f32();
    structures();
    structures_f32();
    errors();
    errors_f32();
    nulls();
    nulls_f32();
    details();
    strings();
    printf("%u checks\n", checks);
    return failed;
}
