#include "replay.h"
#include <stddef.h>
#include <stdlib.h>
#include "xll_abi.h"
#include "ricemath_fluidchannel.h"
#include "ricemath_fluidchannel_expansion.h" // IWYU pragma: keep
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <stdint.h>

static int docs_number(char *line, size_t capacity, const char *name, const XLOPER12 *answer) {
    if (answer == NULL || answer->xltype != xltypeNum) {
        (void)fprintf(stderr, "document example: %s did not return a number\n", name);
        return 1;
    }
    (void)snprintf(line, capacity, "%s = %.12g", name, answer->val.num);
    (void)puts(line);
    return 0;
}
static int docs_example(HMODULE module, char lines[4][128]) {
    XLOPER12 *(WINAPI *area)(XLOPER12 *, double) = NULL;
    XLOPER12 *(WINAPI *energy)(XLOPER12 *, double, double, double) = NULL;
    XLOPER12 *(WINAPI *weir)(double, double, double, double) = NULL;
    FARPROC address = GetProcAddress(module, "xll_flow_area");
    memcpy((void *)&area, (const void *)&address, sizeof(area));
    address = GetProcAddress(module, "xll_specific_energy");
    memcpy((void *)&energy, (const void *)&address, sizeof(energy));
    address = GetProcAddress(module, "xll_rectangular_weir_discharge");
    memcpy((void *)&weir, (const void *)&address, sizeof(weir));
    if (area == NULL || energy == NULL || weir == NULL) {
        (void)fprintf(stderr, "document example: missing export\n"); return 1;
    }
    XLOPER12 cells[5] = {0}; XLOPER12 section = {.xltype = xltypeMulti};
    section.val.array.lparray = cells; section.val.array.rows = 1; section.val.array.columns = 5;
    for (size_t i = 0; i < 5; ++i) { cells[i].xltype = xltypeNum; }
    cells[0].val.num = 3;
    int failed = docs_number(lines[0], sizeof(lines[0]), "FLUIDCHANNEL.FLOW_AREA", area(&section, 1));
    failed |= docs_number(lines[1], sizeof(lines[1]), "FLUIDCHANNEL.SPECIFIC_ENERGY", energy(&section, 1, 2, 9.81));
    failed |= docs_number(lines[2], sizeof(lines[2]), "FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE", weir(2, .5, .62, 9.81));
    const XLOPER12 *answer = area(&section, -1);
    if (answer == NULL || answer->xltype != xltypeErr || answer->val.err != xlerrNum) {
        (void)fprintf(stderr, "document example: negative depth did not return #NUM!\n"); return 1;
    }
    (void)snprintf(lines[3], sizeof(lines[3]), "FLUIDCHANNEL.FLOW_AREA (depth -1) = #NUM!");
    (void)puts(lines[3]); return failed;
}
typedef struct {
    char expected[4][128];
    unsigned number;
    unsigned example_line;
    int state;
    int difference;
} DocsBlock;
static void docs_line(DocsBlock *block, const char *line) {
    if (block->state == 0) {
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) { block->state = 1; }
        return;
    }
    if (block->state == 1) {
        if (strcmp(line, "```text") == 0) { block->state = 2; }
        else if (line[0] != '\0') { block->state = -1; }
        return;
    }
    if (block->state != 2) { return; }
    if (strcmp(line, "```") == 0) { block->state = 3; return; }
    const char *expected = block->example_line < 4 ? block->expected[block->example_line] : "<end of example>";
    if (block->difference == 0 && strcmp(line, expected) != 0) {
        (void)fprintf(stderr, "docs/excel-xll.md:%u: first differing example line\nexpected: %s\nactual:   %s\n",
                      block->number, expected, line);
        block->difference = 1;
    }
    ++block->example_line;
}
static int xll_docs(HMODULE module) {
    static const char *const names[] = {
#define UDF(fn, id, shape, help) "`FLUIDCHANNEL." #id "`",
#include "udf_list.h"
#undef UDF
    };
    unsigned found[sizeof(names) / sizeof(names[0])] = {0};
    DocsBlock block = {0};
    int failed = docs_example(module, block.expected);
    FILE *document = fopen("docs/excel-xll.md", "r");
    if (document == NULL) { (void)fprintf(stderr, "document check: cannot open docs/excel-xll.md\n"); return 1; }
    char line[2048];
    while (fgets(line, sizeof(line), document) != NULL) {
        ++block.number;
        size_t len = strcspn(line, "\r\n");
        if (len < sizeof(line)) { line[len] = '\0'; }
        for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
            if (strncmp(line, "| `FLUIDCHANNEL.", 15) == 0 && strstr(line, names[i]) != NULL) { ++found[i]; }
        }
        docs_line(&block, line);
    }
    if (ferror(document) != 0) { failed = 1; }
    (void)fclose(document);
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        if (found[i] != 1) { (void)fprintf(stderr, "document function table: %s occurs %u times\n", names[i], found[i]); failed = 1; }
    }
    if (block.state != 3 || block.example_line != 4) {
        (void)fprintf(stderr, "document example: missing or incomplete text block (read %u lines)\n", block.example_line); failed = 1;
    }
    return failed | block.difference;
}

static const struct { const char *symbol; const char *name; const char *help; const char *type; } rows[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, "FLUIDCHANNEL." #id, help, TYPE_##shape},
#include "udf_list.h"
#undef UDF
#define XUDF(fn, id, count, help) {"xll_" #fn, "FLUIDCHANNEL." #id, help, TYPE_E##count},
#include "expansion_list.h"
#undef XUDF
#define CUDF(fn, id, help) {"xll_" #fn, "FLUIDCHANNEL." #id, help, TYPE_S6},
#include "class_list.h"
#undef CUDF
#define UUDF(fn, id, type, help) {"xll_" #fn "_U", "FLUIDCHANNEL." #id "_U", help, type},
#include "uncertain_list.h"
#undef UUDF
};
static unsigned registrations[sizeof(rows) / sizeof(rows[0])];
static int failures;
static int coerce_failure;
static unsigned frees;
static void check(int ok, const char *message) {
    if (ok == 0) { (void)fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static int equal(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = {7, 't', 'e', 's', 't', '.', 'x', 'l'};
    if (function == xlGetName) { result->xltype = xltypeStr; result->val.str = name; return xlretSuccess; }
    if (function == xlFree) { ++frees; return xlretSuccess; }
    if (function == xlCoerce) {
        if (coerce_failure != 0 || count != 2 || args[1]->val.w != xltypeMulti) { return 1; }
        *result = *args[0]; return xlretSuccess;
    }
    if (function == xlfRegister) {
        if (count != 10) { return 1; }
        for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
            if (equal(args[1], rows[i].symbol) == 0) { continue; }
            ++registrations[i]; check(equal(args[2], rows[i].type), "type text");
            check(equal(args[3], rows[i].name), "Excel name");
            check(equal(args[6], "ricemath fluidchannel"), "category"); check(equal(args[9], rows[i].help), "help");
        }
        result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
    }
    return 1;
}
static int same_bits(const XLOPER12 *answer, double expected) {
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits, &answer->val.num, sizeof(actual_bits)); memcpy(&expected_bits, &expected, sizeof(expected_bits));
    return answer->xltype == xltypeNum && actual_bits == expected_bits;
}
#define TEST_SECTION(fn) do { \
    XLOPER12 *(*call)(XLOPER12 *, double) = NULL; FARPROC udf_address = GetProcAddress(module, "xll_" #fn); \
    memcpy((void *)&call, (const void *)&udf_address, sizeof(call)); check(call != NULL, "export " #fn); \
    if (call != NULL) { \
        check(rm_fluidchannel_##fn(&section, 1, &expected, NULL) == 0, "C success"); \
        const XLOPER12 *answer = call(&input, 1); check(same_bits(answer, expected), "bits " #fn); \
        answer = call(&input, -1); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "invalid " #fn); \
        input.val.array.columns = 4; answer = call(&input, 1); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "short struct"); input.val.array.columns = 5; \
        coerce_failure = 1; answer = call(&input, 1); check(answer->xltype == xltypeErr && answer->val.err == xlerrValue, "coerce failure"); coerce_failure = 0; \
    } \
} while (0)
static void test_sections(HMODULE module) {
    rm_fluidchannel_section section = {.width = 3, .kind = 0};
    XLOPER12 cells[7] = {0}; XLOPER12 input = {.xltype = xltypeMulti};
    input.val.array.lparray = cells; input.val.array.rows = 1; input.val.array.columns = 5;
    for (size_t i = 0; i < 7; ++i) { cells[i].xltype = xltypeNum; }
    cells[0].val.num = 3; double expected = 0;
    TEST_SECTION(flow_area); TEST_SECTION(wetted_perimeter);
}
static void test_culverts(HMODULE module) {
    rm_fluidchannel_culvert culvert = {.diameter = 2, .length = 20, .n = .013, .entrance_loss = .5, .barrel = 0};
    XLOPER12 cells[7] = {0}; XLOPER12 input = {.xltype = xltypeMulti};
    input.val.array.lparray = cells; input.val.array.rows = 1; input.val.array.columns = 7;
    for (size_t i = 0; i < 7; ++i) { cells[i].xltype = xltypeNum; }
    double expected = 0; FARPROC address = NULL; const double fields[] = {2, 0, 0, 20, .013, .5, 0};
    for (size_t i = 0; i < 7; ++i) { cells[i].val.num = fields[i]; }
    /* The two signatures are exercised explicitly to preserve their scalar ABI. */
    XLOPER12 *(*loss)(XLOPER12 *, double, double, double) = NULL;
    XLOPER12 *(*head)(XLOPER12 *, double, double, double, double, double) = NULL;
    address = GetProcAddress(module, "xll_culvert_full_flow_loss"); memcpy((void *)&loss, (const void *)&address, sizeof(loss));
    address = GetProcAddress(module, "xll_culvert_outlet_control_headwater"); memcpy((void *)&head, (const void *)&address, sizeof(head));
    check(loss != NULL && head != NULL, "culvert exports");
    if (loss != NULL && head != NULL) {
        check(rm_fluidchannel_culvert_full_flow_loss(&culvert, 2, 1, 9.81, &expected, NULL) == 0, "C loss");
        const XLOPER12 *answer = loss(&input, 2, 1, 9.81); check(same_bits(answer, expected), "loss bits");
        answer = loss(&input, 2, 1, -1); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "loss invalid");
        check(rm_fluidchannel_culvert_outlet_control_headwater(&culvert, 2, 1, 9.81, 1, .01, &expected, NULL) == 0, "C headwater");
        answer = head(&input, 2, 1, 9.81, 1, .01); check(same_bits(answer, expected), "headwater bits");
        answer = head(&input, 2, 1, -1, 1, .01); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "headwater invalid");
    }
}
/* Given a stations range, when standard_step_profile runs, then it gives the bits of the C profile;
 * an empty or non-numeric range gives an error cell. */
static void test_profile_inputs(HMODULE module) {
    XLOPER12 *(WINAPI *call)(ARGS_PROFILE) = NULL; FARPROC address = GetProcAddress(module, "xll_standard_step_profile");
    memcpy((void *)&call, (const void *)&address, sizeof(call)); check(call != NULL, "profile export");
    if (call == NULL) { return; }
    static XLOPER12 cells[5]; XLOPER12 input = {.xltype = xltypeMulti};
    static XLOPER12 stations[3]; XLOPER12 range = {.xltype = xltypeMulti};
    input.val.array.lparray = cells; input.val.array.rows = 5; input.val.array.columns = 1;
    range.val.array.lparray = stations; range.val.array.rows = 3; range.val.array.columns = 1;
    for (size_t i = 0; i < 5; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = 0; }
    cells[0].val.num = 3;
    for (size_t i = 0; i < 3; ++i) { stations[i].xltype = xltypeNum; stations[i].val.num = 10.0 * (double)(i + 1); }
    const XLOPER12 *answer = call(&input, 1, .013, .001, 1, 9.81, 1, &range);
    check(answer->xltype == xltypeMulti && answer->val.array.rows == 3 && answer->val.array.columns == 1, "profile shape");
    double expected[3] = {0};
    rm_fluidchannel_reach reach = {1, .013, .001, 1, 9.81};
    rm_fluidchannel_section section = {3, 0, 0, 0, 0};
    const double points[3] = {10, 20, 30};
    check(rm_fluidchannel_standard_step_profile(&section, &reach, 1, points, 3, 3, expected, NULL) == 0, "C profile");
    for (size_t i = 0; i < 3 && answer->xltype == xltypeMulti; ++i) {
        check(same_bits(&answer->val.array.lparray[i], expected[i]), "profile bits");
    }
    stations[1].xltype = xltypeStr;
    answer = call(&input, 1, .013, .001, 1, 9.81, 1, &range);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "profile text station");
    range.val.array.rows = 0;
    answer = call(&input, 1, .013, .001, 1, 9.81, 1, &range);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "profile empty range");
}
static void test_direct_inputs(HMODULE module) {
    XLOPER12 *(WINAPI *call)(ARGS_DIRECT) = NULL; FARPROC address = GetProcAddress(module, "xll_direct_step_length");
    memcpy((void *)&call, (const void *)&address, sizeof(call)); check(call != NULL, "direct step export");
    if (call == NULL) { return; }
    static XLOPER12 cells[5]; XLOPER12 input = {.xltype = xltypeMulti};
    static XLOPER12 depths[2]; XLOPER12 pair = {.xltype = xltypeMulti};
    input.val.array.lparray = cells; input.val.array.rows = 5; input.val.array.columns = 1;
    pair.val.array.lparray = depths; pair.val.array.rows = 1; pair.val.array.columns = 2;
    for (size_t i = 0; i < 5; ++i) { cells[i].xltype = xltypeNum; } cells[0].val.num = 3;
    depths[0].xltype = xltypeNum; depths[0].val.num = 1; depths[1].xltype = xltypeNum; depths[1].val.num = 1.1;
    const double invalid[] = {-1, .5, 4294967296.0};
    for (size_t i = 0; i < sizeof(invalid) / sizeof(invalid[0]); ++i) {
        const XLOPER12 *answer = call(&input, 1, .013, .001, 1, 9.81, &pair, invalid[i]);
        check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "checked step integer");
    }
    pair.val.array.columns = 1;
    const XLOPER12 *answer = call(&input, 1, .013, .001, 1, 9.81, &pair, 8);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "two depths required");
    pair.val.array.columns = 2; depths[1].xltype = xltypeStr;
    answer = call(&input, 1, .013, .001, 1, 9.81, &pair, 8);
    check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "numeric depths required");
}
/* Each expansion UDF gives the bits of the C function, and an error for an invalid input. */
#define TEST_EXPANSION(fn, count, ...) do { \
    XLOPER12 *(*call)(ARGS_E##count) = NULL; FARPROC udf_address = GetProcAddress(module, "xll_" #fn); \
    memcpy((void *)&call, (const void *)&udf_address, sizeof(call)); check(call != NULL, "export " #fn); \
    if (call != NULL) { double expected = 0; \
        check(rm_fluidchannel_##fn(__VA_ARGS__, &expected, NULL) == 0, "C " #fn); \
        check(same_bits(call(__VA_ARGS__), expected), "bits " #fn); } \
} while (0)
static void test_parabola(HMODULE module) {
    TEST_EXPANSION(parabola_area, 2, 1.5, 4);
    TEST_EXPANSION(parabola_wetted_perimeter, 2, 1.5, 4);
    TEST_EXPANSION(parabola_top_width, 2, 1.5, 4);
    TEST_EXPANSION(parabola_hydraulic_radius, 2, 1.5, 4);
}
static void test_compound(HMODULE module) {
    TEST_EXPANSION(compound_flow_area, 6, 4, 1, 1, 10, 6, 1.5);
    TEST_EXPANSION(compound_wetted_perimeter, 6, 4, 1, 1, 10, 6, 1.5);
    TEST_EXPANSION(compound_top_width, 6, 4, 1, 1, 10, 6, 1.5);
    TEST_EXPANSION(compound_hydraulic_radius, 6, 4, 1, 1, 10, 6, 1.5);
    TEST_EXPANSION(compound_conveyance_dcm, 9, 4, 1, 1, 10, 6, 1.5, .03, .06, 1);
    TEST_EXPANSION(compound_conveyance_scm, 9, 4, 1, 1, 10, 6, 1.5, .03, .06, 1);
}
static void test_sediment(HMODULE module) {
    TEST_EXPANSION(shields_parameter, 5, 3, 2650, 1000, .002, 9.81);
    TEST_EXPANSION(critical_shear_stress, 5, .047, 2650, 1000, .002, 9.81);
    TEST_EXPANSION(bedload_mpm, 6, 3, .047, 2650, 1000, .002, 9.81);
    TEST_EXPANSION(bedload_eb, 7, 3, .047, 2650, 1000, .002, 9.81, .000001);
}
static void test_expansion_invalid(HMODULE module) {
    XLOPER12 *(*bad)(double, double) = NULL; FARPROC address = GetProcAddress(module, "xll_parabola_area");
    memcpy((void *)&bad, (const void *)&address, sizeof(bad));
    if (bad != NULL) { const XLOPER12 *answer = bad(0, 4); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "invalid parabola"); }
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)fprintf(stderr, "LoadLibraryW error: %lu\n", (unsigned long)GetLastError()); }
    check(module != NULL, "LoadLibrary");
    if (module == NULL) { return 1; }
    int (WINAPI *open_addin)(void) = NULL; FARPROC address = GetProcAddress(module, "xlAutoOpen");
    memcpy((void *)&open_addin, (const void *)&address, sizeof(open_addin)); check(open_addin != NULL && open_addin() == 1, "xlAutoOpen");
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) { check(registrations[i] == 1, "registered once"); }
    test_sections(module); test_culverts(module); test_parabola(module); test_compound(module); test_sediment(module); test_expansion_invalid(module); check(xll_replay_coverage(module) == 0, "UDF coverage"); check(xll_uncertain_replay(module) == 0, "uncertain forms"); test_direct_inputs(module); test_profile_inputs(module);
    check(argc >= 3 && xll_replay(module, argv[2]) == 0, "fixture replay");
    check(xll_docs(module) == 0, "document check");
    check(frees > 1, "Excel allocations freed"); (void)FreeLibrary(module);
    (void)printf("XLL: %u registrations, %d failures\n", (unsigned)(sizeof(rows) / sizeof(rows[0])), failures); return failures == 0 ? 0 : 1;
}
