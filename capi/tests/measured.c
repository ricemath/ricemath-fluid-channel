/* C99 test of the measured _u and _f32_u calls. Run as: measured tests/data/uncertain_reference.tsv */
#include "ricemath_fluid_channel_uncertain.h"
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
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
static rm_measured m(double v, double s)
{
    rm_measured r;
    r.value = v;
    r.std_dev = s;
    return r;
}
static rm_measured_f32 mf(float v, float s)
{
    rm_measured_f32 r;
    r.value = v;
    r.std_dev = s;
    return r;
}

/* Shared measured ABI: the frozen layouts. */
static void layout(void)
{
    CHECK(sizeof(rm_measured) == 2 * sizeof(double));
    CHECK(offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == sizeof(double));
    CHECK(offsetof(rm_measured_out, value) == 0 && offsetof(rm_measured_out, std_dev) == sizeof(double));
    CHECK(offsetof(rm_measured_out, note) == 2 * sizeof(double));
    CHECK(sizeof(rm_measured_f32) == 2 * sizeof(float));
    CHECK(offsetof(rm_measured_f32, std_dev) == sizeof(float));
    CHECK(offsetof(rm_measured_out_f32, note) == 2 * sizeof(float));
    CHECK(sizeof(rm_measured_out_f32) == 3 * sizeof(float));
    CHECK(sizeof(rm_fluidchannel_section_u) == 4 * sizeof(rm_measured) + 8);
    CHECK(offsetof(rm_fluidchannel_section_u, kind) == 4 * sizeof(rm_measured));
    CHECK(offsetof(rm_fluidchannel_culvert_f32_u, barrel) == 6 * sizeof(rm_measured_f32));
    CHECK(sizeof(rm_fluidchannel_reach_u) == 5 * sizeof(rm_measured));
}

typedef int32_t (*plain_fn)(const rm_fluidchannel_section *, double, double *, rm_fluidchannel_error_detail *);
typedef int32_t (*prop_fn)(const rm_fluidchannel_section *, double, const double *, const double *, double *, double *, int32_t *, double *, rm_fluidchannel_error_detail *);
typedef int32_t (*meas_fn)(const rm_fluidchannel_section_u *, rm_measured, rm_measured_out *, rm_fluidchannel_error_detail *);
typedef int32_t (*plain_fn_f)(const rm_fluidchannel_section_f32 *, float, float *, rm_fluidchannel_error_detail *);
typedef int32_t (*prop_fn_f)(const rm_fluidchannel_section_f32 *, float, const float *, const float *, float *, float *, int32_t *, float *, rm_fluidchannel_error_detail *);
typedef int32_t (*meas_fn_f)(const rm_fluidchannel_section_f32_u *, rm_measured_f32, rm_measured_out_f32 *, rm_fluidchannel_error_detail *);

typedef struct {
    const char *name;
    plain_fn plain;
    prop_fn prop;
    meas_fn meas;
    plain_fn_f plain_f;
    prop_fn_f prop_f;
    meas_fn_f meas_f;
} Entry;

#define ENTRY(n) { #n, rm_fluidchannel_##n, rm_fluidchannel_##n##_propagate, rm_fluidchannel_##n##_u, rm_fluidchannel_##n##_f32, rm_fluidchannel_##n##_propagate_f32, rm_fluidchannel_##n##_f32_u }
static const Entry entries[] = {
    ENTRY(flow_area), ENTRY(wetted_perimeter), ENTRY(top_width), ENTRY(hydraulic_radius), ENTRY(centroid_depth),
};

/* The measured section holds the same values; deviations are 1% of a used value. */
static void fill_sections(const char *kind, double p1, double p2, rm_fluidchannel_section *plain,
    rm_fluidchannel_section_u *meas, double sd[3])
{
    memset(plain, 0, sizeof *plain);
    memset(meas, 0, sizeof *meas);
    sd[0] = 0.01 * p1;
    sd[1] = 0.0;
    if (strcmp(kind, "rect") == 0) {
        plain->kind = 0; plain->width = p1;
        meas->kind = 0; meas->width = m(p1, sd[0]);
    } else if (strcmp(kind, "trap") == 0) {
        plain->kind = 1; plain->bottom_width = p1; plain->side_slope = p2;
        sd[1] = 0.01 * (p2 > 0.0 ? p2 : 1.0);
        meas->kind = 1; meas->bottom_width = m(p1, sd[0]); meas->side_slope = m(p2, sd[1]);
    } else if (strcmp(kind, "tri") == 0) {
        plain->kind = 2; plain->side_slope = p1;
        meas->kind = 2; meas->side_slope = m(p1, sd[0]);
    } else {
        plain->kind = 3; plain->diameter = p1;
        meas->kind = 3; meas->diameter = m(p1, sd[0]);
    }
    /* A deviation in an unused field must be ignored. */
    if (meas->kind != 0) { meas->width.std_dev = 5.0; }
    if (meas->kind == 0) { meas->diameter.std_dev = 5.0; }
}

static void replay_row(const Entry *e, const char *kind, const double *nums)
{
    rm_fluidchannel_section plain_s;
    rm_fluidchannel_section_u meas_s;
    rm_fluidchannel_section_f32 plain_f;
    rm_fluidchannel_section_f32_u meas_f;
    double sd[3];
    float sdf[3];
    double plain = 0.0;
    double value = 0.0;
    double dev = 0.0;
    double grad[3];
    float plainf = 0.0F;
    float valuef = 0.0F;
    float devf = 0.0F;
    float gradf[3];
    int32_t note = -1;
    rm_measured_out out;
    rm_measured_out_f32 outf;
    const double depth = nums[2];
    fill_sections(kind, nums[0], nums[1], &plain_s, &meas_s, sd);
    sd[2] = 0.01 * depth;
    sdf[0] = (float)sd[0]; sdf[1] = (float)sd[1]; sdf[2] = (float)sd[2];
    plain_f.width = (float)plain_s.width; plain_f.bottom_width = (float)plain_s.bottom_width;
    plain_f.side_slope = (float)plain_s.side_slope; plain_f.diameter = (float)plain_s.diameter;
    plain_f.kind = plain_s.kind;
    memset(&meas_f, 0, sizeof meas_f);
    meas_f.kind = meas_s.kind;
    meas_f.width = mf((float)meas_s.width.value, (float)meas_s.width.std_dev);
    meas_f.bottom_width = mf((float)meas_s.bottom_width.value, (float)meas_s.bottom_width.std_dev);
    meas_f.side_slope = mf((float)meas_s.side_slope.value, (float)meas_s.side_slope.std_dev);
    meas_f.diameter = mf((float)meas_s.diameter.value, (float)meas_s.diameter.std_dev);
    CHECK(e->plain(&plain_s, depth, &plain, NULL) == 0);
    CHECK(e->prop(&plain_s, depth, sd, NULL, &value, &dev, &note, grad, NULL) == 0);
    CHECK(e->meas(&meas_s, m(depth, sd[2]), &out, NULL) == 0);
    CHECK(same_bits(out.value, plain) && same_bits(out.value, value));
    CHECK(same_bits(out.std_dev, dev));
    CHECK(out.note == note);
    CHECK(fabs(out.value - nums[6]) <= 1e-9 * (fabs(nums[6]) + 1e-12));
    CHECK(e->plain_f(&plain_f, (float)depth, &plainf, NULL) == 0);
    CHECK(e->prop_f(&plain_f, (float)depth, sdf, NULL, &valuef, &devf, &note, gradf, NULL) == 0);
    CHECK(e->meas_f(&meas_f, mf((float)depth, sdf[2]), &outf, NULL) == 0);
    CHECK(same_bits_f(outf.value, plainf) && same_bits_f(outf.std_dev, devf));
    /* Exact inputs: zero deviation, same nominal value. */
    meas_s.width.std_dev = meas_s.bottom_width.std_dev = meas_s.side_slope.std_dev = meas_s.diameter.std_dev = 0.0;
    CHECK(e->meas(&meas_s, m(depth, 0.0), &out, NULL) == 0);
    CHECK(out.std_dev == 0.0 && same_bits(out.value, plain) && out.note == 0);
}

/* Splits one tab-separated reference row: name, kind, then seven numbers. */
static int parse_row(char *line, char *name, char *kind, double *nums)
{
    char *save = line;
    char *end = NULL;
    size_t i;
    size_t n = strcspn(save, " \t\n");
    if (n == 0 || n > 63) {
        return 0;
    }
    memcpy(name, save, n);
    name[n] = '\0';
    save += n;
    save += strspn(save, " \t");
    n = strcspn(save, " \t\n");
    if (n == 0 || n > 15) {
        return 0;
    }
    memcpy(kind, save, n);
    kind[n] = '\0';
    save += n;
    for (i = 0; i < 7; ++i) {
        nums[i] = strtod(save, &end);
        if (end == save) {
            return 0;
        }
        save = end;
    }
    return 1;
}

static void replay(const char *path)
{
    char line[512];
    unsigned rows = 0;
    FILE *file = fopen(path, "r");
    CHECK(file != NULL);
    if (file == NULL) {
        return;
    }
    while (fgets(line, sizeof line, file) != NULL) {
        char name[64];
        char kind[16];
        double nums[7];
        size_t i;
        if (line[0] == '#' || !parse_row(line, name, kind, nums)) {
            continue;
        }
        for (i = 0; i < sizeof entries / sizeof entries[0]; ++i) {
            if (strcmp(entries[i].name, name) == 0) {
                replay_row(&entries[i], kind, nums);
                ++rows;
            }
        }
    }
    fclose(file);
    CHECK(rows >= 10);
}

/* One call of every argument shape: culvert, step, compound and numbers, both precisions. */
static void shapes(void)
{
    rm_fluidchannel_section_u s;
    rm_fluidchannel_section_f32_u sf;
    rm_fluidchannel_reach_u r;
    rm_fluidchannel_culvert_u c;
    rm_fluidchannel_culvert_f32_u cf;
    rm_fluidchannel_section ps;
    rm_fluidchannel_reach pr;
    rm_fluidchannel_culvert pc;
    rm_measured_out o;
    rm_measured_out_f32 of;
    double plain = 0.0;
    double v;
    double u;
    double sd[10];
    int32_t note;
    size_t i;
    memset(&s, 0, sizeof s); memset(&sf, 0, sizeof sf); memset(&r, 0, sizeof r);
    memset(&c, 0, sizeof c); memset(&cf, 0, sizeof cf);
    memset(&ps, 0, sizeof ps); memset(&pr, 0, sizeof pr); memset(&pc, 0, sizeof pc);
    ps.kind = 1; ps.bottom_width = 3.0; ps.side_slope = 1.5;
    s.kind = 1; s.bottom_width = m(3.0, 0.03); s.side_slope = m(1.5, 0.015);
    sf.kind = 1; sf.bottom_width = mf(3.0F, 0.03F); sf.side_slope = mf(1.5F, 0.015F);
    pr.discharge = 8.0; pr.n = 0.03; pr.slope = 0.001; pr.k = 1.0; pr.g = 9.81;
    r.discharge = m(8.0, 0.1); r.n = m(0.03, 0.001); r.slope = m(0.001, 0.0001); r.k = m(1.0, 0.0); r.g = m(9.81, 0.0);
    CHECK(rm_fluidchannel_specific_energy_u(&s, m(1.2, 0.01), m(8.0, 0.1), m(9.81, 0.0), &o, NULL) == 0);
    CHECK(rm_fluidchannel_specific_energy(&ps, 1.2, 8.0, 9.81, &plain, NULL) == 0 && same_bits(o.value, plain));
    CHECK(o.std_dev > 0.0 && o.note == 0);
    CHECK(rm_fluidchannel_specific_energy_f32_u(&sf, mf(1.2F, 0.01F), mf(8.0F, 0.1F), mf(9.81F, 0.0F), &of, NULL) == 0);
    CHECK(of.std_dev > 0.0F && of.note == 0);
    CHECK(rm_fluidchannel_standard_step_depth_u(&s, &r, m(1.0, 0.01), m(50.0, 0.5), &o, NULL) == 0);
    CHECK(rm_fluidchannel_standard_step_depth(&ps, &pr, 1.0, 50.0, &plain, NULL) == 0 && same_bits(o.value, plain));
    CHECK(o.std_dev > 0.0);
    pc.barrel = 1; pc.span = 2.0; pc.rise = 1.5; pc.length = 30.0; pc.n = 0.013; pc.entrance_loss = 0.5;
    c.barrel = 1; c.span = m(2.0, 0.02); c.rise = m(1.5, 0.015); c.length = m(30.0, 0.0); c.n = m(0.013, 0.0005); c.entrance_loss = m(0.5, 0.05);
    cf.barrel = 1; cf.span = mf(2.0F, 0.02F); cf.rise = mf(1.5F, 0.015F); cf.length = mf(30.0F, 0.0F); cf.n = mf(0.013F, 0.0005F); cf.entrance_loss = mf(0.5F, 0.05F);
    CHECK(rm_fluidchannel_culvert_full_flow_loss_u(&c, m(3.0, 0.1), m(1.0, 0.0), m(9.81, 0.0), &o, NULL) == 0);
    CHECK(rm_fluidchannel_culvert_full_flow_loss(&pc, 3.0, 1.0, 9.81, &plain, NULL) == 0 && same_bits(o.value, plain));
    CHECK(rm_fluidchannel_culvert_full_flow_loss_f32_u(&cf, mf(3.0F, 0.1F), mf(1.0F, 0.0F), mf(9.81F, 0.0F), &of, NULL) == 0);
    CHECK(of.std_dev > 0.0F);
    CHECK(rm_fluidchannel_compound_flow_area_u(m(4.0, 0.04), m(1.0, 0.0), m(1.0, 0.0), m(2.0, 0.0), m(2.0, 0.0), m(0.5, 0.01), &o, NULL) == 0);
    CHECK(rm_fluidchannel_compound_flow_area(4.0, 1.0, 1.0, 2.0, 2.0, 0.5, &plain, NULL) == 0 && same_bits(o.value, plain));
    CHECK(rm_fluidchannel_compound_flow_area_f32_u(mf(4.0F, 0.04F), mf(1.0F, 0.0F), mf(1.0F, 0.0F), mf(2.0F, 0.0F), mf(2.0F, 0.0F), mf(0.5F, 0.01F), &of, NULL) == 0);
    CHECK(rm_fluidchannel_rectangular_weir_discharge_u(m(2.0, 0.02), m(0.3, 0.003), m(0.6, 0.0), m(9.81, 0.0), &o, NULL) == 0);
    /* The result of the measured call equals the array call with independent inputs. */
    for (i = 0; i < 10; ++i) { sd[i] = 0.0; }
    sd[0] = 0.02; sd[1] = 0.003;
    CHECK(rm_fluidchannel_rectangular_weir_discharge_propagate(2.0, 0.3, 0.6, 9.81, sd, NULL, &v, &u, &note, NULL, NULL) == 0);
    CHECK(same_bits(o.value, v) && same_bits(o.std_dev, u) && o.note == note);
}

static void notes(void)
{
    rm_measured_out o;
    const char *text;
    CHECK(rm_fluidchannel_rectangular_weir_discharge_u(m(2.0, 0.02), m(0.3, 0.003), m(0.6, 0.0), m(9.81, 0.0), &o, NULL) == 0);
    CHECK(o.note == 0 && isfinite(o.value) && isfinite(o.std_dev));
    CHECK(strcmp(rm_fluidchannel_note_text(o.note), "no note") == 0);
    /* A wide head deviation reaches the limit: a warning, status zero, note kind 1 + 256 * (2). */
    CHECK(rm_fluidchannel_rectangular_weir_discharge_u(m(2.0, 0.02), m(0.3, 0.2), m(0.6, 0.0), m(9.81, 0.0), &o, NULL) == 0);
    CHECK(o.note == 1 + 256 * 2);
    CHECK(isfinite(o.value) && isfinite(o.std_dev) && o.std_dev > 0.0);
    text = rm_fluidchannel_note_text(o.note);
    CHECK(strstr(text, "near_limit") != NULL && strstr(text, "input 2") != NULL);
    CHECK(rm_fluidchannel_note_text(o.note) == text); /* static storage */
    CHECK(strstr(rm_fluidchannel_note_text(2 + 256 * 3), "unavailable") != NULL);
    CHECK(strstr(rm_fluidchannel_note_text(2 + 256 * 3), "input 3") != NULL);
    CHECK(strstr(rm_fluidchannel_note_text(-1), "unknown") != NULL);
}

static void failures(void)
{
    rm_measured_out o;
    rm_measured_out_f32 of;
    rm_fluidchannel_error_detail d;
    rm_fluidchannel_section_u s;
    int32_t status;
    double bad[3];
    size_t i;
    bad[0] = -0.1; bad[1] = INFINITY; bad[2] = NAN;
    for (i = 0; i < 3; ++i) {
        o.value = o.std_dev = SENTINEL; o.note = -5;
        status = rm_fluidchannel_rectangular_weir_discharge_u(m(2.0, 0.02), m(0.3, bad[i]), m(0.6, 0.0), m(9.81, 0.0), &o, &d);
        CHECK(status == 1 + 256 * 2); /* invalid_input at the head parameter */
        CHECK(strcmp(d.field, "std_dev") == 0 && d.code == status);
        CHECK(o.value == SENTINEL && o.std_dev == SENTINEL && o.note == -5);
    }
    o.value = o.std_dev = SENTINEL; o.note = -5;
    status = rm_fluidchannel_rectangular_weir_discharge_u(m(-2.0, 0.02), m(0.3, 0.0), m(0.6, 0.0), m(9.81, 0.0), &o, &d);
    CHECK(status != 0 && (status & 255) <= 2 && (status >> 8) == 1);
    CHECK(o.value == SENTINEL && o.std_dev == SENTINEL && o.note == -5);
    CHECK((rm_fluidchannel_rectangular_weir_discharge_u(m(2.0, 0.0), m(0.3, 0.0), m(0.6, 0.0), m(9.81, 0.0), NULL, NULL) & 255) == 5);
    memset(&s, 0, sizeof s);
    s.kind = 0; s.width = m(2.0, 0.0);
    status = rm_fluidchannel_flow_area_u(NULL, m(1.0, 0.0), &o, NULL);
    CHECK((status & 255) == 5 && (status >> 8) == 1 && o.note == -5);
    status = rm_fluidchannel_flow_area_u(&s, m(1.0, 0.0), NULL, NULL);
    CHECK((status & 255) == 5 && (status >> 8) == 3);
    s.width = m(2.0, -1.0);
    status = rm_fluidchannel_flow_area_u(&s, m(1.0, 0.0), &o, &d);
    CHECK((status & 255) == 1 && (status >> 8) == 1 && strcmp(d.field, "std_dev") == 0 && o.note == -5);
    s.width = m(2.0, 0.0);
    s.kind = 9;
    status = rm_fluidchannel_flow_area_u(&s, m(1.0, 0.0), &o, NULL);
    CHECK(status != 0 && o.note == -5);
    s.kind = 0;
    s.width = m(2.0, 0.0);
    status = rm_fluidchannel_flow_area_u(&s, m(-1.0, 0.0), &o, NULL);
    CHECK(status != 0 && o.value == SENTINEL);
    of.value = of.std_dev = (float)SENTINEL; of.note = -5;
    status = rm_fluidchannel_rectangular_weir_discharge_f32_u(mf(2.0F, 0.0F), mf(0.3F, -1.0F), mf(0.6F, 0.0F), mf(9.81F, 0.0F), &of, NULL);
    CHECK(status == 1 + 256 * 2 && of.note == -5 && of.value == (float)SENTINEL);
}

static void *worker(void *arg)
{
    int *bad = (int *)arg;
    int i;
    for (i = 0; i < 2000; ++i) {
        rm_measured_out o;
        rm_measured_out_f32 of;
        rm_fluidchannel_error_detail d;
        if (rm_fluidchannel_rectangular_weir_discharge_u(m(2.0, 0.02), m(0.3, 0.003), m(0.6, 0.0), m(9.81, 0.0), &o, NULL) != 0 || o.note != 0) { *bad = 1; }
        if (rm_fluidchannel_rectangular_weir_discharge_u(m(2.0, 0.02), m(0.3, 0.2), m(0.6, 0.0), m(9.81, 0.0), &o, NULL) != 0 || o.note != 1 + 256 * 2) { *bad = 1; }
        if (strstr(rm_fluidchannel_note_text(o.note), "input 2") == NULL) { *bad = 1; }
        if (rm_fluidchannel_rectangular_weir_discharge_f32_u(mf(2.0F, 0.02F), mf(0.3F, 0.003F), mf(0.6F, 0.0F), mf(9.81F, 0.0F), &of, NULL) != 0 || of.note != 0) { *bad = 1; }
        if (rm_fluidchannel_rectangular_weir_discharge_u(m(2.0, 0.02), m(0.3, -1.0), m(0.6, 0.0), m(9.81, 0.0), &o, &d) != 1 + 256 * 2 || strcmp(d.field, "std_dev") != 0) { *bad = 1; }
    }
    return NULL;
}

static void threads(void)
{
    pthread_t id[4];
    int bad[4] = { 0, 0, 0, 0 };
    int i;
    for (i = 0; i < 4; ++i) {
        CHECK(pthread_create(&id[i], NULL, worker, &bad[i]) == 0);
    }
    for (i = 0; i < 4; ++i) {
        pthread_join(id[i], NULL);
        CHECK(bad[i] == 0);
    }
}

int main(int argc, char **argv)
{
    layout();
    shapes();
    notes();
    failures();
    threads();
    if (argc > 1) {
        replay(argv[1]);
    }
    if (failed) {
        return 1;
    }
    printf("ok: %u checks\n", checks);
    return 0;
}
