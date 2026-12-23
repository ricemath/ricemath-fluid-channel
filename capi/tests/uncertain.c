/* C99 test of the _propagate entry points. Run as: uncertain tests/data/uncertain_reference.tsv */
#include "ricemath_fluid_channel_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

static unsigned checks = 0;
static int failed = 0;
static void check(int passed, int line, const char *name)
{
    ++checks;
    if (!passed) {
        printf("FAIL: line %d: %s\n", line, name);
        failed = 1;
    }
}
#define CHECK(expr) check((expr), __LINE__, #expr)
#define SENTINEL (-7777.0)

static int same_bits(double a, double b)
{
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}
static int same_bits_f(float a, float b)
{
    uint32_t x = 0;
    uint32_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}
static int close_to(double a, double b, double rel) { return fabs(a - b) <= rel * (fabs(b) + 1e-12); }

typedef struct { double v, s, g[16]; int32_t note; } Res;

static rm_fluidchannel_section make_section(const char *kind, double p1, double p2)
{
    rm_fluidchannel_section s = {0};
    if (strcmp(kind, "rect") == 0) {
        s.kind = 0;
        s.width = p1;
    } else if (strcmp(kind, "trap") == 0) {
        s.kind = 1;
        s.bottom_width = p1;
        s.side_slope = p2;
    } else if (strcmp(kind, "tri") == 0) {
        s.kind = 2;
        s.side_slope = p1;
    } else {
        s.kind = 3;
        s.diameter = p1;
    }
    return s;
}
static rm_fluidchannel_section_f32 make_section_f32(const rm_fluidchannel_section *d)
{
    rm_fluidchannel_section_f32 s = {0};
    s.width = (float)d->width; s.bottom_width = (float)d->bottom_width;
    s.side_slope = (float)d->side_slope; s.diameter = (float)d->diameter; s.kind = d->kind;
    return s;
}

typedef int32_t (*plain_fn)(const rm_fluidchannel_section *, double, double *, rm_fluidchannel_error_detail *);
typedef int32_t (*prop_fn)(const rm_fluidchannel_section *, double, const double *, const double *, double *, double *, int32_t *, double *, rm_fluidchannel_error_detail *);
typedef int32_t (*plain_fn_f)(const rm_fluidchannel_section_f32 *, float, float *, rm_fluidchannel_error_detail *);
typedef int32_t (*prop_fn_f)(const rm_fluidchannel_section_f32 *, float, const float *, const float *, float *, float *, int32_t *, float *, rm_fluidchannel_error_detail *);

typedef struct {
    const char *name;
    plain_fn plain;
    prop_fn prop;
    plain_fn_f plain_f;
    prop_fn_f prop_f;
} Entry;

static const Entry entries[] = {
    { "flow_area", rm_fluidchannel_flow_area, rm_fluidchannel_flow_area_propagate, rm_fluidchannel_flow_area_f32, rm_fluidchannel_flow_area_propagate_f32 },
    { "wetted_perimeter", rm_fluidchannel_wetted_perimeter, rm_fluidchannel_wetted_perimeter_propagate, rm_fluidchannel_wetted_perimeter_f32, rm_fluidchannel_wetted_perimeter_propagate_f32 },
    { "top_width", rm_fluidchannel_top_width, rm_fluidchannel_top_width_propagate, rm_fluidchannel_top_width_f32, rm_fluidchannel_top_width_propagate_f32 },
    { "hydraulic_radius", rm_fluidchannel_hydraulic_radius, rm_fluidchannel_hydraulic_radius_propagate, rm_fluidchannel_hydraulic_radius_f32, rm_fluidchannel_hydraulic_radius_propagate_f32 },
    { "centroid_depth", rm_fluidchannel_centroid_depth, rm_fluidchannel_centroid_depth_propagate, rm_fluidchannel_centroid_depth_f32, rm_fluidchannel_centroid_depth_propagate_f32 },
};

/* One reference row: nums = p1, p2, depth, d_p1, d_p2, d_depth, value. */
static void replay_row(const Entry *entry, const char *kind, const double *nums)
{
    const rm_fluidchannel_section section = make_section(kind, nums[0], nums[1]);
    const rm_fluidchannel_section_f32 section_f = make_section_f32(&section);
    const double depth = nums[2];
    double sd[3];
    float sd_f[3];
    double plain = 0.0;
    double value = 0.0;
    double dev = 0.0;
    double grad[3];
    float plain_f = 0.0F;
    float value_f = 0.0F;
    float dev_f = 0.0F;
    float grad_f[3];
    int32_t note = -1;
    size_t k;
    sd[0] = 0.01 * (nums[0] > 0.0 ? nums[0] : 1.0);
    sd[1] = 0.01 * (nums[1] > 0.0 ? nums[1] : 1.0);
    sd[2] = 0.01 * depth;
    for (k = 0; k < 3; ++k) {
        sd_f[k] = (float)sd[k];
    }
    CHECK(entry->plain(&section, depth, &plain, NULL) == 0);
    CHECK(entry->prop(&section, depth, sd, NULL, &value, &dev, &note, grad, NULL) == 0);
    CHECK(same_bits(value, plain));
    CHECK(close_to(value, nums[6], 1e-9));
    CHECK(dev >= 0.0);
    CHECK(entry->plain_f(&section_f, (float)depth, &plain_f, NULL) == 0);
    CHECK(entry->prop_f(&section_f, (float)depth, sd_f, NULL, &value_f, &dev_f, &note, grad_f, NULL) == 0);
    CHECK(same_bits_f(value_f, plain_f));
    for (k = 0; k < 3; ++k) {
        CHECK(fabs(grad[k] - nums[3 + k]) <= 1e-9 * (fabs(nums[3 + k]) + 1.0));
        CHECK(fabs((double)grad_f[k] - nums[3 + k]) <= 1e-3 * (fabs(nums[3 + k]) + 1.0));
    }
}

/* Parses one data line; returns 1 and fills the fields when it holds a section row. */
static int parse_row(const char *line, char *name, char *kind, double *nums)
{
    int used = 0;
    const char *p;
    char *end = NULL;
    size_t k;
    if (line[0] == '#' || sscanf(line, "%63s %15s %n", name, kind, &used) != 2) {
        return 0;
    }
    p = line + used;
    for (k = 0; k < 7; ++k) {
        nums[k] = strtod(p, &end);
        if (end == p) {
            return 0;
        }
        p = end;
    }
    return 1;
}

static void reference(const char *path)
{
    FILE *file = fopen(path, "r");
    char line[1024];
    unsigned rows = 0;
    CHECK(file != NULL);
    if (file == NULL) {
        return;
    }
    while (fgets(line, sizeof line, file) != NULL) {
        char name[64];
        char kind[16];
        double nums[7];
        size_t i;
        if (!parse_row(line, name, kind, nums)) {
            continue;
        }
        for (i = 0; i < sizeof entries / sizeof entries[0]; ++i) {
            if (strcmp(name, entries[i].name) == 0) {
                ++rows;
                replay_row(&entries[i], kind, nums);
            }
        }
    }
    (void)fclose(file);
    CHECK(rows >= 20);
}

static void covariance(void)
{
    const double w = 2.0;
    const double h = 0.3;
    const double cd = 0.6;
    const double g = 9.81;
    const double sd[4] = { 0.02, 0.003, 0.01, 0.0 };
    double corr[16] = { 1, 0.5, 0, 0, 0.5, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1 };
    const double zero[4] = { 0, 0, 0, 0 };
    double v;
    double u;
    double grad[4];
    double plain;
    double v2;
    double u2;
    double var = 0.0;
    int32_t note;
    int i;
    int j;
    CHECK(rm_fluidchannel_rectangular_weir_discharge(w, h, cd, g, &plain, NULL) == 0);
    CHECK(rm_fluidchannel_rectangular_weir_discharge_propagate(w, h, cd, g, sd, NULL, &v, &u, &note, grad, NULL) == 0);
    CHECK(same_bits(v, plain));
    CHECK(note == 0);
    for (i = 0; i < 4; ++i) {
        var += grad[i] * grad[i] * sd[i] * sd[i];
    }
    CHECK(close_to(u * u, var, 1e-12));
    CHECK(grad[3] != 0.0); /* exact input keeps its partial derivative */
    var = 0.0;
    for (i = 0; i < 4; ++i) {
        for (j = 0; j < 4; ++j) {
            var += grad[i] * grad[j] * sd[i] * sd[j] * corr[i * 4 + j];
        }
    }
    CHECK(rm_fluidchannel_rectangular_weir_discharge_propagate(w, h, cd, g, sd, corr, &v2, &u2, &note, NULL, NULL) == 0);
    CHECK(close_to(u2 * u2, var, 1e-12));
    CHECK(same_bits(v2, v)); /* omitting out_grad keeps the other results */
    CHECK(rm_fluidchannel_rectangular_weir_discharge_propagate(w, h, cd, g, zero, NULL, &v2, &u2, &note, grad, NULL) == 0);
    CHECK(u2 == 0.0);
    CHECK(grad[0] != 0.0);
    corr[1] = 2.0; /* not a correlation matrix */
    CHECK(rm_fluidchannel_rectangular_weir_discharge_propagate(w, h, cd, g, sd, corr, &v2, &u2, &note, NULL, NULL) != 0);
}

static void invalid(void)
{
    double sd[4] = { 0.02, 0.003, 0.01, 0.0 };
    double v;
    double u;
    double grad[4];
    int32_t note;
    int32_t status;
    const int32_t kind_std = 1 + 256 * 6;
    rm_fluidchannel_error_detail detail;
    double bad[3];
    size_t i;
    bad[0] = -0.1; bad[1] = INFINITY; bad[2] = NAN;
    for (i = 0; i < 3; ++i) {
        v = u = grad[0] = grad[1] = grad[2] = grad[3] = SENTINEL; note = -5;
        sd[1] = bad[i];
        status = rm_fluidchannel_rectangular_weir_discharge_propagate(2.0, 0.3, 0.6, 9.81, sd, NULL, &v, &u, &note, grad, &detail);
        CHECK((status & 255) == 1);
        CHECK(status == kind_std - 256); /* position of std_dev */
        CHECK(strcmp(detail.field, "std_dev") == 0);
        CHECK(v == SENTINEL && u == SENTINEL && note == -5 && grad[0] == SENTINEL && grad[3] == SENTINEL);
    }
    sd[1] = 0.003;
    v = u = SENTINEL; note = -5;
    status = rm_fluidchannel_rectangular_weir_discharge_propagate(-2.0, 0.3, 0.6, 9.81, sd, NULL, &v, &u, &note, NULL, &detail);
    CHECK(status != 0 && (status & 255) <= 2);
    CHECK(v == SENTINEL && u == SENTINEL && note == -5);
    status = rm_fluidchannel_rectangular_weir_discharge_propagate(2.0, 0.3, 0.6, 9.81, NULL, NULL, &v, &u, &note, NULL, NULL);
    CHECK((status & 255) == 5);
    status = rm_fluidchannel_rectangular_weir_discharge_propagate(2.0, 0.3, 0.6, 9.81, sd, NULL, NULL, &u, &note, NULL, NULL);
    CHECK((status & 255) == 5);
    status = rm_fluidchannel_rectangular_weir_discharge_propagate(2.0, 0.3, 0.6, 9.81, sd, NULL, &v, &u, NULL, NULL, NULL);
    CHECK((status & 255) == 5);
    CHECK(v == SENTINEL && u == SENTINEL);
    {
        float vf = (float)SENTINEL;
        float uf = (float)SENTINEL;
        float sdf[4] = { 0.02f, -1.0f, 0.01f, 0.0f };
        int32_t n = -5;
        CHECK((rm_fluidchannel_rectangular_weir_discharge_propagate_f32(2.0f, 0.3f, 0.6f, 9.81f, sdf, NULL, &vf, &uf, &n, NULL, NULL) & 255) == 1);
        CHECK(vf == (float)SENTINEL && uf == (float)SENTINEL && n == -5);
    }
}

static void warning(void)
{
    const double sd[4] = { 0.02, 0.2, 0.01, 0.0 };
    double v;
    double u;
    double grad[4];
    int32_t note = -1;
    CHECK(rm_fluidchannel_rectangular_weir_discharge_propagate(2.0, 0.3, 0.6, 9.81, sd, NULL, &v, &u, &note, grad, NULL) == 0);
    CHECK(isfinite(v) && isfinite(u) && u > 0.0);
    CHECK(note == 1 + 256 * 2); /* near_limit, input head is position 2 */
    CHECK(strcmp(rm_fluidchannel_note_text(note), "near_limit") == 0);
    CHECK(strcmp(rm_fluidchannel_note_text(0), "no note") == 0);
    CHECK(strcmp(rm_fluidchannel_note_text(2 + 256), "unavailable") == 0);
}

static void seams(void)
{
    /* B1: compound section at the bank height. Area is a corner, the wetted perimeter a jump. */
    const double sd[6] = { 0.0, 0.0, 0.0, 0.0, 0.0, 0.01 };
    const double sd_corner[6] = { 0.0, 0.0, 0.0, 0.0, 0.0, 0.01 };
    double v = SENTINEL;
    double u = SENTINEL;
    double grad[6];
    int32_t note = -5;
    int32_t status;
    rm_fluidchannel_error_detail detail;
    status = rm_fluidchannel_compound_flow_area_propagate(3.0, 1.0, 1.0, 4.0, 2.0, 1.0, sd_corner, NULL, &v, &u, &note, grad, &detail);
    CHECK(status == 0);
    CHECK((note & 255) == 1);
    CHECK(isfinite(v) && isfinite(u) && u > 0.0);
    v = u = SENTINEL; note = -5;
    status = rm_fluidchannel_compound_wetted_perimeter_propagate(3.0, 1.0, 1.0, 4.0, 2.0, 1.0, sd, NULL, &v, &u, &note, grad, &detail);
    CHECK(status == 3); /* the only output is unavailable: an error, nothing written */
    CHECK(v == SENTINEL && u == SENTINEL && note == -5);
    status = rm_fluidchannel_compound_wetted_perimeter_propagate(3.0, 1.0, 1.0, 4.0, 2.0, 0.5, sd, NULL, &v, &u, &note, grad, &detail);
    CHECK(status == 0 && note == 0 && u > 0.0);
}

static void layout(void)
{
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
}

int main(int argc, char **argv)
{
    reference(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    covariance();
    invalid();
    warning();
    seams();
    layout();
    printf("uncertain: %u checks, %s\n", checks, failed ? "FAILED" : "ok");
    return failed;
}
