/* Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_fluid_channel_uncertain.h"
typedef int32_t (*Call)(const mxArray **, mwIndex, const mxArray *, rm_fluidchannel_error_detail *);
typedef struct { const char *name; int count; Call wide; Call narrow; } Entry;
static void invalid(const char *reason) {
    mexErrMsgIdAndTxt("ricemath:fluidchannel:invalid_input", "%s", reason);
    abort();
}
static mwSize output_dims[32];
static mwSize output_rank;
static double number(const mxArray *a, mwIndex index) {
    mwIndex offset = 0;
    mwSize stride = 1;
    if ((!mxIsDouble(a) && !mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a)) {
        invalid("Inputs must be full real single or double arrays");
    }
    /* Decode the output index using dimensions attached to the output shape. */
    const mwSize *dims = mxGetDimensions(a);
    for (mwSize d = 0; d < output_rank; ++d) {
        const mwSize size = d < mxGetNumberOfDimensions(a) ? dims[d] : 1;
        if (size != 1) { offset += (index % output_dims[d]) * stride; }
        index /= output_dims[d];
        stride *= size;
    }
    return mxIsSingle(a) ? (double)((const float *)mxGetData(a))[offset]
                         : ((const double *)mxGetData(a))[offset];
}
static double integer(double value, double lower, double upper) {
    if (!isfinite(value) || value < lower || value > upper || trunc(value) != value) {
        invalid("Integer input is outside its C type range or is fractional");
    }
    return value;
}
static double field_value(const mxArray *a, const char *name, mwIndex index) {
    if (!mxIsStruct(a)) { invalid("Expected an input struct"); }
    const mxArray *field = mxGetField(a, 0, name);
    return field == NULL ? 0.0 : number(field, index);
}
/* Measured: a scalar struct with exactly the fields value and std_dev. Only a struct reaches this. */
static int is_measured(const mxArray *a) {
    return mxGetNumberOfFields(a) == 2 && mxGetField(a, 0, "value") != NULL &&
           mxGetField(a, 0, "std_dev") != NULL;
}
static void shape(const mxArray *a, int *single, int *measured);
static void shape_field(const mxArray *field, int *single, int *measured) {
    if (field == NULL) { invalid("Invalid struct field"); }
    if (!mxIsStruct(field)) { shape(field, single, measured); return; }
    if (mxGetNumberOfElements(field) != 1 || !is_measured(field)) {
        invalid("Invalid struct field");
    }
    *measured = 1;
}
static void shape_struct(const mxArray *a, int *single, int *measured) {
    if (mxGetNumberOfElements(a) != 1) {
        invalid("Use a scalar struct; struct arrays are not supported");
    }
    if (is_measured(a)) { *measured = 1; return; }
    for (int f = 0; f < mxGetNumberOfFields(a); ++f) {
        shape_field(mxGetFieldByNumber(a, 0, f), single, measured);
    }
}
static void shape_dims(const mxArray *a) {
    const mwSize rank = mxGetNumberOfDimensions(a);
    if (rank > 32) { invalid("At most 32 dimensions are supported"); }
    if (rank > output_rank) { output_rank = rank; }
    for (mwSize d = 0; d < rank; ++d) {
        const mwSize size = mxGetDimensions(a)[d];
        if (output_dims[d] != 1 && size != 1 && size != output_dims[d]) {
            invalid("Incompatible broadcast dimensions");
        }
        if (size != 1) { output_dims[d] = size; }
    }
}
static void shape(const mxArray *a, int *single, int *measured) {
    if (mxIsStruct(a)) { shape_struct(a, single, measured); return; }
    if ((!mxIsDouble(a) && !mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a)) {
        invalid("Inputs must be full real single or double arrays");
    }
    *single |= mxIsSingle(a);
    shape_dims(a);
}
/* One measured call: slots hold the section, reach or culvert fields first, then the scalars. */
enum { MAX_SLOTS = 16 };
typedef struct {
    double value, std_dev, sd[MAX_SLOTS], grad[MAX_SLOTS];
    int32_t note;
    int count;
    const char *names[MAX_SLOTS];
} Record;
typedef int32_t (*MeasuredCall)(const mxArray **, Record *, rm_fluidchannel_error_detail *);
typedef struct { const char *name; MeasuredCall call; } MeasuredEntry;
static double measured_scalar(const mxArray *a, double *deviation) {
    *deviation = 0.0;
    if (!mxIsStruct(a)) { return number(a, 0); }
    if (!is_measured(a)) { invalid("A measured input needs the fields value and std_dev"); }
    *deviation = number(mxGetField(a, 0, "std_dev"), 0);
    return number(mxGetField(a, 0, "value"), 0);
}
static double scalar_slot(const mxArray *a, Record *r, int slot, const char *name) {
    r->names[slot] = name;
    return measured_scalar(a, &r->sd[slot]);
}
static double field_slot(const mxArray *a, const char *name, Record *r, int slot) {
    const mxArray *field = mxGetField(a, 0, name);
    r->names[slot] = name;
    r->sd[slot] = 0.0;
    return field == NULL ? 0.0 : measured_scalar(field, &r->sd[slot]);
}
static void section_slots(const mxArray *a, rm_fluidchannel_section *p, Record *r) {
    if (!mxIsStruct(a)) { invalid("Expected an input struct"); }
    Record scratch = {0};
    p->width = field_slot(a, "width", &scratch, 0);
    p->bottom_width = field_slot(a, "bottom_width", &scratch, 1);
    p->side_slope = field_slot(a, "side_slope", &scratch, 2);
    p->diameter = field_slot(a, "diameter", &scratch, 3);
    p->kind = (int32_t)integer(field_value(a, "kind", 0), INT32_MIN, INT32_MAX);
    static const int first[4] = {0, 1, 2, 3};
    static const int second[4] = {-1, 2, -1, -1};
    for (int s = 0; s < 2; ++s) {
        r->sd[s] = 0.0;
        r->names[s] = "";
        const int *table = s == 0 ? first : second;
        const int slot = p->kind >= 0 && p->kind < 4 ? table[p->kind] : -1;
        if (slot >= 0) { r->sd[s] = scratch.sd[slot]; r->names[s] = scratch.names[slot]; }
    }
}
static void reach_slots(const mxArray *a, rm_fluidchannel_reach *p, Record *r, int at) {
    if (!mxIsStruct(a)) { invalid("Expected an input struct"); }
    p->discharge = field_slot(a, "discharge", r, at);
    p->n = field_slot(a, "n", r, at + 1);
    p->slope = field_slot(a, "slope", r, at + 2);
    p->k = field_slot(a, "k", r, at + 3);
    p->g = field_slot(a, "g", r, at + 4);
}
static void culvert_slots(const mxArray *a, rm_fluidchannel_culvert *p, Record *r) {
    if (!mxIsStruct(a)) { invalid("Expected an input struct"); }
    Record scratch = {0};
    p->diameter = field_slot(a, "diameter", &scratch, 0);
    p->span = field_slot(a, "span", &scratch, 1);
    p->rise = field_slot(a, "rise", &scratch, 2);
    p->length = field_slot(a, "length", r, 2);
    p->n = field_slot(a, "n", r, 3);
    p->entrance_loss = field_slot(a, "entrance_loss", r, 4);
    p->barrel = (int32_t)integer(field_value(a, "barrel", 0), INT32_MIN, INT32_MAX);
    const int box = p->barrel == RM_FLUIDCHANNEL_BARREL_BOX;
    r->sd[0] = scratch.sd[box ? 1 : 0];
    r->names[0] = box ? "span" : "diameter";
    r->sd[1] = box ? scratch.sd[2] : 0.0;
    r->names[1] = box ? "rise" : "";
}
#include "ricemath_fluidchannel_mex_table.h"
static const Entry *find_entry(const char *command) {
    for (mwIndex j = 0; j < (mwIndex)(sizeof(entries) / sizeof(entries[0])); ++j) {
        if (strcmp(command, entries[j].name) == 0) { return &entries[j]; }
    }
    const mwIndex extra = sizeof(expansion_entries) / sizeof(expansion_entries[0]);
    for (mwIndex j = 0; j < extra; ++j) {
        if (strcmp(command, expansion_entries[j].name) == 0) { return &expansion_entries[j]; }
    }
    return NULL;
}
static mxArray *error_detail(int32_t code, const rm_fluidchannel_error_detail *detail) {
    const char *fields[] = {"status", "kind_name", "field", "reason", "set", "expected",
                            "found", "index", "expected_value", "found_value"};
    mxArray *fault = mxCreateStructMatrix(1, 1, 10, fields);
    mxSetField(fault, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(fault, 0, "kind_name", mxCreateString(rm_fluidchannel_error_kind_name(code)));
    mxSetField(fault, 0, "field", mxCreateString(detail->field));
    mxSetField(fault, 0, "reason", mxCreateString(detail->reason));
    mxSetField(fault, 0, "set", mxCreateDoubleScalar((double)detail->set));
    const char *integers[] = {"expected", "found", "index"};
    const uint64_t values[] = {detail->expected, detail->found, detail->index};
    for (int j = 0; j < 3; ++j) {
        mxArray *value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
        memcpy(mxGetData(value), &values[j], sizeof(values[j]));
        mxSetField(fault, 0, integers[j], value);
    }
    mxSetField(fault, 0, "expected_value", mxCreateDoubleScalar(detail->expected_value));
    mxSetField(fault, 0, "found_value", mxCreateDoubleScalar(detail->found_value));
    return fault;
}
static void note_warning(const Record *r) {
    const int32_t kind = r->note & 255;
    const int position = (int)(r->note >> 8);
    if (kind != 1) { return; }
    if (position > 0 && position <= r->count) {
        mexWarnMsgIdAndTxt("ricemath:fluidchannel:near_limit", "near_limit: input %s",
                           r->names[position - 1]);
    } else {
        mexWarnMsgIdAndTxt("ricemath:fluidchannel:near_limit", "near_limit: seam");
    }
}
static void evaluate_measured(const char *command, int nlhs, mxArray *plhs[], const mxArray *prhs[]) {
    const MeasuredCall call = find_measured(command);
    if (call == NULL) { invalid("This function has no measured form"); }
    for (mwSize d = 0; d < output_rank; ++d) {
        if (output_dims[d] != 1) { invalid("Measured inputs must be scalars"); }
    }
    Record record = {0};
    rm_fluidchannel_error_detail detail = {0};
    int32_t code = call(prhs + 1, &record, &detail);
    if (code == 0 && (record.note & 255) == 2) {
        code = RM_FLUIDCHANNEL_NO_VALUE;
        detail.code = code;
        (void)snprintf(detail.reason, sizeof(detail.reason), "%s",
                       "unavailable: the result has no standard deviation near a seam");
    }
    if (code != 0) {
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        if (nlhs > 1) {
            mxDestroyArray(plhs[1]);
            plhs[1] = error_detail(code, &detail);
        }
        return;
    }
    const char *fields[] = {"value", "std_dev", "gradient"};
    plhs[0] = mxCreateStructMatrix(1, 1, 3, fields);
    mxSetField(plhs[0], 0, "value", mxCreateDoubleScalar(record.value));
    mxSetField(plhs[0], 0, "std_dev", mxCreateDoubleScalar(record.std_dev));
    mxArray *gradient = mxCreateDoubleMatrix(1, (mwSize)record.count, mxREAL);
    memcpy(mxGetPr(gradient), record.grad, (size_t)record.count * sizeof(double));
    mxSetField(plhs[0], 0, "gradient", gradient);
    note_warning(&record);
}

static void evaluate(const Entry *entry, int nlhs, mxArray *plhs[], int nrhs,
                     const mxArray *prhs[]) {
    int single = 0;
    int measured = 0;
    output_rank = 2;
    for (mwSize d = 0; d < 32; ++d) { output_dims[d] = 1; }
    for (int j = 1; j < nrhs; ++j) { shape(prhs[j], &single, &measured); }
    if (measured) {
        if (single) { invalid("Measured inputs use double precision"); }
        evaluate_measured(entry->name, nlhs, plhs, prhs);
        return;
    }
    const mxClassID precision = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const Call call = single ? entry->narrow : entry->wide;
    plhs[0] = mxCreateNumericArray(output_rank, output_dims, precision, mxREAL);
    for (mwIndex i = 0; i < (mwIndex)mxGetNumberOfElements(plhs[0]); ++i) {
        rm_fluidchannel_error_detail detail = {0};
        const int32_t code = call(prhs + 1, i, plhs[0], &detail);
        if (code != 0) {
            mxDestroyArray(plhs[0]);
            plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
            if (nlhs > 1) {
                mxDestroyArray(plhs[1]);
                plhs[1] = error_detail(code, &detail);
            }
            return;
        }
    }
}

/* Hand-written: standard_step_profile(section, reach, depth, stations). Stations are a real
 * vector; the output depths are a vector of the same length. Single inputs select f32. */
static void plain_vector_check(const mxArray *a) {
    if (!mxIsDouble(a) && !mxIsSingle(a)) { invalid("stations must be a real double or single vector"); }
    if (mxIsComplex(a) || mxIsSparse(a)) { invalid("stations must be a full real vector"); }
    /* An empty list is passed on: the C library names it as InvalidInput:stations with detail. */
    if (mxGetNumberOfElements(a) != 0 && mxGetM(a) != 1 && mxGetN(a) != 1) { invalid("stations must be a vector"); }
}
static double plain_at(const mxArray *a, mwIndex i) {
    return mxIsSingle(a) ? (double)((const float *)mxGetData(a))[i]
                         : ((const double *)mxGetData(a))[i];
}
/* Single precision branch: copies the inputs to float, calls the f32 C API and copies the depths out. */
static int32_t standard_step_profile_f32(const mxArray *section_in, const mxArray *reach_in, const mxArray *depth_in,
                                         const mxArray *stations_in, size_t n, const mxArray *out,
                                         rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section_f32 section = {0};
    rm_fluidchannel_reach_f32 reach = {0};
    float *stations = mxMalloc((n ? n : 1) * sizeof(float));
    float *depths = mxMalloc((n ? n : 1) * sizeof(float));
    int32_t code = 0;
    for (size_t i = 0; i < n; ++i) { stations[i] = (float)plain_at(stations_in, (mwIndex)i); }
    section.width = (float)field_value(section_in, "width", 0);
    section.bottom_width = (float)field_value(section_in, "bottom_width", 0);
    section.side_slope = (float)field_value(section_in, "side_slope", 0);
    section.diameter = (float)field_value(section_in, "diameter", 0);
    section.kind = (int32_t)integer(field_value(section_in, "kind", 0), INT32_MIN, INT32_MAX);
    reach.discharge = (float)field_value(reach_in, "discharge", 0);
    reach.n = (float)field_value(reach_in, "n", 0);
    reach.slope = (float)field_value(reach_in, "slope", 0);
    reach.k = (float)field_value(reach_in, "k", 0);
    reach.g = (float)field_value(reach_in, "g", 0);
    code = rm_fluidchannel_standard_step_profile_f32(&section, &reach, (float)number(depth_in, 0), stations, n, n,
                                                     depths, detail);
    memcpy(mxGetData(out), depths, n * sizeof(float));
    mxFree(stations);
    mxFree(depths);
    return code;
}

/* Double precision branch: calls the f64 C API with the vector and writes the depths into the output. */
static int32_t standard_step_profile_f64(const mxArray *section_in, const mxArray *reach_in, const mxArray *depth_in,
                                         const mxArray *stations_in, size_t n, const mxArray *out,
                                         rm_fluidchannel_error_detail *detail) {
    rm_fluidchannel_section section = {0};
    rm_fluidchannel_reach reach = {0};
    double *stations = mxMalloc((n ? n : 1) * sizeof(double));
    int32_t code = 0;
    for (size_t i = 0; i < n; ++i) { stations[i] = plain_at(stations_in, (mwIndex)i); }
    section.width = field_value(section_in, "width", 0);
    section.bottom_width = field_value(section_in, "bottom_width", 0);
    section.side_slope = field_value(section_in, "side_slope", 0);
    section.diameter = field_value(section_in, "diameter", 0);
    section.kind = (int32_t)integer(field_value(section_in, "kind", 0), INT32_MIN, INT32_MAX);
    reach.discharge = field_value(reach_in, "discharge", 0);
    reach.n = field_value(reach_in, "n", 0);
    reach.slope = field_value(reach_in, "slope", 0);
    reach.k = field_value(reach_in, "k", 0);
    reach.g = field_value(reach_in, "g", 0);
    code = rm_fluidchannel_standard_step_profile(&section, &reach, number(depth_in, 0), stations, n, n,
                                                 mxGetPr(out), detail);
    mxFree(stations);
    return code;
}

static void standard_step_profile_call(int nlhs, mxArray *plhs[], const mxArray *prhs[]) {
    const mxArray *section_in = prhs[1];
    const mxArray *reach_in = prhs[2];
    const mxArray *depth_in = prhs[3];
    const mxArray *stations_in = prhs[4];
    if (!mxIsStruct(section_in) || !mxIsStruct(reach_in)) { invalid("Expected struct inputs"); }
    if (mxGetNumberOfElements(depth_in) != 1 || (!mxIsDouble(depth_in) && !mxIsSingle(depth_in))) {
        invalid("depth must be a real scalar");
    }
    plain_vector_check(stations_in);
    const int single = mxIsSingle(section_in) || mxIsSingle(reach_in) || mxIsSingle(depth_in) ||
                       mxIsSingle(stations_in);
    const size_t n = mxGetNumberOfElements(stations_in);
    const mwSize rows = (mwSize)mxGetM(stations_in);
    const mwSize cols = (mwSize)mxGetN(stations_in);
    rm_fluidchannel_error_detail detail = {0};
    int32_t code = 0;
    plhs[0] = mxCreateNumericMatrix(rows, cols, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (single) {
        code = standard_step_profile_f32(section_in, reach_in, depth_in, stations_in, n, plhs[0], &detail);
    } else {
        code = standard_step_profile_f64(section_in, reach_in, depth_in, stations_in, n, plhs[0], &detail);
    }
    if (code != 0) {
        mxDestroyArray(plhs[0]);
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        if (nlhs > 1) { plhs[1] = error_detail(code, &detail); }
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char command[128];
    if (nrhs == 5 && nlhs <= 2 && mxIsChar(prhs[0]) && mxGetString(prhs[0], command, sizeof(command)) == 0 &&
        strcmp(command, "standard_step_profile") == 0) {
        if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
        standard_step_profile_call(nlhs, plhs, prhs);
        return;
    }
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], command, sizeof(command)) != 0) { invalid("Expected command name"); }
    if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    if (strcmp(command, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_fluidchannel_version()); return;
    }
    const mwSize count = sizeof(entries) / sizeof(entries[0]);
    if (strcmp(command, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix(1, count + 1);
        for (mwIndex j = 0; j < count; ++j) { mxSetCell(plhs[0], j, mxCreateString(entries[j].name)); }
        mxSetCell(plhs[0], count, mxCreateString("standard_step_profile"));
        return;
    }
    const Entry *entry = find_entry(command);
    if (entry == NULL || nrhs - 1 != entry->count) { invalid("Unknown function or wrong input count"); }
    evaluate(entry, nlhs, plhs, nrhs, prhs);
}
