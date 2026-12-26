#include "xll_abi.h"
#include "ricemath_fluidchannel.h"
#include "ricemath_fluidchannel_expansion.h" // IWYU pragma: keep
#include "ricemath_fluid_channel_uncertain.h"
#include <float.h>
#include <math.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdlib.h>
#include <stdint.h>

static Excel12v excel;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = rm_fluidchannel_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_FLUIDCHANNEL_INVALID_INPUT || kind == RM_FLUIDCHANNEL_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
static int unpack(XLOPER12 *input, double *fields, int32_t length, int32_t max_kind) {
    if (input == NULL) { return RM_FLUIDCHANNEL_INVALID_INPUT; }
    XLOPER12 value = {0}; XLOPER12 type = {.xltype = xltypeInt};
    type.val.w = xltypeMulti; XLOPER12 *args[] = {input, &type};
    if (excel == NULL || excel(xlCoerce, 2, args, &value) != xlretSuccess) { return RM_FLUIDCHANNEL_UNKNOWN_ERROR; }
    int32_t code = RM_FLUIDCHANNEL_INVALID_INPUT;
    if (value.xltype == xltypeMulti && value.val.array.lparray != NULL && value.val.array.rows > 0 && value.val.array.columns > 0 &&
        (int64_t)value.val.array.rows * value.val.array.columns == length) {
        code = 0;
        for (int32_t i = 0; i < length; ++i) {
            if (value.val.array.lparray[i].xltype != xltypeNum) { code = RM_FLUIDCHANNEL_INVALID_INPUT; break; }
            fields[i] = value.val.array.lparray[i].val.num;
        }
        if (code == 0 && max_kind >= 0) {
            double kind = fields[length - 1];
            if (!(kind >= 0 && kind <= max_kind) || kind != (int32_t)kind) { code = RM_FLUIDCHANNEL_INVALID_INPUT; }
        }
    }
    XLOPER12 *release[] = {&value}; (void)excel(xlFree, 1, release, NULL); return code;
}
#define ARGS_SECTION XLOPER12 *input, double depth
#define ARGS_LOSS XLOPER12 *input, double discharge, double k, double g
#define ARGS_HEAD ARGS_LOSS, double outlet_depth, double slope
typedef int32_t (*SectionFn)(const rm_fluidchannel_section *, double, double *, rm_fluidchannel_error_detail *);
typedef int32_t (*LossFn)(const rm_fluidchannel_culvert *, double, double, double, double *, rm_fluidchannel_error_detail *);
typedef int32_t (*HeadFn)(const rm_fluidchannel_culvert *, double, double, double, double, double, double *, rm_fluidchannel_error_detail *);
static XLOPER12 *section_result(SectionFn call, ARGS_SECTION) {
    double fields[5] = {0}; int32_t code = unpack(input, fields, 5, 3);
    if (code != 0) { return finish(code, 0); }
    rm_fluidchannel_section section = {fields[0], fields[1], fields[2], fields[3], (int32_t)fields[4]};
    double value = 0; code = call(&section, depth, &value, NULL); return finish(code, value);
}
static XLOPER12 *loss_result(LossFn call, ARGS_LOSS) {
    double fields[7] = {0}; int32_t code = unpack(input, fields, 7, 1);
    if (code != 0) { return finish(code, 0); }
    rm_fluidchannel_culvert culvert = {fields[0], fields[1], fields[2], fields[3], fields[4], fields[5], (int32_t)fields[6]};
    double value = 0; code = call(&culvert, discharge, k, g, &value, NULL); return finish(code, value);
}
static XLOPER12 *head_result(HeadFn call, ARGS_HEAD) {
    double fields[7] = {0}; int32_t code = unpack(input, fields, 7, 1);
    if (code != 0) { return finish(code, 0); }
    rm_fluidchannel_culvert culvert = {fields[0], fields[1], fields[2], fields[3], fields[4], fields[5], (int32_t)fields[6]};
    double value = 0; code = call(&culvert, discharge, k, g, outlet_depth, slope, &value, NULL); return finish(code, value);
}
#define HELPER_SECTION section_result
#define HELPER_LOSS loss_result
#define HELPER_HEAD head_result
#define PASS_SECTION input, depth
#define PASS_LOSS input, discharge, k, g
#define PASS_HEAD PASS_LOSS, outlet_depth, slope
#define SECTION_VALUE double fields[5] = {0}; int32_t code = unpack(input, fields, 5, 3); \
    if (code != 0) { return finish(code, 0); } \
    rm_fluidchannel_section section = {fields[0], fields[1], fields[2], fields[3], (int32_t)fields[4]}; double value = 0
/* Load shared shape declarations without emitting any UDF rows. */
#define UDF(fn, id, shape, help)
#include "udf_list.h"
#undef UDF
#define DEFINE_SECTION(shape, params, pass) \
    typedef int32_t (*Fn_##shape)(const rm_fluidchannel_section *, params, double *, rm_fluidchannel_error_detail *); \
    static XLOPER12 *result_##shape(Fn_##shape call, ARGS_##shape) { \
        SECTION_VALUE; code = call(&section, pass, &value, NULL); return finish(code, value); }
#define PARAMS_2 double, double
#define VALUES_2 a, b
DEFINE_SECTION(S2, PARAMS_2, VALUES_2)
#define HELPER_S2 result_S2
#define PARAMS_3 double, double, double
#define VALUES_3 a, b, c
DEFINE_SECTION(S3, PARAMS_3, VALUES_3)
#define HELPER_S3 result_S3
#define PARAMS_4 double, double, double, double
#define VALUES_4 a, b, c, d
DEFINE_SECTION(S4, PARAMS_4, VALUES_4)
#define HELPER_S4 result_S4
#define PARAMS_6 double, double, double, double, double, double
#define VALUES_6 a, b, c, d, e, f
DEFINE_SECTION(S6, PARAMS_6, VALUES_6)
#define HELPER_S6 result_S6
typedef int32_t (*WeirFn)(double, double, double, double, double *, rm_fluidchannel_error_detail *);
static XLOPER12 *weir_result(WeirFn call, ARGS_WEIR) {
    double value = 0; int32_t code = call(a, b, c, d, &value, NULL); return finish(code, value);
}
#define HELPER_WEIR weir_result
typedef int32_t (*Weir5Fn)(double, double, double, double, double, double *, rm_fluidchannel_error_detail *);
static XLOPER12 *weir5_result(Weir5Fn call, ARGS_WEIR5) {
    double value = 0; int32_t code = call(a, b, c, d, e, &value, NULL); return finish(code, value);
}
#define HELPER_WEIR5 weir5_result
#define REACH_VALUE rm_fluidchannel_reach reach = {a, b, c, d, e}
typedef int32_t (*StepFn)(const rm_fluidchannel_section *, const rm_fluidchannel_reach *, double, double, double *, rm_fluidchannel_error_detail *);
static XLOPER12 *step_result(StepFn call, ARGS_STEP) {
    SECTION_VALUE; REACH_VALUE; code = call(&section, &reach, f, h, &value, NULL); return finish(code, value);
}
#define HELPER_STEP step_result
typedef int32_t (*DirectFn)(const rm_fluidchannel_section *, const rm_fluidchannel_reach *, double, double, uint32_t, double *, rm_fluidchannel_error_detail *);
static XLOPER12 *direct_result(DirectFn call, ARGS_DIRECT) {
    SECTION_VALUE; REACH_VALUE; double pair[2] = {0};
    code = unpack(depths, pair, 2, -1);
    if (code != 0) { return finish(code, 0); }
    if (!(steps >= 0 && steps <= UINT32_MAX) || steps != (uint32_t)steps) { return finish(RM_FLUIDCHANNEL_INVALID_INPUT, 0); }
    code = call(&section, &reach, pair[0], pair[1], (uint32_t)steps, &value, NULL); return finish(code, value);
}
#define HELPER_DIRECT direct_result
/* Range input and array output. The result cells are static, so Excel copies them on return and no
 * xlAutoFree12 is needed. At most PROFILE_MAX stations are accepted. */
#define PROFILE_MAX 256
static double profile_stations[PROFILE_MAX], profile_depths[PROFILE_MAX];
static XLOPER12 profile_cells[PROFILE_MAX], profile_array;
static int32_t unpack_range(XLOPER12 *input, double *values, size_t capacity, size_t *count) {
    if (input == NULL) { return RM_FLUIDCHANNEL_INVALID_INPUT; }
    XLOPER12 value = {0}; XLOPER12 type = {.xltype = xltypeInt};
    type.val.w = xltypeMulti; XLOPER12 *args[] = {input, &type};
    if (excel == NULL || excel(xlCoerce, 2, args, &value) != xlretSuccess) { return RM_FLUIDCHANNEL_UNKNOWN_ERROR; }
    int32_t code = RM_FLUIDCHANNEL_INVALID_INPUT;
    if (value.xltype == xltypeMulti && value.val.array.lparray != NULL && value.val.array.rows > 0 &&
        value.val.array.columns > 0 && (value.val.array.rows == 1 || value.val.array.columns == 1)) {
        size_t n = (size_t)value.val.array.rows * (size_t)value.val.array.columns;
        if (n <= capacity) {
            code = 0;
            for (size_t i = 0; i < n; ++i) {
                if (value.val.array.lparray[i].xltype != xltypeNum) { code = RM_FLUIDCHANNEL_INVALID_INPUT; break; }
                values[i] = value.val.array.lparray[i].val.num;
            }
            *count = n;
        }
    }
    XLOPER12 *release[] = {&value}; (void)excel(xlFree, 1, release, NULL); return code;
}
typedef int32_t (*ProfileFn)(const rm_fluidchannel_section *, const rm_fluidchannel_reach *, double, const double *, size_t, size_t, double *, rm_fluidchannel_error_detail *);
static XLOPER12 *profile_result(ProfileFn call, ARGS_PROFILE) {
    double fields[5] = {0};
    int32_t code = unpack(input, fields, 5, 3);
    if (code != 0) { return finish(code, 0); }
    rm_fluidchannel_section section = {fields[0], fields[1], fields[2], fields[3], (int32_t)fields[4]};
    rm_fluidchannel_reach reach = {a, b, c, d, e};
    size_t count = 0;
    code = unpack_range(stations, profile_stations, PROFILE_MAX, &count);
    if (code != 0) { return finish(code, 0); }
    code = call(&section, &reach, depth, profile_stations, count, count, profile_depths, NULL);
    if (code != 0) { return finish(code, 0); }
    for (size_t i = 0; i < count; ++i) { profile_cells[i].xltype = xltypeNum; profile_cells[i].val.num = profile_depths[i]; }
    profile_array.xltype = xltypeMulti; profile_array.val.array.lparray = profile_cells;
    profile_array.val.array.rows = (int32_t)count; profile_array.val.array.columns = 1;
    return &profile_array;
}
#define HELPER_PROFILE profile_result
#define UDF(fn, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_##shape); \
    XLOPER12 *WINAPI xll_##fn(ARGS_##shape) { return HELPER_##shape(rm_fluidchannel_##fn, PASS_##shape); }
#include "udf_list.h"
#undef UDF
#define CUDF(fn, id, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_S6); \
    XLOPER12 *WINAPI xll_##fn(ARGS_S6) { \
        double fields[5] = {0}; int32_t code = unpack(input, fields, 5, 3); \
        if (code != 0) { return finish(code, 0); } \
        rm_fluidchannel_section section = {fields[0], fields[1], fields[2], fields[3], (int32_t)fields[4]}; \
        int32_t kind = 0; code = rm_fluidchannel_##fn(&section, a, b, c, d, e, f, &kind, NULL); \
        return finish(code, (double)kind); }
#include "class_list.h"
#undef CUDF
#define XUDF(fn, id, count, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_E##count); \
    XLOPER12 *WINAPI xll_##fn(ARGS_E##count) { double value = 0; \
        int32_t code = rm_fluidchannel_##fn(PASS_E##count, &value, NULL); return finish(code, value); }
#include "expansion_list.h"
#undef XUDF
static void text(XLOPER12 *value, XCHAR *buffer, const char *source) {
    size_t length = strlen(source);
    if (length > 255) { length = 255; }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)source[i]; }
    value->xltype = xltypeStr; value->val.str = buffer;
}
/* Uncertain forms (the ending _U): the C library gives value, std_dev and a note code; the UDF gives them as a 1 x 3 range. */
static int32_t unpack_section_u(XLOPER12 *input, XLOPER12 *input_sd, rm_fluidchannel_section_u *section) {
    double v[5] = {0}; double d[5] = {0}; int32_t code = unpack(input, v, 5, 3);
    if (code == 0) { code = unpack(input_sd, d, 5, -1); }
    if (code != 0) { return code; }
    rm_fluidchannel_section_u value = {{v[0], d[0]}, {v[1], d[1]}, {v[2], d[2]}, {v[3], d[3]}, (int32_t)v[4]};
    *section = value; return 0;
}
static int32_t unpack_culvert_u(XLOPER12 *input, XLOPER12 *input_sd, rm_fluidchannel_culvert_u *culvert) {
    double v[7] = {0}; double d[7] = {0}; int32_t code = unpack(input, v, 7, 1);
    if (code == 0) { code = unpack(input_sd, d, 7, -1); }
    if (code != 0) { return code; }
    rm_fluidchannel_culvert_u value = {{v[0], d[0]}, {v[1], d[1]}, {v[2], d[2]}, {v[3], d[3]}, {v[4], d[4]}, {v[5], d[5]}, (int32_t)v[6]};
    *culvert = value; return 0;
}
static XLOPER12 *finish_u(int32_t code, const rm_measured_out *out) {
    static _Thread_local XLOPER12 cells[3]; static _Thread_local XCHAR note[256];
    if (code != 0) { return finish(code, 0); }
    const double numbers[2] = {out->value, out->std_dev};
    for (size_t i = 0; i < 2; ++i) {
        if (fabs(numbers[i]) <= DBL_MAX) { cells[i].xltype = xltypeNum; cells[i].val.num = numbers[i]; }
        else { cells[i].xltype = xltypeErr; cells[i].val.err = xlerrNum; }
    }
    text(&cells[2], note, rm_fluidchannel_note_text(out->note));
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = 3;
    return &result;
}
#include "uncertain_udf.h"
static int register_udf(XLOPER12 *module, const char *function, const char *type, const char *name, const char *help) {
    const char *strings[] = {function, type, name, "", "1", "ricemath fluidchannel", "", "", help};
    XLOPER12 values[9] = {0}; XCHAR buffers[9][256] = {{0}}; XLOPER12 *args[10] = {module};
    for (size_t i = 0; i < 9; ++i) { text(&values[i], buffers[i], strings[i]);
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        args[i + 1] = &values[i]; }
    XLOPER12 registered = {0};
    return excel(xlfRegister, 10, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(address) == sizeof(excel), "callback pointer size");
    memcpy((void *)&excel, (const void *)&address, sizeof(excel));
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(fn, id, shape, help) ok &= register_udf(&module, "xll_" #fn, TYPE_##shape, "FLUIDCHANNEL." #id, help);
#include "udf_list.h"
#undef UDF
#define XUDF(fn, id, count, help) ok &= register_udf(&module, "xll_" #fn, TYPE_E##count, "FLUIDCHANNEL." #id, help);
#include "expansion_list.h"
#undef XUDF
#define CUDF(fn, id, help) ok &= register_udf(&module, "xll_" #fn, TYPE_S6, "FLUIDCHANNEL." #id, help);
#include "class_list.h"
#undef CUDF
#define UUDF(fn, id, type, help) ok &= register_udf(&module, "xll_" #fn "_U", type, "FLUIDCHANNEL." #id "_U", help);
#include "uncertain_list.h"
#undef UUDF
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, 1, release, NULL); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR buffer[256];
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1) || (action->xltype == xltypeInt && action->val.w == 1))) {
        text(&result, buffer, "ricemath fluidchannel"); return &result;
    }
    return finish(RM_FLUIDCHANNEL_UNKNOWN_ERROR, 0);
}
