/* .Call wrappers over the C library of capi/. No work is done here except moving data. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include <stdlib.h>
#include <stdint.h>
#include "ricemath_fortranio.h"

#define FAIL(st, d) Rf_errorcall(R_NilValue, "fortranio error %d (%s): %s", (int)(st), (d).arg, (d).reason)

static void check(int32_t st, const rm_fortranio_detail *d) {
    if (st != RM_FORTRANIO_OK) {
        FAIL(st, *d);
    }
}

static const char *str1(SEXP s) {
    if (TYPEOF(s) != STRSXP || XLENGTH(s) != 1 || STRING_ELT(s, 0) == NA_STRING) {
        Rf_error("a single string is needed");
    }
    return CHAR(STRING_ELT(s, 0));
}

static int int1(SEXP s) {
    if ((TYPEOF(s) != INTSXP && TYPEOF(s) != REALSXP && TYPEOF(s) != LGLSXP) || XLENGTH(s) != 1) {
        Rf_error("a single number is needed");
    }
    double v = Rf_asReal(s);
    if (ISNAN(v) || v < -2147483647.0 || v > 2147483647.0) {
        Rf_error("number out of range");
    }
    return (int)v;
}

static size_t usz(SEXP s) {
    double v = Rf_asReal(s);
    if (ISNAN(v) || v < 0 || v > 9007199254740992.0) {
        Rf_error("size out of range");
    }
    return (size_t)v;
}

SEXP C_parse_real_free(SEXP text, SEXP single) {
    const char *t = str1(text);
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    int32_t st;
    double r;
    if (Rf_asLogical(single) == 1) {
        float f = 0;
        st = rm_fortranio_parse_real_free_f32(t, strlen(t), &f, &d);
        r = f;
    } else {
        r = 0;
        st = rm_fortranio_parse_real_free(t, strlen(t), &r, &d);
    }
    check(st, &d);
    return Rf_ScalarReal(r);
}

SEXP C_parse_real_field(SEXP text, SEXP w, SEXP dd, SEXP scale, SEXP bz, SEXP single) {
    const char *t = str1(text);
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    int32_t st;
    double r = 0;
    if (Rf_asLogical(single) == 1) {
        float f = 0;
        st = rm_fortranio_parse_real_field_f32(t, strlen(t), usz(w), usz(dd), int1(scale), int1(bz), &f, &d);
        r = f;
    } else {
        st = rm_fortranio_parse_real_field(t, strlen(t), usz(w), usz(dd), int1(scale), int1(bz), &r, &d);
    }
    check(st, &d);
    return Rf_ScalarReal(r);
}

SEXP C_parse_int_field(SEXP text, SEXP w, SEXP bz) {
    const char *t = str1(text);
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    int64_t v = 0;
    check(rm_fortranio_parse_int_field(t, strlen(t), usz(w), int1(bz), &v, &d), &d);
    return Rf_ScalarReal((double)v);
}

SEXP C_parse_radix_field(SEXP text, SEXP w, SEXP radix, SEXP bz) {
    const char *t = str1(text);
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    uint64_t v = 0;
    check(rm_fortranio_parse_radix_field(t, strlen(t), usz(w), (uint32_t)int1(radix), int1(bz), &v, &d), &d);
    return Rf_ScalarReal((double)v);
}

SEXP C_parse_logical_field(SEXP text, SEXP w) {
    const char *t = str1(text);
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    int32_t v = 0;
    check(rm_fortranio_parse_logical_field(t, strlen(t), usz(w), &v, &d), &d);
    return Rf_ScalarLogical(v != 0);
}

/* Text-returning calls: one retry with the size the library asked for. */
typedef int32_t (*text_call)(void *, char *, size_t, size_t *, rm_fortranio_detail *);

static SEXP run_text(text_call fn, void *ctx) {
    size_t cap = 4096, needed = 0;
    rm_fortranio_detail d;
    for (int pass = 0; pass < 2; pass++) {
        char *buf = R_alloc(cap + 1, 1);
        memset(&d, 0, sizeof d);
        int32_t st = fn(ctx, buf, cap, &needed, &d);
        if (st == RM_FORTRANIO_OK) {
            return Rf_mkCharLenCE(buf, (int)strlen(buf), CE_UTF8);
        }
        if (st == RM_FORTRANIO_LENGTH && needed > cap && pass == 0) {
            cap = needed + 1;
            continue;
        }
        FAIL(st, d);
    }
    return R_NilValue;
}

struct two { const char *t; size_t n; double x; size_t k; int32_t e; };

static int32_t call_fixed(void *c, char *o, size_t cap, size_t *nd, rm_fortranio_detail *d) {
    struct two *s = c;
    return rm_fortranio_digits_fixed(s->x, s->k, o, cap, nd, d);
}
static int32_t call_exp(void *c, char *o, size_t cap, size_t *nd, rm_fortranio_detail *d) {
    struct two *s = c;
    return rm_fortranio_digits_exp(s->x, s->k, o, cap, nd, &s->e, d);
}
static int32_t call_tabs(void *c, char *o, size_t cap, size_t *nd, rm_fortranio_detail *d) {
    struct two *s = c;
    return rm_fortranio_expand_tabs(s->t, s->n, o, cap, nd, d);
}
static int32_t call_trim(void *c, char *o, size_t cap, size_t *nd, rm_fortranio_detail *d) {
    struct two *s = c;
    return rm_fortranio_trim(s->t, s->n, o, cap, nd, d);
}

SEXP C_digits_fixed(SEXP x, SEXP dd) {
    struct two s = {NULL, 0, Rf_asReal(x), usz(dd), 0};
    return Rf_ScalarString(run_text(call_fixed, &s));
}

SEXP C_digits_exp(SEXP x, SEXP n) {
    struct two s = {NULL, 0, Rf_asReal(x), usz(n), 0};
    SEXP dig = PROTECT(Rf_ScalarString(run_text(call_exp, &s)));
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 2));
    SET_VECTOR_ELT(out, 0, dig);
    SET_VECTOR_ELT(out, 1, Rf_ScalarInteger(s.e));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SET_STRING_ELT(names, 0, Rf_mkChar("digits"));
    SET_STRING_ELT(names, 1, Rf_mkChar("exponent"));
    Rf_setAttrib(out, R_NamesSymbol, names);
    UNPROTECT(3);
    return out;
}

SEXP C_expand_tabs(SEXP text) {
    const char *t = str1(text);
    struct two s = {t, strlen(t), 0, 0, 0};
    return Rf_ScalarString(run_text(call_tabs, &s));
}

SEXP C_trim(SEXP text) {
    const char *t = str1(text);
    struct two s = {t, strlen(t), 0, 0, 0};
    return Rf_ScalarString(run_text(call_trim, &s));
}

/* ---- values ---- */

static int kind_code(const char *k, size_t *width) {
    *width = 0;
    if (!strcmp(k, "i4")) return RM_FORTRANIO_KIND_INT4;
    if (!strcmp(k, "i8")) return RM_FORTRANIO_KIND_INT8;
    if (!strcmp(k, "r4")) return RM_FORTRANIO_KIND_REAL4;
    if (!strcmp(k, "r8")) return RM_FORTRANIO_KIND_REAL8;
    if (!strcmp(k, "c4")) return RM_FORTRANIO_KIND_COMPLEX4;
    if (!strcmp(k, "c8")) return RM_FORTRANIO_KIND_COMPLEX8;
    if (!strcmp(k, "l")) return RM_FORTRANIO_KIND_LOGICAL;
    if (k[0] == 'a') {
        char *end = NULL;
        long w = k[1] ? strtol(k + 1, &end, 10) : 0;
        if (k[1] && (*end != 0 || w < 0 || w > 1000000)) Rf_error("bad kind '%s'", k);
        *width = (size_t)w;
        return RM_FORTRANIO_KIND_TEXT;
    }
    Rf_error("unknown kind '%s'", k);
    return -1;
}

static rm_fortranio_value *values_from(SEXP vals, SEXP kinds, int reading, size_t *n) {
    if (TYPEOF(kinds) != STRSXP) Rf_error("kinds must be a character vector");
    if (!reading && (TYPEOF(vals) != VECSXP || XLENGTH(vals) != XLENGTH(kinds))) {
        Rf_error("values must be a list as long as kinds");
    }
    *n = (size_t)XLENGTH(kinds);
    rm_fortranio_value *v = (rm_fortranio_value *)R_alloc(*n ? *n : 1, sizeof *v);
    memset(v, 0, (*n ? *n : 1) * sizeof *v);
    for (size_t i = 0; i < *n; i++) {
        size_t w;
        v[i].kind = kind_code(CHAR(STRING_ELT(kinds, (R_xlen_t)i)), &w);
        if (v[i].kind == RM_FORTRANIO_KIND_TEXT) {
            v[i].text_len = w;
            if (reading) {
                v[i].text = R_alloc(w + 1, 1);
                memset(v[i].text, ' ', w);
            }
        }
        if (reading) continue;
        SEXP e = VECTOR_ELT(vals, (R_xlen_t)i);
        if (XLENGTH(e) != 1) Rf_error("each value must have length 1");
        switch (v[i].kind) {
        case RM_FORTRANIO_KIND_INT4:
        case RM_FORTRANIO_KIND_INT8:
            if (TYPEOF(e) == STRSXP) {
                v[i].i = (int64_t)strtoll(CHAR(STRING_ELT(e, 0)), NULL, 10);
            } else {
                double x = Rf_asReal(e);
                if (ISNAN(x) || x < -9007199254740992.0 || x > 9007199254740992.0) Rf_error("integer out of range");
                v[i].i = (int64_t)x;
            }
            break;
        case RM_FORTRANIO_KIND_REAL4:
        case RM_FORTRANIO_KIND_REAL8:
            v[i].re = Rf_asReal(e);
            break;
        case RM_FORTRANIO_KIND_COMPLEX4:
        case RM_FORTRANIO_KIND_COMPLEX8: {
            if (TYPEOF(e) == CPLXSXP) {
                v[i].re = COMPLEX(e)[0].r;
                v[i].im = COMPLEX(e)[0].i;
            } else {
                v[i].re = Rf_asReal(e);
            }
            break;
        }
        case RM_FORTRANIO_KIND_LOGICAL:
            v[i].i = Rf_asLogical(e) == 1;
            break;
        default:
            if (TYPEOF(e) != STRSXP) Rf_error("text value must be a string");
            v[i].text = (char *)CHAR(STRING_ELT(e, 0));
            v[i].text_len = strlen(v[i].text);
        }
    }
    return v;
}

static SEXP values_to(const rm_fortranio_value *v, size_t n) {
    SEXP out = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) {
        SEXP e;
        switch (v[i].kind) {
        case RM_FORTRANIO_KIND_INT4:
        case RM_FORTRANIO_KIND_INT8:
            e = Rf_ScalarReal((double)v[i].i);
            break;
        case RM_FORTRANIO_KIND_REAL4:
        case RM_FORTRANIO_KIND_REAL8:
            e = Rf_ScalarReal(v[i].re);
            break;
        case RM_FORTRANIO_KIND_COMPLEX4:
        case RM_FORTRANIO_KIND_COMPLEX8:
            e = Rf_allocVector(CPLXSXP, 1);
            COMPLEX(e)[0].r = v[i].re;
            COMPLEX(e)[0].i = v[i].im;
            break;
        case RM_FORTRANIO_KIND_LOGICAL:
            e = Rf_ScalarLogical(v[i].i != 0);
            break;
        default:
            e = Rf_ScalarString(Rf_mkCharLenCE(v[i].text, (int)v[i].text_len, CE_UTF8));
        }
        SET_VECTOR_ELT(out, (R_xlen_t)i, e);
    }
    UNPROTECT(1);
    return out;
}

struct wr {
    const rm_fortranio_format *fmt;
    const rm_fortranio_value *v;
    size_t n;
    size_t line;
    int list;
};

static int32_t call_write(void *c, char *o, size_t cap, size_t *nd, rm_fortranio_detail *d) {
    struct wr *w = c;
    if (w->list) return rm_fortranio_list_write(w->v, w->n, w->line, o, cap, nd, d);
    return rm_fortranio_format_write(w->fmt, w->v, w->n, o, cap, nd, d);
}

/* Returns the whole text; R splits it into records. */
SEXP C_write_formatted(SEXP fmt, SEXP vals, SEXP kinds) {
    const char *f = str1(fmt);
    size_t n;
    rm_fortranio_value *v = values_from(vals, kinds, 0, &n);
    rm_fortranio_format *h = NULL;
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    int32_t st = rm_fortranio_format_parse(f, strlen(f), &h, &d);
    if (st != RM_FORTRANIO_OK) FAIL(st, d);
    /* run_text may raise an R error; the handle is freed by a pre-check pass below. */
    size_t cap = 4096, needed = 0;
    char *buf = NULL;
    for (int pass = 0; pass < 2; pass++) {
        buf = R_alloc(cap + 1, 1);
        memset(&d, 0, sizeof d);
        st = rm_fortranio_format_write(h, v, n, buf, cap, &needed, &d);
        if (st == RM_FORTRANIO_LENGTH && needed > cap && pass == 0) {
            cap = needed + 1;
            continue;
        }
        break;
    }
    rm_fortranio_format_free(h);
    if (st != RM_FORTRANIO_OK) FAIL(st, d);
    return Rf_ScalarString(Rf_mkCharLenCE(buf, (int)strlen(buf), CE_UTF8));
}

SEXP C_write_list(SEXP vals, SEXP kinds, SEXP line) {
    size_t n;
    rm_fortranio_value *v = values_from(vals, kinds, 0, &n);
    struct wr w = {NULL, v, n, usz(line), 1};
    return Rf_ScalarString(run_text(call_write, &w));
}

SEXP C_read_formatted(SEXP fmt, SEXP text, SEXP kinds) {
    const char *f = str1(fmt);
    const char *t = str1(text);
    size_t n;
    rm_fortranio_value *v = values_from(R_NilValue, kinds, 1, &n);
    rm_fortranio_format *h = NULL;
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    int32_t st = rm_fortranio_format_parse(f, strlen(f), &h, &d);
    if (st != RM_FORTRANIO_OK) FAIL(st, d);
    st = rm_fortranio_format_read(h, t, strlen(t), v, n, &d);
    rm_fortranio_format_free(h);
    if (st != RM_FORTRANIO_OK) FAIL(st, d);
    return values_to(v, n);
}

SEXP C_read_list(SEXP text, SEXP kinds, SEXP comma) {
    const char *t = str1(text);
    size_t n;
    rm_fortranio_value *v = values_from(R_NilValue, kinds, 1, &n);
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    uint8_t *def = (uint8_t *)R_alloc(n ? n : 1, 1);
    memset(def, 0, n ? n : 1);
    check(rm_fortranio_list_read(t, strlen(t), Rf_asLogical(comma) == 1, v, n, def, &d), &d);
    SEXP out = PROTECT(values_to(v, n));
    SEXP dl = PROTECT(Rf_allocVector(LGLSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) LOGICAL(dl)[i] = def[i] != 0;
    Rf_setAttrib(out, Rf_install("defaulted"), dl);
    UNPROTECT(2);
    return out;
}

/* ---- records ---- */

SEXP C_read_records(SEXP data, SEXP marker, SEXP endian) {
    if (TYPEOF(data) != RAWSXP) Rf_error("data must be a raw vector");
    rm_fortranio_records *h = NULL;
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    int32_t st = rm_fortranio_records_new(RAW(data), (size_t)XLENGTH(data), int1(marker), int1(endian), &h, &d);
    if (st != RM_FORTRANIO_OK) FAIL(st, d);
    SEXP list = PROTECT(Rf_allocVector(VECSXP, 0));
    R_xlen_t count = 0, room = 0;
    size_t cap = 1024;
    uint8_t *buf = (uint8_t *)R_alloc(cap, 1);
    for (;;) {
        size_t needed = 0;
        int32_t has = 0;
        memset(&d, 0, sizeof d);
        st = rm_fortranio_records_next(h, buf, cap, &needed, &has, &d);
        if (st == RM_FORTRANIO_LENGTH && needed > cap) {
            cap = needed;
            buf = (uint8_t *)R_alloc(cap, 1);
            continue;
        }
        if (st != RM_FORTRANIO_OK || !has) break;
        size_t len = needed;
        SEXP rec = PROTECT(Rf_allocVector(RAWSXP, (R_xlen_t)len));
        if (len) memcpy(RAW(rec), buf, len);
        if (count == room) {
            room = room ? room * 2 : 16;
            SEXP bigger = PROTECT(Rf_allocVector(VECSXP, room));
            for (R_xlen_t k = 0; k < count; k++) SET_VECTOR_ELT(bigger, k, VECTOR_ELT(list, k));
            UNPROTECT(2);
            list = PROTECT(bigger);
            PROTECT(rec);
        }
        SET_VECTOR_ELT(list, count++, rec);
        UNPROTECT(1);
    }
    rm_fortranio_records_free(h);
    if (st != RM_FORTRANIO_OK) FAIL(st, d);
    SEXP out = PROTECT(Rf_allocVector(VECSXP, count));
    for (R_xlen_t k = 0; k < count; k++) SET_VECTOR_ELT(out, k, VECTOR_ELT(list, k));
    UNPROTECT(2);
    return out;
}

SEXP C_write_records(SEXP recs, SEXP marker, SEXP endian) {
    if (TYPEOF(recs) != VECSXP) Rf_error("records must be a list of raw vectors");
    rm_fortranio_writer *h = NULL;
    rm_fortranio_detail d;
    memset(&d, 0, sizeof d);
    int32_t st = rm_fortranio_writer_new(int1(marker), int1(endian), &h, &d);
    if (st != RM_FORTRANIO_OK) FAIL(st, d);
    for (R_xlen_t k = 0; k < XLENGTH(recs) && st == RM_FORTRANIO_OK; k++) {
        SEXP r = VECTOR_ELT(recs, k);
        if (TYPEOF(r) != RAWSXP) {
            rm_fortranio_writer_free(h);
            Rf_error("each record must be a raw vector");
        }
        memset(&d, 0, sizeof d);
        st = rm_fortranio_writer_write(h, RAW(r), (size_t)XLENGTH(r), &d);
    }
    size_t needed = 0;
    if (st == RM_FORTRANIO_OK) {
        memset(&d, 0, sizeof d);
        st = rm_fortranio_writer_bytes(h, NULL, 0, &needed, &d);
        if (st == RM_FORTRANIO_LENGTH || st == RM_FORTRANIO_NULL_POINTER) st = RM_FORTRANIO_OK;
    }
    SEXP out = R_NilValue;
    if (st == RM_FORTRANIO_OK) {
        uint8_t *buf = (uint8_t *)R_alloc(needed ? needed : 1, 1);
        memset(&d, 0, sizeof d);
        st = rm_fortranio_writer_bytes(h, buf, needed, &needed, &d);
        if (st == RM_FORTRANIO_OK) {
            out = PROTECT(Rf_allocVector(RAWSXP, (R_xlen_t)needed));
            if (needed) memcpy(RAW(out), buf, needed);
            UNPROTECT(1);
        }
    }
    rm_fortranio_writer_free(h);
    if (st != RM_FORTRANIO_OK) FAIL(st, d);
    return out;
}

/* ---- compare and replay ---- */

static int options_from(SEXP o, rm_fortranio_compare_options *c, const rm_fortranio_compare_options **p) {
    *p = NULL;
    if (o == R_NilValue) return 0;
    if (TYPEOF(o) != REALSXP || XLENGTH(o) != 5) Rf_error("options must be five numbers");
    c->abs_tol = REAL(o)[0];
    c->rel_tol = REAL(o)[1];
    c->printed_digits = (int32_t)REAL(o)[2];
    c->nan_equal = (int32_t)REAL(o)[3];
    c->exact_blanks = (int32_t)REAL(o)[4];
    *p = c;
    return 1;
}

static SEXP report(const char *buf, int32_t eq) {
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 2));
    SET_VECTOR_ELT(out, 0, Rf_ScalarLogical(eq != 0));
    SET_VECTOR_ELT(out, 1, Rf_ScalarString(Rf_mkCharLenCE(buf, (int)strlen(buf), CE_UTF8)));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
    SET_STRING_ELT(names, 0, Rf_mkChar("equal"));
    SET_STRING_ELT(names, 1, Rf_mkChar("report"));
    Rf_setAttrib(out, R_NamesSymbol, names);
    UNPROTECT(2);
    return out;
}

SEXP C_compare_text(SEXP a, SEXP b, SEXP opts) {
    const char *x = str1(a), *y = str1(b);
    rm_fortranio_compare_options c;
    const rm_fortranio_compare_options *p;
    options_from(opts, &c, &p);
    size_t cap = 4096, needed = 0;
    rm_fortranio_detail d;
    for (int pass = 0; pass < 2; pass++) {
        char *buf = R_alloc(cap + 1, 1);
        int32_t eq = 0;
        memset(&d, 0, sizeof d);
        int32_t st = rm_fortranio_compare_text(x, strlen(x), y, strlen(y), p, buf, cap, &needed, &eq, &d);
        if (st == RM_FORTRANIO_OK) return report(buf, eq);
        if (st == RM_FORTRANIO_LENGTH && needed > cap && pass == 0) {
            cap = needed + 1;
            continue;
        }
        FAIL(st, d);
    }
    return R_NilValue;
}

SEXP C_compare_arrays(SEXP a, SEXP b, SEXP shape, SEXP opts, SEXP single) {
    if (TYPEOF(a) != REALSXP || TYPEOF(b) != REALSXP || XLENGTH(a) != XLENGTH(b)) {
        Rf_error("a and b must be numeric vectors of the same length");
    }
    R_xlen_t n = XLENGTH(a);
    if (TYPEOF(shape) != REALSXP && TYPEOF(shape) != INTSXP) Rf_error("shape must be numbers");
    size_t nd = (size_t)XLENGTH(shape);
    size_t *sh = (size_t *)R_alloc(nd ? nd : 1, sizeof(size_t));
    for (size_t i = 0; i < nd; i++) {
        double v = TYPEOF(shape) == REALSXP ? REAL(shape)[i] : (double)INTEGER(shape)[i];
        if (ISNAN(v) || v < 0) Rf_error("bad shape");
        sh[i] = (size_t)v;
    }
    rm_fortranio_compare_options c;
    const rm_fortranio_compare_options *p;
    options_from(opts, &c, &p);
    int f32 = Rf_asLogical(single) == 1;
    float *fa = NULL, *fb = NULL;
    if (f32) {
        fa = (float *)R_alloc(n ? n : 1, sizeof(float));
        fb = (float *)R_alloc(n ? n : 1, sizeof(float));
        for (R_xlen_t i = 0; i < n; i++) {
            fa[i] = (float)REAL(a)[i];
            fb[i] = (float)REAL(b)[i];
        }
    }
    size_t cap = 4096, needed = 0;
    rm_fortranio_detail d;
    for (int pass = 0; pass < 2; pass++) {
        char *buf = R_alloc(cap + 1, 1);
        int32_t eq = 0;
        memset(&d, 0, sizeof d);
        int32_t st = f32 ? rm_fortranio_compare_arrays_f32(fa, fb, (size_t)n, sh, nd, p, buf, cap, &needed, &eq, &d)
                         : rm_fortranio_compare_arrays(REAL(a), REAL(b), (size_t)n, sh, nd, p, buf, cap, &needed, &eq, &d);
        if (st == RM_FORTRANIO_OK) return report(buf, eq);
        if (st == RM_FORTRANIO_LENGTH && needed > cap && pass == 0) {
            cap = needed + 1;
            continue;
        }
        FAIL(st, d);
    }
    return R_NilValue;
}

SEXP C_replay_report(SEXP cases, SEXP abs_tol, SEXP rel_tol) {
    if (TYPEOF(cases) != RAWSXP) Rf_error("cases must be a raw vector");
    size_t cap = 4096, needed = 0;
    rm_fortranio_detail d;
    for (int pass = 0; pass < 2; pass++) {
        char *buf = R_alloc(cap + 1, 1);
        int32_t eq = 0;
        memset(&d, 0, sizeof d);
        int32_t st = rm_fortranio_replay_report(RAW(cases), (size_t)XLENGTH(cases), Rf_asReal(abs_tol), Rf_asReal(rel_tol),
                                                buf, cap, &needed, &eq, &d);
        if (st == RM_FORTRANIO_OK) return report(buf, eq);
        if (st == RM_FORTRANIO_LENGTH && needed > cap && pass == 0) {
            cap = needed + 1;
            continue;
        }
        FAIL(st, d);
    }
    return R_NilValue;
}

#define CALLDEF(name, n) {#name, (DL_FUNC)&name, n}
static const R_CallMethodDef calls[] = {
    CALLDEF(C_parse_real_free, 2), CALLDEF(C_parse_real_field, 6), CALLDEF(C_parse_int_field, 3),
    CALLDEF(C_parse_radix_field, 4), CALLDEF(C_parse_logical_field, 2), CALLDEF(C_digits_fixed, 2),
    CALLDEF(C_digits_exp, 2), CALLDEF(C_expand_tabs, 1), CALLDEF(C_trim, 1), CALLDEF(C_write_formatted, 3),
    CALLDEF(C_write_list, 3), CALLDEF(C_read_formatted, 3), CALLDEF(C_read_list, 3), CALLDEF(C_read_records, 3),
    CALLDEF(C_write_records, 3), CALLDEF(C_compare_text, 3), CALLDEF(C_compare_arrays, 5),
    CALLDEF(C_replay_report, 3), {NULL, NULL, 0}};

void R_init_rmricefortranio(DllInfo *info) {
    R_registerRoutines(info, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
