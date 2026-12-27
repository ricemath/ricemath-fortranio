/* Made by tools/gen_php.py from capi/include/ricemath_fortranio.h. Do not edit. */

typedef struct rm_fortranio_detail {
    int32_t kind;
    uint64_t position;
    char arg[32];
    char reason[128];
} rm_fortranio_detail;

typedef struct rm_fortranio_value {
    int32_t kind;
    int64_t i;
    double re;
    double im;
    char *text;
    size_t text_len;
} rm_fortranio_value;

typedef struct rm_fortranio_compare_options {
    double abs_tol;
    double rel_tol;
    int32_t printed_digits;
    int32_t nan_equal;
    int32_t exact_blanks;
} rm_fortranio_compare_options;

typedef struct rm_fortranio_format rm_fortranio_format;
typedef struct rm_fortranio_records rm_fortranio_records;
typedef struct rm_fortranio_writer rm_fortranio_writer;

int32_t rm_fortranio_parse_real_free(
    const char *text,
    size_t len,
    double *out,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_parse_real_free_f32(
    const char *text,
    size_t len,
    float *out,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_parse_real_field(
    const char *text,
    size_t len,
    size_t w,
    size_t d,
    int32_t scale,
    int32_t blanks_zero,
    double *out,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_parse_real_field_f32(
    const char *text,
    size_t len,
    size_t w,
    size_t d,
    int32_t scale,
    int32_t blanks_zero,
    float *out,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_parse_int_field(
    const char *text,
    size_t len,
    size_t w,
    int32_t blanks_zero,
    int64_t *out,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_parse_radix_field(
    const char *text,
    size_t len,
    size_t w,
    uint32_t radix,
    int32_t blanks_zero,
    uint64_t *out,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_parse_logical_field(
    const char *text,
    size_t len,
    size_t w,
    int32_t *out,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_digits_fixed(
    double x,
    size_t d,
    char *out,
    size_t cap,
    size_t *needed,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_digits_exp(
    double x,
    size_t n,
    char *out,
    size_t cap,
    size_t *needed,
    int32_t *exponent,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_expand_tabs(
    const char *text,
    size_t len,
    char *out,
    size_t cap,
    size_t *needed,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_trim(
    const char *text,
    size_t len,
    char *out,
    size_t cap,
    size_t *needed,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_format_parse(
    const char *text,
    size_t len,
    rm_fortranio_format **out,
    rm_fortranio_detail *detail);

void rm_fortranio_format_free(
    rm_fortranio_format *handle);

int32_t rm_fortranio_format_read(
    const rm_fortranio_format *handle,
    const char *records,
    size_t len,
    rm_fortranio_value *values,
    size_t n,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_format_write(
    const rm_fortranio_format *handle,
    const rm_fortranio_value *values,
    size_t n,
    char *out,
    size_t cap,
    size_t *needed,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_list_read(
    const char *text,
    size_t len,
    int32_t decimal_comma,
    rm_fortranio_value *values,
    size_t n,
    uint8_t *defaulted,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_list_write(
    const rm_fortranio_value *values,
    size_t n,
    size_t line_length,
    char *out,
    size_t cap,
    size_t *needed,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_records_new(
    const uint8_t *data,
    size_t len,
    int32_t marker,
    int32_t endian,
    rm_fortranio_records **out,
    rm_fortranio_detail *detail);

void rm_fortranio_records_free(
    rm_fortranio_records *handle);

int32_t rm_fortranio_records_next(
    rm_fortranio_records *handle,
    uint8_t *out,
    size_t cap,
    size_t *needed,
    int32_t *has_record,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_writer_new(
    int32_t marker,
    int32_t endian,
    rm_fortranio_writer **out,
    rm_fortranio_detail *detail);

void rm_fortranio_writer_free(
    rm_fortranio_writer *handle);

int32_t rm_fortranio_writer_write(
    rm_fortranio_writer *handle,
    const uint8_t *data,
    size_t len,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_writer_bytes(
    const rm_fortranio_writer *handle,
    uint8_t *out,
    size_t cap,
    size_t *needed,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_compare_text(
    const char *a,
    size_t a_len,
    const char *b,
    size_t b_len,
    const rm_fortranio_compare_options *opts,
    char *out,
    size_t cap,
    size_t *needed,
    int32_t *equal,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_compare_arrays(
    const double *a,
    const double *b,
    size_t n,
    const size_t *shape,
    size_t ndim,
    const rm_fortranio_compare_options *opts,
    char *out,
    size_t cap,
    size_t *needed,
    int32_t *equal,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_compare_arrays_f32(
    const float *a,
    const float *b,
    size_t n,
    const size_t *shape,
    size_t ndim,
    const rm_fortranio_compare_options *opts,
    char *out,
    size_t cap,
    size_t *needed,
    int32_t *equal,
    rm_fortranio_detail *detail);

int32_t rm_fortranio_replay_report(
    const uint8_t *cases,
    size_t len,
    double abs_tol,
    double rel_tol,
    char *out,
    size_t cap,
    size_t *needed,
    int32_t *equal,
    rm_fortranio_detail *detail);
