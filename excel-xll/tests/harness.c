#include "xll_abi.h"
#include "ricemath_fluidchannel.h"
#include <stdio.h>
#include <string.h>

static unsigned registrations[4];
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
        unsigned index = 0;
#define UDF(fn, id, shape, help) \
        if (count == 10 && equal(args[1], "xll_" #fn)) { \
            ++registrations[index]; check(equal(args[2], TYPE_##shape), "type text"); \
            check(equal(args[3], "FLUIDCHANNEL." #id), "Excel name"); \
            check(equal(args[6], "ricemath fluidchannel"), "category"); check(equal(args[9], help), "help"); \
        } \
        ++index;
#include "udf_list.h"
#undef UDF
        result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
    }
    return 1;
}
#define TEST_SECTION(fn) do { \
    XLOPER12 *(*call)(XLOPER12 *, double) = NULL; FARPROC address = GetProcAddress(module, "xll_" #fn); \
    memcpy(&call, &address, sizeof(call)); check(call != NULL, "export " #fn); \
    if (call != NULL) { \
        check(rm_fluidchannel_##fn(&section, 1, &expected, NULL) == 0, "C success"); \
        XLOPER12 *answer = call(&input, 1); check(answer->xltype == xltypeNum && memcmp(&answer->val.num, &expected, sizeof(expected)) == 0, "bits " #fn); \
        answer = call(&input, -1); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "invalid " #fn); \
        input.val.array.columns = 4; answer = call(&input, 1); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "short struct"); input.val.array.columns = 5; \
        coerce_failure = 1; answer = call(&input, 1); check(answer->xltype == xltypeErr && answer->val.err == xlerrValue, "coerce failure"); coerce_failure = 0; \
    } \
} while (0)
#define TEST_CULVERT(fn, shape, ...) do { \
    XLOPER12 *(*call)(XLOPER12 *, double, double, double shape) = NULL; FARPROC address = GetProcAddress(module, "xll_" #fn); \
    memcpy(&call, &address, sizeof(call)); check(call != NULL, "export " #fn); \
    if (call != NULL) { \
        check(rm_fluidchannel_##fn(&culvert, 2, 1, 9.81, __VA_ARGS__ &expected, NULL) == 0, "C success"); \
        XLOPER12 *answer = call(&input, 2, 1, 9.81 __VA_ARGS__); \
        check(answer->xltype == xltypeNum && memcmp(&answer->val.num, &expected, sizeof(expected)) == 0, "bits " #fn); \
        answer = call(&input, 2, 1, -1 __VA_ARGS__); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "invalid " #fn); \
    } \
} while (0)
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    HMODULE module = LoadLibraryA(argv[1]); check(module != NULL, "LoadLibrary");
    if (module == NULL) { return 1; }
    int (WINAPI *open_addin)(void) = NULL; FARPROC address = GetProcAddress(module, "xlAutoOpen");
    memcpy(&open_addin, &address, sizeof(open_addin)); check(open_addin != NULL && open_addin() == 1, "xlAutoOpen");
    for (size_t i = 0; i < 4; ++i) { check(registrations[i] == 1, "registered once"); }
    rm_fluidchannel_section section = {.width = 3, .kind = 0};
    rm_fluidchannel_culvert culvert = {.diameter = 2, .length = 20, .n = .013, .entrance_loss = .5, .barrel = 0};
    XLOPER12 cells[7] = {{0}}; XLOPER12 input = {.xltype = xltypeMulti};
    input.val.array.lparray = cells; input.val.array.rows = 1; input.val.array.columns = 5;
    for (size_t i = 0; i < 7; ++i) { cells[i].xltype = xltypeNum; }
    cells[0].val.num = 3; double expected = 0;
    TEST_SECTION(flow_area); TEST_SECTION(wetted_perimeter);
    input.val.array.columns = 7; double fields[] = {2, 0, 0, 20, .013, .5, 0};
    for (size_t i = 0; i < 7; ++i) { cells[i].val.num = fields[i]; }
    /* The two signatures are exercised explicitly to preserve their scalar ABI. */
    XLOPER12 *(*loss)(XLOPER12 *, double, double, double) = NULL;
    XLOPER12 *(*head)(XLOPER12 *, double, double, double, double, double) = NULL;
    address = GetProcAddress(module, "xll_culvert_full_flow_loss"); memcpy(&loss, &address, sizeof(loss));
    address = GetProcAddress(module, "xll_culvert_outlet_control_headwater"); memcpy(&head, &address, sizeof(head));
    check(loss != NULL && head != NULL, "culvert exports");
    if (loss != NULL && head != NULL) {
        check(rm_fluidchannel_culvert_full_flow_loss(&culvert, 2, 1, 9.81, &expected, NULL) == 0, "C loss");
        XLOPER12 *answer = loss(&input, 2, 1, 9.81); check(answer->xltype == xltypeNum && memcmp(&answer->val.num, &expected, sizeof(expected)) == 0, "loss bits");
        answer = loss(&input, 2, 1, -1); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "loss invalid");
        check(rm_fluidchannel_culvert_outlet_control_headwater(&culvert, 2, 1, 9.81, 1, .01, &expected, NULL) == 0, "C headwater");
        answer = head(&input, 2, 1, 9.81, 1, .01); check(answer->xltype == xltypeNum && memcmp(&answer->val.num, &expected, sizeof(expected)) == 0, "headwater bits");
        answer = head(&input, 2, 1, -1, 1, .01); check(answer->xltype == xltypeErr && answer->val.err == xlerrNum, "headwater invalid");
    }
    check(frees > 1, "Excel allocations freed"); (void)FreeLibrary(module);
    (void)printf("XLL: 4 registrations, 4 UDFs, %d failures\n", failures); return failures == 0 ? 0 : 1;
}
