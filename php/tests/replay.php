<?php

declare(strict_types=1);

/** Replays the gfortran fixtures of tests/data through the PHP package, with the checks of the Java test. */

require __DIR__ . '/bootstrap.php';

use RiceMath\FortranIo\Blanks;
use RiceMath\FortranIo\CompareOptions;
use RiceMath\FortranIo\Endian;
use RiceMath\FortranIo\Format;
use RiceMath\FortranIo\Fortranio;
use RiceMath\FortranIo\FortranIoException;
use RiceMath\FortranIo\Kind;
use RiceMath\FortranIo\RecordReader;
use RiceMath\FortranIo\RecordWriter;
use RiceMath\FortranIo\Value;

$data = Check::root() . '/tests/data';

/** @return list<string> */
function lines(string $name): array
{
    global $data;
    $lines = file($data . '/' . $name, FILE_IGNORE_NEW_LINES);
    if ($lines === false) {
        fwrite(STDERR, "FAIL: cannot read $name\n");
        exit(1);
    }
    return $lines;
}

function blanks(string $code): Blanks
{
    return $code === 'Z' ? Blanks::Zero : Blanks::Null;
}

/** Run a call; an expected error must be a library exception. */
function attempt(callable $fn, bool $wantError, string $what): mixed
{
    try {
        $result = $fn();
    } catch (FortranIoException) {
        Check::ok($wantError, "unexpected error: $what");
        return null;
    }
    Check::ok(!$wantError, "expected error: $what");
    return $result;
}

function real(bool $double, string $last, string $line, callable $fn): void
{
    $got = attempt($fn, $last === 'ERR', $line);
    if ($last === 'ERR' || $got === null) {
        return;
    }
    if ($last === 'NAN') {
        Check::ok(is_nan($got), $line);
    } elseif ($double) {
        Check::eq(Check::hex8($got), str_pad(strtoupper($last), 16, '0', STR_PAD_LEFT), $line);
    } else {
        Check::eq(Check::hex4($got), str_pad(strtoupper($last), 8, '0', STR_PAD_LEFT), $line);
    }
}

function numread(): void
{
    $n = 0;
    foreach (lines('numread.out') as $line) {
        if ($line === '') {
            continue;
        }
        $n++;
        $p = explode('|', $line);
        $last = $p[count($p) - 1];
        $err = $last === 'ERR';
        switch ($p[0]) {
            case 'FREE':
                real(true, $last, $line, static fn () => Fortranio::parseRealFree($p[1]));
                break;
            case 'FREE4':
                real(false, $last, $line, static fn () => Fortranio::parseRealFreeF32($p[1]));
                break;
            case 'FIELD':
                real(true, $last, $line, static fn () => Fortranio::parseRealField($p[5], (int) $p[3], (int) $p[4], (int) $p[2], blanks($p[1])));
                break;
            case 'INT':
                $got = attempt(static fn () => Fortranio::parseIntField($p[3], (int) $p[2], blanks($p[1])), $err, $line);
                if (!$err) {
                    Check::eq($got, (int) $last, $line);
                }
                break;
            case 'RADIX':
                $got = attempt(static fn () => Fortranio::parseRadixField($p[3], (int) $p[2], (int) $p[1], Blanks::Null), $err, $line);
                if (!$err) {
                    Check::eq(strtoupper(bin2hex(pack('J', $got))), str_pad(strtoupper($last), 16, '0', STR_PAD_LEFT), $line);
                }
                break;
            case 'LOGICAL':
                $got = attempt(static fn () => Fortranio::parseLogicalField($p[2], (int) $p[1]), $err, $line);
                if (!$err) {
                    Check::eq($got, $last === 'T', $line);
                }
                break;
            case 'FIXED':
                Check::eq(
                    Fortranio::digitsFixed(Check::bits8($p[1]), (int) $p[2]),
                    str_ends_with($p[3], '.') ? substr($p[3], 0, -1) : $p[3],
                    $line,
                );
                break;
            case 'EXP':
                [$mantissa, $exponent] = explode('E', $p[3]);
                $got = Fortranio::digitsExp(Check::bits8($p[1]), (int) $p[2]);
                Check::eq($got->digits, str_replace('.', '', $mantissa), $line);
                Check::eq($got->exponent, (int) $exponent, $line);
                break;
            default:
                Check::ok(false, "unexpected numread kind: $line");
        }
    }
    Check::ok($n > 1000, "numread lines: $n");
}

function decode(string $item): Value
{
    $c = strpos($item, ':');
    $tag = substr($item, 0, (int) $c);
    $x = substr($item, (int) $c + 1);
    return match ($tag) {
        'I4' => Value::int4((int) $x),
        'I8' => Value::int8((int) $x),
        'R4' => Value::real4(Check::bits4($x)),
        'R8' => Value::real8(Check::bits8($x)),
        'L' => Value::logical($x === 'T'),
        'A' => Value::text($x),
        'C4' => Value::complex4(Check::bits4(explode(':', $x)[0]), Check::bits4(explode(':', $x)[1])),
        'C8' => Value::complex8(Check::bits8(explode(':', $x)[0]), Check::bits8(explode(':', $x)[1])),
        default => throw new InvalidArgumentException($tag),
    };
}

/** @return list<Value> */
function spec(string $s): array
{
    return $s === 'NONE' ? [] : array_map(decode(...), explode(';', $s));
}

function fmtwrite(): void
{
    $cases = [];
    foreach (lines('fmtwrite.out') as $line) {
        if ($line === '') {
            continue;
        }
        $p = explode('|', $line, 4);
        $text = $p[3] ?? '';
        if ($p[2] === 'ERR') {
            $cases[] = [$p[0], $p[1], null];
        } elseif ($p[2] === '1') {
            $cases[] = [$p[0], $p[1], [$text]];
        } else {
            $cases[count($cases) - 1][2][] = $text;
        }
    }
    Check::ok(count($cases) > 1000, 'fmtwrite cases: ' . count($cases));
    foreach ($cases as [$fmt, $spc, $want]) {
        $what = "$fmt | $spc";
        $got = attempt(static function () use ($fmt, $spc): string {
            $f = Format::parse("($fmt)");
            try {
                return $f->write(spec($spc));
            } finally {
                $f->close();
            }
        }, $want === null, $what);
        if ($want !== null) {
            Check::eq($got, implode("\n", $want) . "\n", $what);
        }
    }
}

function listout(): void
{
    $specs = [];
    $want = [];
    foreach (lines('listout.out') as $line) {
        if (str_starts_with($line, '#')) {
            $specs[] = substr($line, 1);
            $want[] = [];
        } else {
            $want[count($want) - 1][] = $line;
        }
    }
    Check::ok(count($specs) > 100, 'listout cases');
    foreach ($specs as $k => $s) {
        Check::eq(Fortranio::listWrite(spec($s)), implode("\n", $want[$k]) . "\n", $s);
    }
}

function unformatted(): void
{
    $variants = [['m4le', 4, Endian::Little], ['m8le', 8, Endian::Little], ['m4be', 4, Endian::Big], ['m8be', 8, Endian::Big]];
    foreach ($variants as [$name, $marker, $endian]) {
        $table = [];
        foreach (lines("unfmt_$name.out") as $line) {
            $p = preg_split('/\s+/', trim($line)) ?: [];
            if (count($p) < 2) {
                continue;
            }
            $key = $p[0] . ' ' . $p[1];
            $table[$key] = ($table[$key] ?? '') . (count($p) > 2 ? (string) hex2bin($p[2]) : '');
        }
        $reader = new RecordReader($table['FILE SEQ'], $marker, $endian);
        $records = [];
        while (($r = $reader->next()) !== null) {
            $records[] = $r;
        }
        $reader->close();
        Check::eq(count($records), 6, "$name record count");
        foreach ($records as $k => $r) {
            Check::eq($r, $table['DATA S' . ($k + 1)], "$name record " . ($k + 1));
        }
        $writer = new RecordWriter($marker, $endian);
        foreach ($records as $r) {
            $writer->write($r);
        }
        $again = $writer->bytes();
        $writer->close();
        $reader = new RecordReader($again, $marker, $endian);
        foreach ($records as $k => $r) {
            Check::eq($reader->next(), $r, "$name rewrite $k");
        }
        Check::eq($reader->next(), null, "$name rewrite end");
    }
}

function compareAndCapture(): void
{
    global $data;
    $text = (string) file_get_contents($data . '/compare.out');
    Check::ok(Fortranio::compareText($text, $text, new CompareOptions(0.0, 0.0, 0, true, false))->equal, 'nan equal');
    Check::ok(!Fortranio::compareText($text, $text, new CompareOptions(0.0, 0.0, 0, false, false))->equal, 'nan unequal');
    $files = [];
    $current = null;
    foreach (lines('capture.out') as $ln) {
        if (str_starts_with($ln, 'FILE ')) {
            $current = preg_split('/\s+/', $ln)[1];
            $files[$current] = '';
        } elseif ($current !== null && trim($ln) !== '') {
            $files[$current] .= (string) hex2bin(trim($ln));
        }
    }
    Check::ok(isset($files['A'], $files['B']), 'capture files');
    foreach ($files as $name => $bytes) {
        $report = Fortranio::replayReport($bytes, 1e-12, 1e-12);
        Check::ok($report->equal, "capture $name: " . $report->text);
    }
}

/** Cases with no recorded data in tests/data; the Java test checks them in the same way. */
function inline(): void
{
    $a = [1.0, 2.0, 3.0, 4.0];
    $b = [1.0, 2.0, 3.0, 4.001];
    Check::ok(!Fortranio::compareArrays($a, $b, [2, 2])->equal, 'arrays differ');
    Check::ok(Fortranio::compareArrays($a, $b, [2, 2], CompareOptions::tolerance(1e-2, 0.0))->equal, 'arrays within tolerance');
    Check::ok(Fortranio::compareArraysF32([1.0, 2.0], [1.0, 2.0], [2])->equal, 'f32 arrays');
    Check::ok(!Fortranio::compareArraysF32([1.0, 2.0], [1.0, 2.5], [2])->equal, 'f32 arrays differ');
    Check::eq(Check::hex4(Fortranio::parseRealFieldF32('  1234', 6, 2)), Check::hex4(12.34), 'field f32');
    $r = Fortranio::listRead('1 2 3', false, [Value::expect(Kind::Real8), Value::expect(Kind::Real8), Value::expect(Kind::Real8)]);
    Check::eq($r->values[2]->re, 3.0, 'list read');
    Check::eq($r->defaulted[0], false, 'not defaulted');
    $f = Format::parse('(F6.2/F5.0)');
    $v = $f->read("1234\n12+3", [Value::expect(Kind::Real8), Value::expect(Kind::Real8)]);
    Check::eq($v[0]->re, 12.34, 'format read 1');
    Check::eq($v[1]->re, 12000.0, 'format read 2');
    $f->close();
    Check::eq(Fortranio::trim('ab   '), 'ab', 'trim');
    Check::eq(Fortranio::expandTabs("a\tb"), 'a       b', 'tabs');
}

numread();
fmtwrite();
listout();
unformatted();
compareAndCapture();
inline();

$replayed = ['parse_real_free', 'parse_real_free_f32', 'parse_real_field', 'parse_int_field', 'parse_radix_field',
    'parse_logical_field', 'digits_fixed', 'digits_exp', 'format_parse', 'format_free', 'format_write', 'list_write',
    'records_new', 'records_next', 'records_free', 'writer_new', 'writer_write', 'writer_bytes', 'writer_free',
    'compare_text', 'replay_report'];
foreach (Check::headerFunctions() as $name) {
    if (!in_array(substr($name, strlen('rm_fortranio_')), $replayed, true)) {
        echo "no replay data: $name: tests/data has no recorded output for it; it is checked with inline cases\n";
    }
}
Check::done('replay');
