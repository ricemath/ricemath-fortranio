<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** Static functions over the C library. Each C function has one method. */
final class Fortranio
{
    private function __construct()
    {
    }

    /** Raise the exception of a failed status. */
    public static function check(int $status, \FFI\CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $kind = ErrorKind::tryFrom($status) ?? ErrorKind::Internal;
        throw new FortranIoException(
            $kind,
            \FFI::string($detail->arg),
            (int) $detail->position,
            \FFI::string($detail->reason),
        );
    }

    /** A new zeroed error detail. */
    public static function detail(): \FFI\CData
    {
        return Native::ffi()->new('rm_fortranio_detail');
    }

    /** Copy bytes to a new uint8_t buffer (at least one byte long). */
    public static function bytes(string $data): \FFI\CData
    {
        $n = strlen($data);
        $buf = Native::ffi()->new('uint8_t[' . max(1, $n) . ']');
        if ($n > 0) {
            \FFI::memcpy($buf, $data, $n);
        }
        return $buf;
    }

    /**
     * Call a function that fills a caller buffer; grow the buffer once when it is too small.
     *
     * @param callable(\FFI\CData, int, \FFI\CData, \FFI\CData): int $call
     */
    public static function run(int $initial, callable $call, bool $zeroEnded = true): string
    {
        $ffi = Native::ffi();
        $cap = max(1, $initial);
        while (true) {
            $buf = $ffi->new($zeroEnded ? 'char[' . $cap . ']' : 'uint8_t[' . $cap . ']');
            $needed = $ffi->new('size_t');
            $detail = self::detail();
            $status = $call($buf, $cap, \FFI::addr($needed), \FFI::addr($detail));
            $need = (int) $needed->cdata;
            if ($status === ErrorKind::Length->value && $need > $cap) {
                $cap = $need;
                continue;
            }
            self::check($status, $detail);
            $len = $zeroEnded ? max(0, $need - 1) : $need;
            return $len === 0 ? '' : \FFI::string($buf, $len);
        }
    }

    // ---- reading numbers ----

    /** Reads a real number in list-directed form (double). */
    public static function parseRealFree(string $text): float
    {
        $out = Native::ffi()->new('double');
        $d = self::detail();
        self::check(
            Native::ffi()->rm_fortranio_parse_real_free($text, strlen($text), \FFI::addr($out), \FFI::addr($d)),
            $d,
        );
        return (float) $out->cdata;
    }

    /** Reads a real number in list-directed form, rounded once to float (single). */
    public static function parseRealFreeF32(string $text): float
    {
        $out = Native::ffi()->new('float');
        $d = self::detail();
        self::check(
            Native::ffi()->rm_fortranio_parse_real_free_f32($text, strlen($text), \FFI::addr($out), \FFI::addr($d)),
            $d,
        );
        return (float) $out->cdata;
    }

    /** Reads an `Fw.d` field (double). `$scale` is the `P` factor. */
    public static function parseRealField(string $text, int $w, int $d, int $scale = 0, Blanks $blanks = Blanks::Null): float
    {
        $out = Native::ffi()->new('double');
        $det = self::detail();
        self::check(
            Native::ffi()->rm_fortranio_parse_real_field(
                $text,
                strlen($text),
                $w,
                $d,
                $scale,
                $blanks->value,
                \FFI::addr($out),
                \FFI::addr($det),
            ),
            $det,
        );
        return (float) $out->cdata;
    }

    /** Reads an `Fw.d` field (single). */
    public static function parseRealFieldF32(string $text, int $w, int $d, int $scale = 0, Blanks $blanks = Blanks::Null): float
    {
        $out = Native::ffi()->new('float');
        $det = self::detail();
        self::check(
            Native::ffi()->rm_fortranio_parse_real_field_f32(
                $text,
                strlen($text),
                $w,
                $d,
                $scale,
                $blanks->value,
                \FFI::addr($out),
                \FFI::addr($det),
            ),
            $det,
        );
        return (float) $out->cdata;
    }

    /** Reads an `Iw` field. */
    public static function parseIntField(string $text, int $w, Blanks $blanks = Blanks::Null): int
    {
        $out = Native::ffi()->new('int64_t');
        $d = self::detail();
        self::check(
            Native::ffi()->rm_fortranio_parse_int_field(
                $text,
                strlen($text),
                $w,
                $blanks->value,
                \FFI::addr($out),
                \FFI::addr($d),
            ),
            $d,
        );
        return (int) $out->cdata;
    }

    /** Reads a `Bw`, `Ow` or `Zw` field; `$radix` is 2, 8 or 16. The 64 bits are in a PHP int (signed). */
    public static function parseRadixField(string $text, int $w, int $radix, Blanks $blanks = Blanks::Null): int
    {
        $out = Native::ffi()->new('uint64_t');
        $d = self::detail();
        self::check(
            Native::ffi()->rm_fortranio_parse_radix_field(
                $text,
                strlen($text),
                $w,
                $radix,
                $blanks->value,
                \FFI::addr($out),
                \FFI::addr($d),
            ),
            $d,
        );
        return (int) $out->cdata;
    }

    /** Reads an `Lw` field. */
    public static function parseLogicalField(string $text, int $w): bool
    {
        $out = Native::ffi()->new('int32_t');
        $d = self::detail();
        self::check(
            Native::ffi()->rm_fortranio_parse_logical_field($text, strlen($text), $w, \FFI::addr($out), \FFI::addr($d)),
            $d,
        );
        return $out->cdata !== 0;
    }

    // ---- digits and text ----

    /** Exact digits of `$x` with `$d` places after the point, ties to even. */
    public static function digitsFixed(float $x, int $d): string
    {
        return self::run(
            $d + 400,
            static fn ($b, $cap, $needed, $det) => Native::ffi()->rm_fortranio_digits_fixed($x, $d, $b, $cap, $needed, $det),
        );
    }

    /** `$n` significant digits of `$x` and the decimal exponent. */
    public static function digitsExp(float $x, int $n): DigitsExp
    {
        $exponent = Native::ffi()->new('int32_t');
        $digits = self::run(
            $n + 64,
            static fn ($b, $cap, $needed, $det) => Native::ffi()->rm_fortranio_digits_exp(
                $x,
                $n,
                $b,
                $cap,
                $needed,
                \FFI::addr($exponent),
                $det,
            ),
        );
        return new DigitsExp($digits, (int) $exponent->cdata);
    }

    /** Replaces tabs by blanks to the next multiple of 8 columns. */
    public static function expandTabs(string $text): string
    {
        return self::run(
            strlen($text) * 8 + 64,
            static fn ($b, $cap, $needed, $det) => Native::ffi()->rm_fortranio_expand_tabs(
                $text,
                strlen($text),
                $b,
                $cap,
                $needed,
                $det,
            ),
        );
    }

    /** Removes the blanks at the end, as Fortran `TRIM` does. */
    public static function trim(string $text): string
    {
        return self::run(
            strlen($text) + 64,
            static fn ($b, $cap, $needed, $det) => Native::ffi()->rm_fortranio_trim(
                $text,
                strlen($text),
                $b,
                $cap,
                $needed,
                $det,
            ),
        );
    }

    // ---- values ----

    /**
     * Make a C array of values. The second item keeps the buffers alive.
     *
     * @param list<Value> $values
     * @return array{\FFI\CData, list<\FFI\CData>}
     */
    public static function nativeValues(array $values): array
    {
        $ffi = Native::ffi();
        $native = $ffi->new('rm_fortranio_value[' . max(1, count($values)) . ']');
        $keep = [];
        foreach (array_values($values) as $k => $v) {
            $native[$k]->kind = $v->kind->value;
            $native[$k]->i = $v->i;
            $native[$k]->re = $v->re;
            $native[$k]->im = $v->im;
            if ($v->kind === Kind::Text) {
                $buf = $ffi->new('char[' . max(1, $v->width, strlen($v->text)) . ']');
                $raw = $v->text;
                if ($raw !== '') {
                    \FFI::memcpy($buf, $raw, strlen($raw));
                }
                $keep[] = $buf;
                $native[$k]->text = $ffi->cast('char *', $buf);
                $native[$k]->text_len = max($v->width, strlen($v->text));
            }
        }
        return [$native, $keep];
    }

    /**
     * Read the values back from a C array.
     *
     * @param list<Value> $values
     * @return list<Value>
     */
    public static function fromNative(\FFI\CData $native, array $values): array
    {
        $out = [];
        foreach (array_values($values) as $k => $v) {
            $kind = Kind::from((int) $native[$k]->kind);
            if ($kind === Kind::Text) {
                $len = (int) $native[$k]->text_len;
                $out[] = new Value(
                    $kind,
                    text: $len === 0 ? '' : \FFI::string($native[$k]->text, $len),
                    width: $len,
                );
            } else {
                $out[] = new Value($kind, (int) $native[$k]->i, (float) $native[$k]->re, (float) $native[$k]->im);
            }
        }
        return $out;
    }

    /**
     * Reads values from list-directed text. `$start` gives the kind of each value.
     *
     * @param list<Value> $start
     */
    public static function listRead(string $text, bool $decimalComma, array $start): ListResult
    {
        [$native, $keep] = self::nativeValues($start);
        $flags = Native::ffi()->new('uint8_t[' . max(1, count($start)) . ']');
        $d = self::detail();
        self::check(
            Native::ffi()->rm_fortranio_list_read(
                $text,
                strlen($text),
                $decimalComma ? 1 : 0,
                $native,
                count($start),
                $flags,
                \FFI::addr($d),
            ),
            $d,
        );
        $defaulted = [];
        foreach (array_keys(array_values($start)) as $k) {
            $defaulted[] = $flags[$k] !== 0;
        }
        $values = self::fromNative($native, $start);
        unset($keep);
        return new ListResult($values, $defaulted);
    }

    /**
     * Writes values in list-directed form. A `$lineLength` of 0 takes the default.
     *
     * @param list<Value> $values
     */
    public static function listWrite(array $values, int $lineLength = 0): string
    {
        [$native, $keep] = self::nativeValues($values);
        $n = count($values);
        $text = self::run(
            256,
            static fn ($b, $cap, $needed, $det) => Native::ffi()->rm_fortranio_list_write(
                $native,
                $n,
                $lineLength,
                $b,
                $cap,
                $needed,
                $det,
            ),
        );
        unset($keep);
        return $text;
    }

    // ---- comparison ----

    private static function nativeOptions(?CompareOptions $options): ?\FFI\CData
    {
        if ($options === null) {
            return null;
        }
        $o = Native::ffi()->new('rm_fortranio_compare_options');
        $o->abs_tol = $options->absTol;
        $o->rel_tol = $options->relTol;
        $o->printed_digits = $options->printedDigits;
        $o->nan_equal = $options->nanEqual ? 1 : 0;
        $o->exact_blanks = $options->exactBlanks ? 1 : 0;
        return $o;
    }

    /** Compares two texts by their numbers. Null options compare exact numbers. */
    public static function compareText(string $a, string $b, ?CompareOptions $options = null): CompareReport
    {
        $o = self::nativeOptions($options);
        $equal = Native::ffi()->new('int32_t');
        $text = self::run(
            256,
            static fn ($buf, $cap, $needed, $det) => Native::ffi()->rm_fortranio_compare_text(
                $a,
                strlen($a),
                $b,
                strlen($b),
                $o === null ? null : \FFI::addr($o),
                $buf,
                $cap,
                $needed,
                \FFI::addr($equal),
                $det,
            ),
        );
        return new CompareReport($equal->cdata !== 0, $text);
    }

    /**
     * Compares two column-major arrays of doubles of the given shape.
     *
     * @param list<float> $a
     * @param list<float> $b
     * @param list<int> $shape
     */
    public static function compareArrays(array $a, array $b, array $shape, ?CompareOptions $options = null): CompareReport
    {
        return self::compareNumbers('double', 'rm_fortranio_compare_arrays', $a, $b, $shape, $options);
    }

    /**
     * Compares two column-major arrays of floats (single) of the given shape.
     *
     * @param list<float> $a
     * @param list<float> $b
     * @param list<int> $shape
     */
    public static function compareArraysF32(array $a, array $b, array $shape, ?CompareOptions $options = null): CompareReport
    {
        return self::compareNumbers('float', 'rm_fortranio_compare_arrays_f32', $a, $b, $shape, $options);
    }

    /**
     * Shared body of the two array comparisons.
     *
     * @param list<float> $a
     * @param list<float> $b
     * @param list<int> $shape
     */
    private static function compareNumbers(string $type, string $function, array $a, array $b, array $shape, ?CompareOptions $options): CompareReport
    {
        $ffi = Native::ffi();
        $n = count($a);
        $ca = $ffi->new($type . '[' . max(1, $n) . ']');
        $cb = $ffi->new($type . '[' . max(1, count($b)) . ']');
        foreach (array_values($a) as $k => $x) {
            $ca[$k] = $x;
        }
        foreach (array_values($b) as $k => $x) {
            $cb[$k] = $x;
        }
        $cs = $ffi->new('size_t[' . max(1, count($shape)) . ']');
        foreach (array_values($shape) as $k => $x) {
            $cs[$k] = $x;
        }
        $o = self::nativeOptions($options);
        $equal = $ffi->new('int32_t');
        $ndim = count($shape);
        $text = self::run(
            256,
            static fn ($buf, $cap, $needed, $det) => $ffi->$function(
                $ca,
                $cb,
                $n,
                $cs,
                $ndim,
                $o === null ? null : \FFI::addr($o),
                $buf,
                $cap,
                $needed,
                \FFI::addr($equal),
                $det,
            ),
        );
        return new CompareReport($equal->cdata !== 0, $text);
    }

    /** Replays recorded calls against their own recorded outputs. */
    public static function replayReport(string $cases, float $absTol, float $relTol): CompareReport
    {
        $data = self::bytes($cases);
        $equal = Native::ffi()->new('int32_t');
        $text = self::run(
            256,
            static fn ($buf, $cap, $needed, $det) => Native::ffi()->rm_fortranio_replay_report(
                $data,
                strlen($cases),
                $absTol,
                $relTol,
                $buf,
                $cap,
                $needed,
                \FFI::addr($equal),
                $det,
            ),
        );
        return new CompareReport($equal->cdata !== 0, $text);
    }

    /**
     * Reads all the records of an unformatted file.
     *
     * @return list<string>
     */
    public static function readUnformatted(string $path, int $marker, Endian $endian): array
    {
        $data = file_get_contents($path);
        if ($data === false) {
            throw new FortranIoException(ErrorKind::InvalidInput, 'path', 0, 'cannot read ' . $path);
        }
        $reader = new RecordReader($data, $marker, $endian);
        $out = [];
        while (($record = $reader->next()) !== null) {
            $out[] = $record;
        }
        $reader->close();
        return $out;
    }
}
