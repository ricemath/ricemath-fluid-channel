#include "replay.h"
#include "xll_abi.h"
#include "ricemath_fluidchannel.h"
#include "ricemath_fluid_channel_uncertain.h"
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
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
/* Functions of the later rows: the fixture id, the name and the number of arguments. */
static const struct { const char *name; unsigned id; int length; } extra_exports[] = {
    {"standard_step_profile", 33, 14}, {"culvert_full_flow_discharge", 27, 10}, {"culvert_outlet_control_discharge", 28, 12},
    {"minimum_specific_energy", 29, 7}, {"energy_discharge", 30, 8}, {"max_discharge_at_energy", 31, 7},
    {"profile_class", 32, 11}, {"manning_roughness", 34, 9}, {"chezy_coefficient", 35, 8},
    {"mean_boundary_shear_stress", 36, 9}, {"trapezoidal_weir_discharge", 37, 5},
    {"trapezoidal_weir_head", 38, 5}, {"v_notch_weir_head", 39, 4},
};
#define EXTRA_COUNT (sizeof(extra_exports) / sizeof(extra_exports[0]))
#define ID_LIMIT 40
/* Uncertain forms: each UDF is compared with the C call on the same inputs, and one bad deviation must give an error. */
static void make_range(XLOPER12 *range, XLOPER12 *cells, const double *values, int32_t length) {
    range->xltype = xltypeMulti; range->val.array.lparray = cells; range->val.array.rows = 1; range->val.array.columns = length;
    for (int32_t i = 0; i < length; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
}
static int ucase_check(const char *name, int bad, int32_t status, const rm_measured_out *out, const XLOPER12 *answer) {
    if (bad != 0) {
        if (status == 0 || answer->xltype != xltypeErr) { (void)fprintf(stderr, "uncertain %s: bad deviation not an error\n", name); return 1; }
        return 0;
    }
    if (status != 0 || answer->xltype != xltypeMulti || answer->val.array.rows != 1 || answer->val.array.columns != 3) {
        (void)fprintf(stderr, "uncertain %s: status %d, type %u\n", name, (int)status, (unsigned)answer->xltype); return 1;
    }
    const XLOPER12 *cells = answer->val.array.lparray; const double expected[2] = {out->value, out->std_dev};
    for (size_t i = 0; i < 2; ++i) {
        uint64_t got_bits = 0; uint64_t want_bits = 0;
        memcpy(&got_bits, &cells[i].val.num, sizeof(got_bits)); memcpy(&want_bits, &expected[i], sizeof(want_bits));
        if (cells[i].xltype != xltypeNum || got_bits != want_bits) {
            (void)fprintf(stderr, "uncertain %s: cell %u differs\n", name, (unsigned)i); return 1;
        }
    }
    const char *note = rm_fluidchannel_note_text(out->note); const XCHAR *text = cells[2].val.str;
    if (cells[2].xltype != xltypeStr || text[0] != strlen(note)) { (void)fprintf(stderr, "uncertain %s: note differs\n", name); return 1; }
    for (size_t i = 0; i < strlen(note); ++i) { if (text[i + 1] != (unsigned char)note[i]) { return 1; } }
    return 0;
}
#include "uncertain_cases.h"
int xll_uncertain_replay(HMODULE module) {
    int failures = uncertain_cases(module);
    (void)printf("XLL uncertain forms: %d failures\n", failures);
    return failures;
}
int xll_replay_coverage(HMODULE module) {
    int failures = 0;
    static const char *const symbols[] = {
#define UDF(fn, id, shape, help) "xll_" #fn,
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(required_exports) / sizeof(required_exports[0]); ++i) {
        char symbol[128]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", required_exports[i]);
        int found = 0;
        for (size_t j = 0; j < sizeof(symbols) / sizeof(symbols[0]); ++j) { if (strcmp(symbols[j], symbol) == 0) { found = 1; } }
        if (found == 0 || GetProcAddress(module, symbol) == NULL) {
            (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_%s\n", required_exports[i]); ++failures;
        }
    }
    for (size_t i = 0; i < EXTRA_COUNT; ++i) {
        char symbol[128]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", extra_exports[i].name);
        if (GetProcAddress(module, symbol) == NULL) {
            (void)fprintf(stderr, "missing UDF row: rm_fluidchannel_%s\n", extra_exports[i].name); ++failures;
        }
    }
    return failures;
}
static int same_bits(const XLOPER12 *answer, double expected) {
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits, &answer->val.num, sizeof(actual_bits)); memcpy(&expected_bits, &expected, sizeof(expected_bits));
    return answer->xltype == xltypeNum && actual_bits == expected_bits;
}
static int parse_bits(char *text, double *values, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t count = 0; const char *token = strtok(text, ",");
    while (token != NULL) {
        if (count == capacity || strlen(token) != 16 || strspn(token, "0123456789abcdef") != 16) { return -1; }
        char *end = NULL; errno = 0; uint64_t bits = strtoull(token, &end, 16);
        if (errno != 0 || *end != '\0') { return -1; }
        memcpy(&values[count], &bits, sizeof(bits)); ++count; token = strtok(NULL, ",");
    }
    return (int)count;
}
#define REPLAY_SECTION &ctx->input, a[5]
#define REPLAY_LOSS &ctx->input, a[7], a[8], a[9]
#define REPLAY_HEAD REPLAY_LOSS, a[10], a[11]
#define REPLAY_S2 &ctx->input, a[5], a[6]
#define REPLAY_S3 REPLAY_S2, a[7]
#define REPLAY_S4 REPLAY_S3, a[8]
#define REPLAY_S6 REPLAY_S4, a[9], a[10]
#define REPLAY_STEP REPLAY_S6, a[11]
#define REPLAY_DIRECT &ctx->input, a[5], a[6], a[7], a[8], a[9], &ctx->pair, a[12]
#define REPLAY_PROFILE &ctx->input, a[5], a[6], a[7], a[8], a[9], a[10], &ctx->stations
#define REPLAY_WEIR a[0], a[1], a[2], a[3]
#define REPLAY_WEIR5 a[0], a[1], a[2], a[3], a[4]
#define CORE_SECTION &ctx->section, a[5]
#define CORE_S2 &ctx->section, a[5], a[6]
#define CORE_S3 CORE_S2, a[7]
#define CORE_S4 CORE_S3, a[8]
#define CORE_S6 CORE_S4, a[9], a[10]
#define CORE_STEP &ctx->section, &ctx->reach, a[10], a[11]
#define CORE_DIRECT &ctx->section, &ctx->reach, a[10], a[11], (uint32_t)a[12]
#define CORE_LOSS &ctx->culvert, a[7], a[8], a[9]
#define CORE_HEAD CORE_LOSS, a[10], a[11]
#define CORE_PROFILE &ctx->section, &ctx->reach, a[10], ctx->station_value, 1, 1
#define CORE_WEIR REPLAY_WEIR
#define CORE_WEIR5 REPLAY_WEIR5
typedef struct {
    XLOPER12 cells[7]; XLOPER12 input; XLOPER12 depths[2]; XLOPER12 pair;
    XLOPER12 station_cells[1]; XLOPER12 stations; double station_value[1];
    rm_fluidchannel_section section; rm_fluidchannel_culvert culvert; rm_fluidchannel_reach reach;
} ReplayInput;
static void prepare(ReplayInput *ctx, const double *a, int32_t length) {
    ctx->input.xltype = xltypeMulti; ctx->input.val.array.lparray = ctx->cells;
    ctx->input.val.array.rows = 1; ctx->input.val.array.columns = length;
    for (size_t i = 0; i < 7; ++i) { ctx->cells[i].xltype = xltypeNum; ctx->cells[i].val.num = a[i]; }
    ctx->pair.xltype = xltypeMulti; ctx->pair.val.array.lparray = ctx->depths;
    ctx->pair.val.array.rows = 2; ctx->pair.val.array.columns = 1;
    for (size_t i = 0; i < 2; ++i) { ctx->depths[i].xltype = xltypeNum; ctx->depths[i].val.num = a[10 + i]; }
    ctx->section = (rm_fluidchannel_section){a[0], a[1], a[2], a[3], (int32_t)a[4]};
    ctx->culvert = (rm_fluidchannel_culvert){a[0], a[1], a[2], a[3], a[4], a[5], (int32_t)a[6]};
    ctx->reach = (rm_fluidchannel_reach){a[5], a[6], a[7], a[8], a[9]};
    ctx->station_value[0] = a[11];
    ctx->station_cells[0].xltype = xltypeNum; ctx->station_cells[0].val.num = a[11];
    ctx->stations.xltype = xltypeMulti; ctx->stations.val.array.lparray = ctx->station_cells;
    ctx->stations.val.array.rows = 1; ctx->stations.val.array.columns = 1;
}
#define UDF(fn, id, shape, help) \
    static XLOPER12 invoke_##fn(HMODULE module, ReplayInput *ctx, double *a, double *value, int32_t *status) { \
        XLOPER12 *(WINAPI *call)(ARGS_##shape) = NULL; FARPROC address = GetProcAddress(module, "xll_" #fn); \
        memcpy((void *)&call, (const void *)&address, sizeof(call)); \
        if (call == NULL) { return (XLOPER12){.xltype = 0}; } \
        (void)ctx; if (*status == 0) { *status = rm_fluidchannel_##fn(CORE_##shape, value, NULL); } \
        const XLOPER12 *raw = call(REPLAY_##shape); XLOPER12 copy = {.xltype = raw->xltype}; \
        if (raw->xltype == xltypeNum) { copy.val.num = raw->val.num; } \
        else if (raw->xltype == xltypeMulti) { copy.xltype = xltypeNum; copy.val.num = raw->val.array.lparray[0].val.num; } \
        else { copy.val.err = raw->val.err; } return copy; }
#include "udf_list.h"
#undef UDF
/* The profile class gives an integer in the C library and the same number in the UDF. */
static XLOPER12 invoke_class(HMODULE module, ReplayInput *ctx, double *a, double *value, int32_t *status) {
    XLOPER12 *(WINAPI *call)(ARGS_S6) = NULL; FARPROC address = GetProcAddress(module, "xll_profile_class");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { return (XLOPER12){.xltype = 0}; }
    int32_t kind = 0;
    if (*status == 0) { *status = rm_fluidchannel_profile_class(CORE_S6, &kind, NULL); *value = (double)kind; }
    const XLOPER12 *raw = call(REPLAY_S6); XLOPER12 copy = {.xltype = raw->xltype};
    if (raw->xltype == xltypeNum) { copy.val.num = raw->val.num; } else { copy.val.err = raw->val.err; } return copy;
}
static XLOPER12 invoke(HMODULE module, const char *name, double *a, double *value, int32_t *status) {
    static ReplayInput ctx; prepare(&ctx, a, strncmp(name, "culvert_", 8) == 0 ? 7 : 5);
    if (strcmp(name, "profile_class") == 0) { return invoke_class(module, &ctx, a, value, status); }
    static const struct { const char *name; XLOPER12 (*call)(HMODULE, ReplayInput *, double *, double *, int32_t *); } calls[] = {
#define UDF(fn, id, shape, help) {#fn, invoke_##fn},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(calls) / sizeof(calls[0]); ++i) {
        if (strcmp(name, calls[i].name) == 0) { return calls[i].call(module, &ctx, a, value, status); }
    }
    return (XLOPER12){.xltype = 0};
}
static const int required_lengths[] = {9, 8, 9, 9, 8, 9, 11, 12, 13, 10, 12, 6, 6, 6, 6, 6, 8, 7, 8, 8, 8, 8, 8, 4, 4, 4, 4};
_Static_assert(sizeof(required_lengths) / sizeof(required_lengths[0]) == sizeof(required_exports) / sizeof(required_exports[0]),
               "one length per required export");

/* Looks up the export name and argument count for a numeric id; returns NULL when the id is unknown. */
static const char *find_export(unsigned long id, int *length) {
    if (id < sizeof(required_exports) / sizeof(required_exports[0])) { *length = required_lengths[id]; return required_exports[id]; }
    for (size_t i = 0; i < EXTRA_COUNT; ++i) {
        if (extra_exports[i].id == id) { *length = extra_exports[i].length; return extra_exports[i].name; }
    }
    return NULL;
}

/* Checks a row whose C call succeeded: the UDF answer must match the C value and the expected bits. */
static int replay_success(const XLOPER12 *answer, double c_value, int32_t c_status, double expected,
                          unsigned *success, unsigned long id) {
    if (c_status != 0 || same_bits(answer, c_value) == 0 || same_bits(answer, expected) == 0) { return 1; }
    ++success[id];
    return 0;
}
/* Checks a row whose C call failed: the UDF must return the Excel error that matches the status. */
static int replay_error(const XLOPER12 *answer, long status) {
    int kind = (int)(status % 256);
    int error = kind == 1 || kind == 3 ? xlerrNum : xlerrValue;
    return answer->xltype != xltypeErr || answer->val.err != error;
}

/* Standard step profile rows: a[11] is the station count m (1 to 32), a[12..] the m stations, and the
 * m depths come back as a column. The UDF answer is compared cell by cell with the C library and the bits. */
static int replay_profile_row(HMODULE module, char **f, unsigned *success) {
    XLOPER12 *(WINAPI *call)(ARGS_PROFILE) = NULL; FARPROC address = GetProcAddress(module, "xll_standard_step_profile");
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    double a[32] = {0}; double expected[32] = {0};
    int count = parse_bits(f[4], a, 32); int outputs = parse_bits(f[5], expected, 32);
    char *end = NULL; long status = strtol(f[6], &end, 10);
    if (call == NULL || *end != '\0' || count < 12 || a[11] < 1 || a[11] > 32) { return 1; }
    size_t n = (size_t)a[11];
    if (count < (int)(12 + n) || outputs != (status == 0 ? (int)n : 0)) { return 1; }
    ReplayInput ctx; prepare(&ctx, a, 14);
    XLOPER12 station_cells[32]; XLOPER12 stations = {.xltype = xltypeMulti};
    stations.val.array.lparray = station_cells; stations.val.array.rows = (int32_t)n; stations.val.array.columns = 1;
    for (size_t i = 0; i < n; ++i) { station_cells[i].xltype = xltypeNum; station_cells[i].val.num = a[12 + i]; }
    const XLOPER12 *answer = call(&ctx.input, a[5], a[6], a[7], a[8], a[9], a[10], &stations);
    if (answer->xltype == 0) { return 1; }
    if (status != 0) { return replay_error(answer, status); }
    rm_fluidchannel_section section = {a[0], a[1], a[2], a[3], (int32_t)a[4]};
    rm_fluidchannel_reach reach = {a[5], a[6], a[7], a[8], a[9]};
    double c_values[32] = {0};
    int32_t dbg = rm_fluidchannel_standard_step_profile(&section, &reach, a[10], a + 12, n, n, c_values, NULL);
    (void)fprintf(stderr, "DBG c=%d type=%d rows=%d cols=%d n=%u\n", (int)dbg, (int)answer->xltype, (int)answer->val.array.rows, (int)answer->val.array.columns, (unsigned)n);
    if (dbg != 0) { return 1; }
    if (answer->xltype != xltypeMulti || answer->val.array.rows != (int32_t)n || answer->val.array.columns != 1) { return 1; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &answer->val.array.lparray[i];
        if (same_bits(cell, c_values[i]) == 0 || same_bits(cell, expected[i]) == 0) { return 1; }
    }
    ++success[33];
    return 0;
}
static int replay_row(HMODULE module, char **f, unsigned *success) {
    char *end = NULL; unsigned long id = strtoul(f[2], &end, 10);
    if (*end != '\0') { return 1; }
    if (id == 33) { return replay_profile_row(module, f, success); }
    int length = 0;
    const char *name = find_export(id, &length);
    if (name == NULL) { return 2; }
    double args[32] = {0}; double expected[1] = {0};
    int count = parse_bits(f[4], args, 32); int outputs = parse_bits(f[5], expected, 1);
    long status = strtol(f[6], &end, 10);
    if (*end != '\0' || count != length || outputs < 0 || (status == 0 ? outputs != 1 : outputs != 0)) { return 1; }
    double c_value = 0; int32_t c_status = (int32_t)status;
    XLOPER12 result_value = invoke(module, name, args, &c_value, &c_status);
    const XLOPER12 *answer = &result_value;
    /* The profile UDF returns a one-cell array for one station; compare that cell with the C value. */
    if (id == 33 && answer->xltype == xltypeMulti && answer->val.array.rows == 1 && answer->val.array.columns == 1) {
        answer = &answer->val.array.lparray[0];
    }
    if (answer->xltype == 0) { return 1; }
    /* The result stream holds the profile class as a zero-based index; the C library gives 1 to 12. */
    if (id == 32 && status == 0) { expected[0] += 1; }
    if (status == 0) { return replay_success(answer, c_value, c_status, expected[0], success, id); }
    return replay_error(answer, status);
}
static int replay_line(HMODULE module, char *line, unsigned *success) {
    char *fields[8] = {0}; size_t n = 0; char *token = strtok(line, "\t\r\n");
    while (token != NULL && n < 8) { fields[n++] = token; token = strtok(NULL, "\t\r\n"); }
    if (n != 8 || token != NULL || strcmp(fields[0], "R") != 0) { return 1; }
    if (strcmp(fields[1], "f32") == 0) { return 3; }
    if (strcmp(fields[1], "f64") != 0) { return 1; }
    return replay_row(module, fields, success);
}
static unsigned missing_extra_replays(const unsigned *success) {
    unsigned missing = 0;
    for (size_t i = 0; i < EXTRA_COUNT; ++i) {
        if (success[extra_exports[i].id] == 0) { (void)fprintf(stderr, "no successful replay: %s\n", extra_exports[i].name); ++missing; }
    }
    return missing;
}
int xll_replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char line[16384]; unsigned success[ID_LIMIT] = {0}; unsigned count = 0; unsigned tested = 0;
    unsigned skipped = 0; unsigned differences = 0; unsigned expected = 0; int ended = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { char *end = NULL; errno = 0; unsigned long total = strtoul(line + 4, &end, 10);
            expected = (unsigned)total; ended = errno == 0 && end != line + 4 && strspn(end, "\r\n") == strlen(end); break; }
        ++count; int outcome = replay_line(module, line, success);
        if (outcome == 3) { continue; }
        if (outcome == 2) { ++skipped; continue; }
        ++tested;
        if (outcome != 0 && differences++ < 10) { (void)fprintf(stderr, "replay difference row %u: %s\n", count, "mismatched result"); }
    }
    if (ended == 0 || count != expected || fgetc(file) != EOF || ferror(file) != 0) { ++differences; }
    (void)fclose(file);
    for (size_t i = 0; i < 27; ++i) { if (success[i] == 0) { (void)fprintf(stderr, "no successful replay: %s\n", required_exports[i]); ++differences; } }
    differences += missing_extra_replays(success);
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u total R lines, %u differences\n", tested, skipped, count, differences);
    return differences == 0 ? 0 : 1;
}
