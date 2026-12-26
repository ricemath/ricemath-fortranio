/* C99 smoke test: calls each export of ricemath_fortranio.h once and checks the result. */
#include <stdio.h>
#include <string.h>
#include <math.h>
#include "ricemath_fortranio.h"

static int failures = 0;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)
#define S(x) (x), strlen(x)

int main(void) {
    rm_fortranio_detail det;
    char out[512];
    size_t need = 0;
    double d = 0;
    float f = 0;
    int64_t i = 0;
    uint64_t u = 0;
    int32_t l = 0, ex = 0, eq = -1;

    CHECK(rm_fortranio_parse_real_free(S("1.5"), &d, &det) == 0 && d == 1.5);
    CHECK(rm_fortranio_parse_real_free_f32(S("2.5"), &f, &det) == 0 && f == 2.5f);
    CHECK(rm_fortranio_parse_real_field(S("  1234"), 6, 2, 0, 0, &d, &det) == 0 && fabs(d - 12.34) < 1e-12);
    CHECK(rm_fortranio_parse_real_field_f32(S("  1234"), 6, 2, 0, 0, &f, &det) == 0 && fabsf(f - 12.34f) < 1e-5f);
    CHECK(rm_fortranio_parse_int_field(S("  -42"), 5, 0, &i, &det) == 0 && i == -42);
    CHECK(rm_fortranio_parse_radix_field(S("FF"), 2, 16, 0, &u, &det) == 0 && u == 255);
    CHECK(rm_fortranio_parse_logical_field(S(" T"), 2, &l, &det) == 0 && l == 1);
    CHECK(rm_fortranio_digits_fixed(3.14159, 2, out, sizeof out, &need, &det) == 0 && strcmp(out, "3.14") == 0 && need == 5);
    CHECK(rm_fortranio_digits_exp(12345.0, 3, out, sizeof out, &need, &ex, &det) == 0 && strcmp(out, "123") == 0 && ex == 4);
    CHECK(rm_fortranio_expand_tabs(S("a\tb"), out, sizeof out, &need, &det) == 0 && strcmp(out, "a       b") == 0);
    CHECK(rm_fortranio_trim(S("AB  "), out, sizeof out, &need, &det) == 0 && strcmp(out, "AB") == 0);

    /* errors */
    CHECK(rm_fortranio_parse_real_free(NULL, 3, &d, &det) == RM_FORTRANIO_NULL_POINTER);
    CHECK(rm_fortranio_parse_real_free(S("zz"), &d, &det) == RM_FORTRANIO_INVALID_INPUT && det.reason[0] != 0);
    CHECK(rm_fortranio_digits_fixed(1.0, 2, out, 2, &need, NULL) == RM_FORTRANIO_LENGTH && need == 5);

    /* FORMAT */
    {
        rm_fortranio_format *fmt = NULL;
        rm_fortranio_value v[2];
        char name[4];
        memset(v, 0, sizeof v);
        CHECK(rm_fortranio_format_parse(S("(I5,F8.3)"), &fmt, &det) == 0 && fmt != NULL);
        v[0].kind = RM_FORTRANIO_KIND_INT4;
        v[1].kind = RM_FORTRANIO_KIND_REAL8;
        CHECK(rm_fortranio_format_read(fmt, S("   12   1.500\n"), v, 2, &det) == 0);
        CHECK(v[0].i == 12 && v[1].re == 1.5);
        CHECK(rm_fortranio_format_write(fmt, v, 2, out, sizeof out, &need, &det) == 0);
        CHECK(strcmp(out, "   12   1.500\n") == 0);
        rm_fortranio_format_free(fmt);
        fmt = NULL;
        CHECK(rm_fortranio_format_parse(S("(Q"), &fmt, &det) == RM_FORTRANIO_INVALID_INPUT && fmt == NULL);
        rm_fortranio_format_free(NULL);
        (void)name;
    }

    /* list-directed */
    {
        rm_fortranio_value v[2];
        char name[4] = {'x', 'x', 'x', 'x'};
        uint8_t dflt[2];
        memset(v, 0, sizeof v);
        v[0].kind = RM_FORTRANIO_KIND_INT8;
        v[1].kind = RM_FORTRANIO_KIND_TEXT;
        v[1].text = name;
        v[1].text_len = 4;
        CHECK(rm_fortranio_list_read(S("5 'ab'"), 0, v, 2, dflt, &det) == 0);
        CHECK(v[0].i == 5 && memcmp(name, "ab  ", 4) == 0 && dflt[0] == 0);
        CHECK(rm_fortranio_list_write(v, 2, 0, out, sizeof out, &need, &det) == 0);
        CHECK(strstr(out, "5") != NULL);
    }

    /* unformatted records */
    {
        rm_fortranio_writer *w = NULL;
        rm_fortranio_records *r = NULL;
        uint8_t bytes[64], rec[16];
        size_t n = 0;
        int32_t has = 0;
        CHECK(rm_fortranio_writer_new(4, 0, &w, &det) == 0);
        CHECK(rm_fortranio_writer_write(w, (const uint8_t *)"abc", 3, &det) == 0);
        CHECK(rm_fortranio_writer_bytes(w, bytes, sizeof bytes, &n, &det) == 0 && n == 11);
        CHECK(rm_fortranio_records_new(bytes, n, 4, 0, &r, &det) == 0);
        CHECK(rm_fortranio_records_next(r, rec, sizeof rec, &need, &has, &det) == 0 && has == 1 && need == 3);
        CHECK(memcmp(rec, "abc", 3) == 0);
        CHECK(rm_fortranio_records_next(r, rec, sizeof rec, &need, &has, &det) == 0 && has == 0);
        rm_fortranio_records_free(r);
        rm_fortranio_writer_free(w);
    }

    /* compare */
    {
        double a[2] = {1.0, 2.0}, b[2] = {1.0, 2.0};
        float fa[2] = {1.0f, 2.0f}, fb[2] = {1.0f, 3.0f};
        size_t shape[1] = {2};
        rm_fortranio_compare_options o = {1e-9, 0.0, 0, 0, 0};
        CHECK(rm_fortranio_compare_text(S("1.0 x\n"), S("1.0000000001 x\n"), &o, out, sizeof out, &need, &eq, &det) == 0 && eq == 1);
        CHECK(rm_fortranio_compare_arrays(a, b, 2, shape, 1, NULL, out, sizeof out, &need, &eq, &det) == 0 && eq == 1);
        CHECK(rm_fortranio_compare_arrays_f32(fa, fb, 2, shape, 1, NULL, out, sizeof out, &need, &eq, &det) == 0 && eq == 0);
    }

    /* replay: a bad cases buffer is an error with no output */
    eq = -7;
    CHECK(rm_fortranio_replay_report((const uint8_t *)"junk", 4, 0.0, 0.0, out, sizeof out, &need, &eq, &det) == RM_FORTRANIO_INVALID_INPUT && eq == -7);

    if (failures == 0) printf("smoke: all checks passed\n");
    return failures != 0;
}
