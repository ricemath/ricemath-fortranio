/* MEX gateway over the C library of capi/. One entry point: ricemath_fortranio_mex(op, args...).
   The .m files of +ricemath/+fortranio check and shape their arguments and call this gateway. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "mex.h"
#include "ricemath_fortranio.h"

static void bad(const char *arg, const char *why)
{
    mexErrMsgIdAndTxt("ricemath:fortranio:invalid_input", "%s: %s", arg, why);
}

static void fail(int32_t st, const rm_fortranio_detail *d)
{
    const char *kind = st == RM_FORTRANIO_INVALID_INPUT ? "invalid_input"
                     : st == RM_FORTRANIO_LENGTH        ? "length"
                     : st == RM_FORTRANIO_OVERFLOW      ? "overflow"
                     : st == RM_FORTRANIO_NULL_POINTER  ? "null_pointer"
                                                        : "internal";
    char id[64];
    snprintf(id, sizeof id, "ricemath:fortranio:%s", kind);
    mexErrMsgIdAndTxt(id, "%s: %s (position %llu)", d->arg, d->reason, (unsigned long long)d->position);
}

static char *text_arg(const mxArray *a, const char *name, size_t *len)
{
    char *s;
    if (!mxIsChar(a) || mxGetM(a) > 1) bad(name, "must be a character row vector");
    s = mxArrayToString(a);
    if (s == NULL) bad(name, "cannot read the text");
    *len = strlen(s);
    return s;
}

static double num_arg(const mxArray *a, const char *name)
{
    if (!(mxIsNumeric(a) || mxIsLogical(a)) || mxIsComplex(a) || mxGetNumberOfElements(a) != 1)
        bad(name, "must be a real number");
    return mxGetScalar(a);
}

static size_t size_arg(const mxArray *a, const char *name)
{
    double v = num_arg(a, name);
    if (v < 0 || v != floor(v) || v > 9e15) bad(name, "must be a non-negative whole number");
    return (size_t)v;
}

static const double *vec_arg(const mxArray *a, const char *name, size_t n)
{
    if (!mxIsDouble(a) || mxGetNumberOfElements(a) != n) bad(name, "internal vector has the wrong size");
    return mxGetPr(a);
}

static mxArray *scalar_i64(int64_t v)
{
    mxArray *m = mxCreateNumericMatrix(1, 1, mxINT64_CLASS, mxREAL);
    *(int64_t *)mxGetData(m) = v;
    return m;
}

/* Grow-and-retry call of a C function that writes zero ended text into buf (cap bytes, need bytes wanted). */
#define GROW(call)                                                                                  \
    do {                                                                                            \
        cap = 256;                                                                                  \
        buf = (char *)mxMalloc(cap);                                                                \
        for (;;) {                                                                                  \
            need = 0;                                                                               \
            memset(&det, 0, sizeof det);                                                            \
            st = (call);                                                                            \
            if (st == RM_FORTRANIO_OK) break;                                                       \
            if (st == RM_FORTRANIO_LENGTH && need > cap) {                                          \
                cap = need;                                                                         \
                buf = (char *)mxRealloc(buf, cap);                                                  \
                continue;                                                                           \
            }                                                                                       \
            fail(st, &det);                                                                         \
        }                                                                                           \
    } while (0)

static rm_fortranio_compare_options *opts_arg(const mxArray *a, rm_fortranio_compare_options *o)
{
    const double *p;
    if (mxGetNumberOfElements(a) == 0) return NULL;
    p = vec_arg(a, "options", 5);
    o->abs_tol = p[0];
    o->rel_tol = p[1];
    o->printed_digits = (int32_t)p[2];
    o->nan_equal = (int32_t)p[3];
    o->exact_blanks = (int32_t)p[4];
    return o;
}

/* Values to write: kinds, ints (int64), res, ims, texts (cell). */
static rm_fortranio_value *values_in(const mxArray **a, size_t *n)
{
    size_t k;
    rm_fortranio_value *v;
    const double *kd, *re, *im;
    *n = mxGetNumberOfElements(a[0]);
    kd = vec_arg(a[0], "values", *n);
    if (!mxIsInt64(a[1]) || mxGetNumberOfElements(a[1]) != *n) bad("values", "internal vector has the wrong size");
    re = vec_arg(a[2], "values", *n);
    im = vec_arg(a[3], "values", *n);
    if (!mxIsCell(a[4]) || mxGetNumberOfElements(a[4]) != *n) bad("values", "internal vector has the wrong size");
    v = (rm_fortranio_value *)mxCalloc(*n + 1, sizeof *v);
    for (k = 0; k < *n; k++) {
        v[k].kind = (int32_t)kd[k];
        v[k].i = ((const int64_t *)mxGetData(a[1]))[k];
        v[k].re = re[k];
        v[k].im = im[k];
        if (v[k].kind == RM_FORTRANIO_KIND_TEXT) v[k].text = text_arg(mxGetCell(a[4], k), "values", &v[k].text_len);
    }
    return v;
}

/* Slots to read: kinds and text widths. */
static rm_fortranio_value *slots_in(const mxArray *kinds, const mxArray *widths, size_t *n)
{
    size_t k;
    rm_fortranio_value *v;
    const double *kd, *wd;
    *n = mxGetNumberOfElements(kinds);
    kd = vec_arg(kinds, "kinds", *n);
    wd = vec_arg(widths, "kinds", *n);
    v = (rm_fortranio_value *)mxCalloc(*n + 1, sizeof *v);
    for (k = 0; k < *n; k++) {
        v[k].kind = (int32_t)kd[k];
        if (v[k].kind == RM_FORTRANIO_KIND_TEXT) {
            v[k].text_len = (size_t)wd[k];
            v[k].text = (char *)mxCalloc(v[k].text_len + 1, 1);
        }
    }
    return v;
}

/* Outputs: ints, res, ims, texts at plhs[0..3]. */
static void values_out(mxArray **plhs, const rm_fortranio_value *v, size_t n)
{
    size_t k;
    mxArray *ii = mxCreateNumericMatrix(1, n, mxINT64_CLASS, mxREAL);
    mxArray *rr = mxCreateDoubleMatrix(1, n, mxREAL);
    mxArray *mm = mxCreateDoubleMatrix(1, n, mxREAL);
    mxArray *tt = mxCreateCellMatrix(1, n);
    for (k = 0; k < n; k++) {
        ((int64_t *)mxGetData(ii))[k] = v[k].i;
        mxGetPr(rr)[k] = v[k].re;
        mxGetPr(mm)[k] = v[k].im;
        if (v[k].kind == RM_FORTRANIO_KIND_TEXT) mxSetCell(tt, k, mxCreateString(v[k].text));
        else mxSetCell(tt, k, mxCreateString(""));
    }
    plhs[0] = ii;
    plhs[1] = rr;
    plhs[2] = mm;
    plhs[3] = tt;
}

static int is(const char *a, const char *b) { return strcmp(a, b) == 0; }

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char op[64], *buf, *t, *t2;
    size_t len, len2, cap, need, n;
    int32_t st;
    rm_fortranio_detail det;
    (void)nlhs;
    if (nrhs < 1 || !mxIsChar(prhs[0])) bad("op", "must be a name");
    mxGetString(prhs[0], op, sizeof op);
    memset(&det, 0, sizeof det);

    if (is(op, "parse_real_free") || is(op, "parse_real_free_f32")) {
        t = text_arg(prhs[1], "text", &len);
        if (is(op, "parse_real_free")) {
            double x = 0;
            st = rm_fortranio_parse_real_free(t, len, &x, &det);
            if (st) fail(st, &det);
            plhs[0] = mxCreateDoubleScalar(x);
        } else {
            float x = 0;
            st = rm_fortranio_parse_real_free_f32(t, len, &x, &det);
            if (st) fail(st, &det);
            plhs[0] = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
            *(float *)mxGetData(plhs[0]) = x;
        }
    } else if (is(op, "parse_real_field") || is(op, "parse_real_field_f32")) {
        size_t w = size_arg(prhs[2], "w"), d = size_arg(prhs[3], "d");
        int32_t sc = (int32_t)num_arg(prhs[4], "scale"), bz = (int32_t)num_arg(prhs[5], "blanks");
        t = text_arg(prhs[1], "text", &len);
        if (is(op, "parse_real_field")) {
            double x = 0;
            st = rm_fortranio_parse_real_field(t, len, w, d, sc, bz, &x, &det);
            if (st) fail(st, &det);
            plhs[0] = mxCreateDoubleScalar(x);
        } else {
            float x = 0;
            st = rm_fortranio_parse_real_field_f32(t, len, w, d, sc, bz, &x, &det);
            if (st) fail(st, &det);
            plhs[0] = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
            *(float *)mxGetData(plhs[0]) = x;
        }
    } else if (is(op, "parse_int_field")) {
        int64_t x = 0;
        size_t w = size_arg(prhs[2], "w");
        t = text_arg(prhs[1], "text", &len);
        st = rm_fortranio_parse_int_field(t, len, w, (int32_t)num_arg(prhs[3], "blanks"), &x, &det);
        if (st) fail(st, &det);
        plhs[0] = scalar_i64(x);
    } else if (is(op, "parse_radix_field")) {
        uint64_t x = 0;
        size_t w = size_arg(prhs[2], "w");
        uint32_t radix = (uint32_t)size_arg(prhs[3], "radix");
        t = text_arg(prhs[1], "text", &len);
        st = rm_fortranio_parse_radix_field(t, len, w, radix, (int32_t)num_arg(prhs[4], "blanks"), &x, &det);
        if (st) fail(st, &det);
        plhs[0] = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
        *(uint64_t *)mxGetData(plhs[0]) = x;
    } else if (is(op, "parse_logical_field")) {
        int32_t x = 0;
        size_t w = size_arg(prhs[2], "w");
        t = text_arg(prhs[1], "text", &len);
        st = rm_fortranio_parse_logical_field(t, len, w, &x, &det);
        if (st) fail(st, &det);
        plhs[0] = mxCreateLogicalScalar(x != 0);
    } else if (is(op, "digits_fixed")) {
        double x = num_arg(prhs[1], "x");
        size_t d = size_arg(prhs[2], "d");
        GROW(rm_fortranio_digits_fixed(x, d, buf, cap, &need, &det));
        plhs[0] = mxCreateString(buf);
    } else if (is(op, "digits_exp")) {
        int32_t ex = 0;
        double x = num_arg(prhs[1], "x");
        size_t d = size_arg(prhs[2], "n");
        GROW(rm_fortranio_digits_exp(x, d, buf, cap, &need, &ex, &det));
        plhs[0] = mxCreateString(buf);
        plhs[1] = mxCreateDoubleScalar((double)ex);
    } else if (is(op, "expand_tabs") || is(op, "trim")) {
        t = text_arg(prhs[1], "text", &len);
        if (is(op, "trim")) GROW(rm_fortranio_trim(t, len, buf, cap, &need, &det));
        else GROW(rm_fortranio_expand_tabs(t, len, buf, cap, &need, &det));
        plhs[0] = mxCreateString(buf);
    } else if (is(op, "format_read")) {
        rm_fortranio_format *f = NULL;
        rm_fortranio_value *v;
        t = text_arg(prhs[1], "format", &len);
        t2 = text_arg(prhs[2], "records", &len2);
        v = slots_in(prhs[3], prhs[4], &n);
        st = rm_fortranio_format_parse(t, len, &f, &det);
        if (st) fail(st, &det);
        st = rm_fortranio_format_read(f, t2, len2, v, n, &det);
        rm_fortranio_format_free(f);
        if (st) fail(st, &det);
        values_out(plhs, v, n);
    } else if (is(op, "format_write")) {
        rm_fortranio_format *f = NULL;
        rm_fortranio_value *v = values_in(prhs + 2, &n);
        t = text_arg(prhs[1], "format", &len);
        st = rm_fortranio_format_parse(t, len, &f, &det);
        if (st) fail(st, &det);
        cap = 256;
        buf = (char *)mxMalloc(cap);
        for (;;) {
            need = 0;
            st = rm_fortranio_format_write(f, v, n, buf, cap, &need, &det);
            if (st == RM_FORTRANIO_LENGTH && need > cap) {
                cap = need;
                buf = (char *)mxRealloc(buf, cap);
                continue;
            }
            break;
        }
        rm_fortranio_format_free(f);
        if (st) fail(st, &det);
        plhs[0] = mxCreateString(buf);
    } else if (is(op, "list_read")) {
        rm_fortranio_value *v;
        uint8_t *def;
        size_t k;
        t = text_arg(prhs[1], "text", &len);
        v = slots_in(prhs[3], prhs[4], &n);
        def = (uint8_t *)mxCalloc(n + 1, 1);
        st = rm_fortranio_list_read(t, len, (int32_t)num_arg(prhs[2], "decimal_comma"), v, n, def, &det);
        if (st) fail(st, &det);
        values_out(plhs, v, n);
        plhs[4] = mxCreateDoubleMatrix(1, n, mxREAL);
        for (k = 0; k < n; k++) mxGetPr(plhs[4])[k] = def[k];
    } else if (is(op, "list_write")) {
        rm_fortranio_value *v = values_in(prhs + 1, &n);
        size_t ll = size_arg(prhs[6], "line_length");
        GROW(rm_fortranio_list_write(v, n, ll, buf, cap, &need, &det));
        plhs[0] = mxCreateString(buf);
    } else if (is(op, "records_read")) {
        rm_fortranio_records *r = NULL;
        mxArray **got = NULL;
        size_t count = 0, k;
        int32_t has = 1;
        unsigned char *rb;
        if (!mxIsUint8(prhs[1])) bad("data", "must be a uint8 array");
        n = mxGetNumberOfElements(prhs[1]);
        plhs[0] = NULL;
        if (n > 0) {
            st = rm_fortranio_records_new((const uint8_t *)mxGetData(prhs[1]), n,
                                          (int32_t)size_arg(prhs[2], "marker"), (int32_t)size_arg(prhs[3], "endian"), &r, &det);
            if (st) fail(st, &det);
            cap = 256;
            rb = (unsigned char *)mxMalloc(cap);
            got = (mxArray **)mxMalloc((n / 4 + 1) * sizeof *got);
            for (;;) {
                need = 0;
                st = rm_fortranio_records_next(r, rb, cap, &need, &has, &det);
                if (st == RM_FORTRANIO_LENGTH && need > cap) {
                    cap = need;
                    rb = (unsigned char *)mxRealloc(rb, cap);
                    continue;
                }
                if (st) {
                    rm_fortranio_records_free(r);
                    fail(st, &det);
                }
                if (!has) break;
                if (count >= n / 4 + 1) break;
                got[count] = mxCreateNumericMatrix(1, need, mxUINT8_CLASS, mxREAL);
                if (need) memcpy(mxGetData(got[count]), rb, need);
                count++;
            }
            rm_fortranio_records_free(r);
        }
        plhs[0] = mxCreateCellMatrix(count, 1);
        for (k = 0; k < count; k++) mxSetCell(plhs[0], k, got[k]);
    } else if (is(op, "records_write")) {
        rm_fortranio_writer *w = NULL;
        size_t k;
        unsigned char one[1];
        if (!mxIsCell(prhs[1])) bad("records", "must be a cell array of uint8 arrays");
        st = rm_fortranio_writer_new((int32_t)size_arg(prhs[2], "marker"), (int32_t)size_arg(prhs[3], "endian"), &w, &det);
        if (st) fail(st, &det);
        for (k = 0; k < mxGetNumberOfElements(prhs[1]); k++) {
            const mxArray *c = mxGetCell(prhs[1], k);
            if (!mxIsUint8(c)) {
                rm_fortranio_writer_free(w);
                bad("records", "each record must be a uint8 array");
            }
            st = rm_fortranio_writer_write(w, mxGetNumberOfElements(c) ? (const uint8_t *)mxGetData(c) : one,
                                           mxGetNumberOfElements(c), &det);
            if (st) {
                rm_fortranio_writer_free(w);
                fail(st, &det);
            }
        }
        need = 0;
        st = rm_fortranio_writer_bytes(w, one, 0, &need, &det);
        if (st != RM_FORTRANIO_OK && !(st == RM_FORTRANIO_LENGTH && need > 0)) {
            rm_fortranio_writer_free(w);
            fail(st, &det);
        }
        plhs[0] = mxCreateNumericMatrix(1, need, mxUINT8_CLASS, mxREAL);
        if (need) {
            st = rm_fortranio_writer_bytes(w, (uint8_t *)mxGetData(plhs[0]), need, &need, &det);
            if (st) {
                rm_fortranio_writer_free(w);
                fail(st, &det);
            }
        }
        rm_fortranio_writer_free(w);
    } else if (is(op, "compare_text")) {
        rm_fortranio_compare_options o, *po = opts_arg(prhs[3], &o);
        int32_t eq = 0;
        t = text_arg(prhs[1], "a", &len);
        t2 = text_arg(prhs[2], "b", &len2);
        GROW(rm_fortranio_compare_text(t, len, t2, len2, po, buf, cap, &need, &eq, &det));
        plhs[0] = mxCreateLogicalScalar(eq != 0);
        plhs[1] = mxCreateString(buf);
    } else if (is(op, "compare_arrays") || is(op, "compare_arrays_f32")) {
        rm_fortranio_compare_options o, *po = opts_arg(prhs[3], &o);
        int32_t eq = 0;
        size_t nd = mxGetNumberOfDimensions(prhs[1]), k;
        const mwSize *dims = mxGetDimensions(prhs[1]);
        size_t *shape = (size_t *)mxMalloc(nd * sizeof *shape);
        int f32 = is(op, "compare_arrays_f32");
        if (mxGetNumberOfElements(prhs[1]) != mxGetNumberOfElements(prhs[2])) bad("b", "must have the size of a");
        if (f32 ? !(mxIsSingle(prhs[1]) && mxIsSingle(prhs[2])) : !(mxIsDouble(prhs[1]) && mxIsDouble(prhs[2])))
            bad("a", f32 ? "must be single arrays" : "must be double arrays");
        if (mxIsComplex(prhs[1]) || mxIsComplex(prhs[2])) bad("a", "must be real");
        for (k = 0; k < nd; k++) shape[k] = (size_t)dims[k];
        n = mxGetNumberOfElements(prhs[1]);
        if (f32) GROW(rm_fortranio_compare_arrays_f32((const float *)mxGetData(prhs[1]), (const float *)mxGetData(prhs[2]), n, shape, nd, po, buf, cap, &need, &eq, &det));
        else GROW(rm_fortranio_compare_arrays(mxGetPr(prhs[1]), mxGetPr(prhs[2]), n, shape, nd, po, buf, cap, &need, &eq, &det));
        plhs[0] = mxCreateLogicalScalar(eq != 0);
        plhs[1] = mxCreateString(buf);
    } else if (is(op, "replay_report")) {
        int32_t eq = 0;
        double at = num_arg(prhs[2], "abs_tol"), rt = num_arg(prhs[3], "rel_tol");
        const uint8_t *data;
        if (mxIsChar(prhs[1])) {
            data = (const uint8_t *)text_arg(prhs[1], "cases", &len);
        } else if (mxIsUint8(prhs[1])) {
            data = (const uint8_t *)mxGetData(prhs[1]);
            len = mxGetNumberOfElements(prhs[1]);
        } else {
            bad("cases", "must be text or a uint8 array");
            return;
        }
        GROW(rm_fortranio_replay_report(data, len, at, rt, buf, cap, &need, &eq, &det));
        plhs[0] = mxCreateLogicalScalar(eq != 0);
        plhs[1] = mxCreateString(buf);
    } else {
        bad("op", "unknown operation");
    }
}
