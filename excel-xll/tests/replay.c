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
static int parse_bits(char *text, double *values, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t count = 0; char *token = strtok(text, ",");
    while (token != NULL) {
        if (count == capacity || strlen(token) != 16 || strspn(token, "0123456789abcdef") != 16) { return -1; }
        char *end = NULL; errno = 0; uint64_t bits = strtoull(token, &end, 16);
        if (errno != 0 || *end != '\0') { return -1; }
        memcpy(&values[count], &bits, sizeof(bits)); ++count; token = strtok(NULL, ",");
    }
    return (int)count;
}
#define REPLAY_SECTION &input, a[5]
#define REPLAY_LOSS &input, a[7], a[8], a[9]
#define REPLAY_HEAD REPLAY_LOSS, a[10], a[11]
#define REPLAY_S2 &input, a[5], a[6]
#define REPLAY_S3 REPLAY_S2, a[7]
#define REPLAY_S4 REPLAY_S3, a[8]
#define REPLAY_S6 REPLAY_S4, a[9], a[10]
#define REPLAY_STEP REPLAY_S6, a[11]
#define REPLAY_DIRECT &input, a[5], a[6], a[7], a[8], a[9], &pair, a[12]
#define REPLAY_WEIR a[0], a[1], a[2], a[3]
#define CORE_SECTION &section, a[5]
#define CORE_S2 &section, a[5], a[6]
#define CORE_S3 CORE_S2, a[7]
#define CORE_S4 CORE_S3, a[8]
#define CORE_S6 CORE_S4, a[9], a[10]
#define CORE_STEP &section, &reach, a[10], a[11]
#define CORE_DIRECT &section, &reach, a[10], a[11], (uint32_t)a[12]
#define CORE_LOSS &culvert, a[7], a[8], a[9]
#define CORE_HEAD CORE_LOSS, a[10], a[11]
#define CORE_WEIR REPLAY_WEIR
static const XLOPER12 *invoke(HMODULE module, const char *name, double *a, double *c_value, int32_t *c_status) {
    XLOPER12 cells[7] = {0}; XLOPER12 input = {.xltype = xltypeMulti};
    XLOPER12 depths[2] = {0}; XLOPER12 pair = {.xltype = xltypeMulti};
    int culvert_input = strncmp(name, "culvert_", 8) == 0;
    input.val.array.lparray = cells; input.val.array.rows = 1; input.val.array.columns = culvert_input != 0 ? 7 : 5;
    for (size_t i = 0; i < 7; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = a[i]; }
    pair.val.array.lparray = depths; pair.val.array.rows = 2; pair.val.array.columns = 1;
    for (size_t i = 0; i < 2; ++i) { depths[i].xltype = xltypeNum; depths[i].val.num = a[10 + i]; }
    rm_fluidchannel_section section = {a[0], a[1], a[2], a[3], (int32_t)a[4]};
    rm_fluidchannel_culvert culvert = {a[0], a[1], a[2], a[3], a[4], a[5], (int32_t)a[6]};
    rm_fluidchannel_reach reach = {a[5], a[6], a[7], a[8], a[9]};
#define UDF(fn, id, shape, help) \
    if (strcmp(name, #fn) == 0) { \
        XLOPER12 *(WINAPI *call)(ARGS_##shape) = NULL; FARPROC address = GetProcAddress(module, "xll_" #fn); \
        memcpy((void *)&call, (const void *)&address, sizeof(call)); \
        if (call == NULL) { return NULL; } \
        *c_status = rm_fluidchannel_##fn(CORE_##shape, c_value, NULL); return call(REPLAY_##shape); }
#include "udf_list.h"
#undef UDF
    return NULL;
}
static int replay_row(HMODULE module, char **f, unsigned *success) {
    char *end = NULL; unsigned long id = strtoul(f[2], &end, 10);
    if (*end != '\0') { return 1; }
    if (id >= sizeof(required_exports) / sizeof(required_exports[0])) { return 2; }
    double args[32] = {0}; double expected[1] = {0};
    int count = parse_bits(f[4], args, 32); int outputs = parse_bits(f[5], expected, 1);
    long status = strtol(f[6], &end, 10);
    if (*end != '\0' || count < 0 || outputs < 0 || (status == 0 ? outputs != 1 : outputs != 0)) { return 1; }
    double c_value = 0; int32_t c_status = 0;
    const XLOPER12 *answer = invoke(module, required_exports[id], args, &c_value, &c_status);
    if (answer == NULL) { return 1; }
    if (status == 0) {
        if (c_status != 0 || same_bits(answer, c_value) == 0 || same_bits(answer, expected[0]) == 0) { return 1; }
        ++success[id]; return 0;
    }
    int kind = (int)(status % 256); int error = kind == 1 || kind == 3 ? xlerrNum : xlerrValue;
    return answer->xltype != xltypeErr || answer->val.err != error;
}
static int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char line[16384]; unsigned success[27] = {0}; unsigned count = 0; unsigned tested = 0;
    unsigned skipped = 0; unsigned differences = 0; unsigned expected = 0; int ended = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { ended = sscanf(line, "END %u", &expected) == 1; break; }
        char *fields[8] = {0}; size_t n = 0; char *token = strtok(line, "\t\r\n");
        while (token != NULL && n < 8) { fields[n++] = token; token = strtok(NULL, "\t\r\n"); }
        ++count;
        int outcome = 1;
        if (n == 8 && token == NULL && strcmp(fields[0], "R") == 0) {
            if (strcmp(fields[1], "f32") == 0) { continue; }
            if (strcmp(fields[1], "f64") == 0) { outcome = replay_row(module, fields, success); }
        }
        if (outcome == 2) { ++skipped; continue; }
        ++tested;
        if (outcome != 0 && differences++ < 10) { (void)fprintf(stderr, "replay difference row %u: %s\n", count, n > 3 ? fields[3] : "malformed"); }
    }
    if (ended == 0 || count != expected || fgetc(file) != EOF || ferror(file) != 0) { ++differences; }
    (void)fclose(file);
    for (size_t i = 0; i < 27; ++i) { if (success[i] == 0) { (void)fprintf(stderr, "no successful replay: %s\n", required_exports[i]); ++differences; } }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u total R lines, %u differences\n", tested, skipped, count, differences);
    return differences == 0 ? 0 : 1;
}
