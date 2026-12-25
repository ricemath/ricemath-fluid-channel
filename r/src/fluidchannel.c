/* .Call entry points of the R package. They call the C library of capi/ and nothing else. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <string.h>
#include "ricemath_fluid_channel_uncertain.h"
#include "ricemath_fluidchannel_expansion.h"
#include "table.h"
#include "ptable.h"

static int whole(double x)
{
    return isfinite(x) && x == floor(x) && fabs(x) < 1e6;
}

static int fill_section(SEXP v, rm_fluidchannel_section *s, rm_fluidchannel_section_f32 *f)
{
    const double *x = REAL(v);
    if (XLENGTH(v) != 5 || !whole(x[4])) {
        return 0;
    }
    s->width = x[0]; s->bottom_width = x[1]; s->side_slope = x[2]; s->diameter = x[3];
    s->kind = (int32_t)x[4];
    f->width = (float)x[0]; f->bottom_width = (float)x[1]; f->side_slope = (float)x[2];
    f->diameter = (float)x[3]; f->kind = s->kind;
    return 1;
}

static int fill_culvert(SEXP v, rm_fluidchannel_culvert *c, rm_fluidchannel_culvert_f32 *f)
{
    const double *x = REAL(v);
    if (XLENGTH(v) != 7 || !whole(x[6])) {
        return 0;
    }
    c->diameter = x[0]; c->span = x[1]; c->rise = x[2]; c->length = x[3]; c->n = x[4];
    c->entrance_loss = x[5]; c->barrel = (int32_t)x[6];
    f->diameter = (float)x[0]; f->span = (float)x[1]; f->rise = (float)x[2];
    f->length = (float)x[3]; f->n = (float)x[4]; f->entrance_loss = (float)x[5];
    f->barrel = c->barrel;
    return 1;
}

static int fill_reach(SEXP v, rm_fluidchannel_reach *r, rm_fluidchannel_reach_f32 *f)
{
    const double *x = REAL(v);
    if (XLENGTH(v) != 5) {
        return 0;
    }
    r->discharge = x[0]; r->n = x[1]; r->slope = x[2]; r->k = x[3]; r->g = x[4];
    f->discharge = (float)x[0]; f->n = (float)x[1]; f->slope = (float)x[2];
    f->k = (float)x[3]; f->g = (float)x[4];
    return 1;
}

/* fc_call(name, prefix, reach, args, single) returns list(status, value, field).
 * A rejected input does not stop R: the status says what the C library found. A malformed
 * call (wrong lengths or types) stops with an R error before the C library is reached. */
SEXP fc_call(SEXP name, SEXP prefix, SEXP reach, SEXP args, SEXP single)
{
    const fc_entry *entry = NULL;
    size_t i, n, count;
    rm_fluidchannel_section sec;
    rm_fluidchannel_section_f32 sec32;
    rm_fluidchannel_culvert cul;
    rm_fluidchannel_culvert_f32 cul32;
    rm_fluidchannel_reach rch;
    rm_fluidchannel_reach_f32 rch32;
    rm_fluidchannel_error_detail detail;
    const void *p1 = NULL, *p2 = NULL;
    double out[FC_MAX_OUT];
    int use32;
    int32_t code;
    SEXP result, value, field, status, names;

    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(args) != REALSXP
        || TYPEOF(single) != LGLSXP || XLENGTH(single) != 1) {
        error("bad call");
    }
    for (i = 0; i < sizeof fc_table / sizeof fc_table[0]; i++) {
        if (strcmp(fc_table[i].name, CHAR(STRING_ELT(name, 0))) == 0) {
            entry = &fc_table[i];
        }
    }
    if (entry == NULL) {
        error("unknown function");
    }
    use32 = LOGICAL(single)[0] == 1;
    if (entry->prefix == 1) {
        if (TYPEOF(prefix) != REALSXP || !fill_section(prefix, &sec, &sec32)) {
            error("bad section");
        }
        p1 = use32 ? (const void *)&sec32 : (const void *)&sec;
    } else if (entry->prefix == 2) {
        if (TYPEOF(prefix) != REALSXP || !fill_culvert(prefix, &cul, &cul32)) {
            error("bad culvert");
        }
        p1 = use32 ? (const void *)&cul32 : (const void *)&cul;
    }
    if (entry->reach) {
        if (TYPEOF(reach) != REALSXP || !fill_reach(reach, &rch, &rch32)) {
            error("bad reach");
        }
        p2 = use32 ? (const void *)&rch32 : (const void *)&rch;
    }
    n = (size_t)XLENGTH(args);
    if (n > FC_MAX_IN - 1) {
        error("too many values");
    }
    if (entry->profile && n < 2) {
        error("stations need at least one value");
    }
    count = entry->profile ? n - 1 : 1;
    memset(&detail, 0, sizeof detail);
    memset(out, 0, sizeof out);
    code = (use32 ? entry->w32 : entry->w64)(p1, p2, REAL(args), n, out, &detail);

    PROTECT(result = allocVector(VECSXP, 3));
    PROTECT(names = allocVector(STRSXP, 3));
    SET_STRING_ELT(names, 0, mkChar("status"));
    SET_STRING_ELT(names, 1, mkChar("value"));
    SET_STRING_ELT(names, 2, mkChar("field"));
    setAttrib(result, R_NamesSymbol, names);
    PROTECT(status = ScalarInteger((int)code));
    PROTECT(value = allocVector(REALSXP, code == 0 ? (R_xlen_t)count : 0));
    for (i = 0; code == 0 && i < count; i++) {
        REAL(value)[i] = out[i];
    }
    detail.field[sizeof detail.field - 1] = '\0';
    PROTECT(field = mkString(detail.field));
    SET_VECTOR_ELT(result, 0, status);
    SET_VECTOR_ELT(result, 1, value);
    SET_VECTOR_ELT(result, 2, field);
    UNPROTECT(5);
    return result;
}

/* fc_propagate(name, prefix, reach, args, sd, corr, single) calls the _propagate entry point.
 * sd has one value per input slot (structure fields first, in the C order); corr is NULL or a
 * row-major matrix of that size. It returns list(status, value, std_dev, note, grad, field). */
SEXP fc_propagate(SEXP name, SEXP prefix, SEXP reach, SEXP args, SEXP sd, SEXP corr, SEXP single)
{
    const fc_pentry *entry = NULL;
    size_t i, n, m;
    rm_fluidchannel_section sec;
    rm_fluidchannel_section_f32 sec32;
    rm_fluidchannel_culvert cul;
    rm_fluidchannel_culvert_f32 cul32;
    rm_fluidchannel_reach rch;
    rm_fluidchannel_reach_f32 rch32;
    rm_fluidchannel_error_detail detail;
    const void *p1 = NULL, *p2 = NULL;
    double out[2 + FC_MAX_PROP];
    int32_t note = 0, code;
    int use32;
    SEXP result, names, grad;

    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(args) != REALSXP
        || TYPEOF(sd) != REALSXP || TYPEOF(single) != LGLSXP || XLENGTH(single) != 1) {
        error("bad call");
    }
    m = (size_t)XLENGTH(sd);
    if (m > FC_MAX_PROP || (corr != R_NilValue
        && (TYPEOF(corr) != REALSXP || (size_t)XLENGTH(corr) != m * m))) {
        error("bad deviations");
    }
    for (i = 0; i < sizeof fc_ptable / sizeof fc_ptable[0]; i++) {
        if (strcmp(fc_ptable[i].name, CHAR(STRING_ELT(name, 0))) == 0) {
            entry = &fc_ptable[i];
        }
    }
    if (entry == NULL) {
        error("unknown function");
    }
    use32 = LOGICAL(single)[0] == 1;
    if (entry->prefix == 1) {
        if (TYPEOF(prefix) != REALSXP || !fill_section(prefix, &sec, &sec32)) {
            error("bad section");
        }
        p1 = use32 ? (const void *)&sec32 : (const void *)&sec;
    } else if (entry->prefix == 2) {
        if (TYPEOF(prefix) != REALSXP || !fill_culvert(prefix, &cul, &cul32)) {
            error("bad culvert");
        }
        p1 = use32 ? (const void *)&cul32 : (const void *)&cul;
    }
    if (entry->reach) {
        if (TYPEOF(reach) != REALSXP || !fill_reach(reach, &rch, &rch32)) {
            error("bad reach");
        }
        p2 = use32 ? (const void *)&rch32 : (const void *)&rch;
    }
    n = (size_t)XLENGTH(args);
    memset(&detail, 0, sizeof detail);
    memset(out, 0, sizeof out);
    code = (use32 ? entry->w32 : entry->w64)(p1, p2, REAL(args), n, REAL(sd),
        corr == R_NilValue ? NULL : REAL(corr), m, out, &note, &detail);
    detail.field[sizeof detail.field - 1] = '\0';

    PROTECT(result = allocVector(VECSXP, 6));
    PROTECT(names = allocVector(STRSXP, 6));
    SET_STRING_ELT(names, 0, mkChar("status"));
    SET_STRING_ELT(names, 1, mkChar("value"));
    SET_STRING_ELT(names, 2, mkChar("std_dev"));
    SET_STRING_ELT(names, 3, mkChar("note"));
    SET_STRING_ELT(names, 4, mkChar("grad"));
    SET_STRING_ELT(names, 5, mkChar("field"));
    setAttrib(result, R_NamesSymbol, names);
    PROTECT(grad = allocVector(REALSXP, (R_xlen_t)m));
    for (i = 0; i < m; i++) {
        REAL(grad)[i] = out[2 + i];
    }
    SET_VECTOR_ELT(result, 0, ScalarInteger((int)code));
    SET_VECTOR_ELT(result, 1, ScalarReal(out[0]));
    SET_VECTOR_ELT(result, 2, ScalarReal(out[1]));
    SET_VECTOR_ELT(result, 3, ScalarInteger((int)note));
    SET_VECTOR_ELT(result, 4, grad);
    SET_VECTOR_ELT(result, 5, mkString(detail.field));
    UNPROTECT(3);
    return result;
}

SEXP fc_note_text(SEXP note)
{
    const char *text = rm_fluidchannel_note_text((int32_t)asInteger(note));
    return mkString(text == NULL ? "" : text);
}

SEXP fc_version(void)
{
    return mkString(rm_fluidchannel_version());
}

SEXP fc_error_kind_name(SEXP code)
{
    return mkString(rm_fluidchannel_error_kind_name(asInteger(code)));
}

static const R_CallMethodDef call_methods[] = {
    {"fc_call", (DL_FUNC)&fc_call, 5},
    {"fc_propagate", (DL_FUNC)&fc_propagate, 7},
    {"fc_note_text", (DL_FUNC)&fc_note_text, 1},
    {"fc_version", (DL_FUNC)&fc_version, 0},
    {"fc_error_kind_name", (DL_FUNC)&fc_error_kind_name, 1},
    {NULL, NULL, 0}
};

void R_init_ricemathfluidchannel(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
