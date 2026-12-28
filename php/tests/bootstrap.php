<?php

declare(strict_types=1);

/** Shared helpers of the test programs: autoload, checks and the repository root. */

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP message: $message in $file:$line\n");
    exit(1);
});

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\FortranIo\\';
    if (str_starts_with($class, $prefix)) {
        $file = dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});

final class Check
{
    public static int $failures = 0;

    public static function ok(bool $cond, string $what): void
    {
        if (!$cond) {
            self::$failures++;
            fwrite(STDERR, "FAIL: $what\n");
        }
    }

    public static function eq(mixed $got, mixed $want, string $what): void
    {
        self::ok($got === $want, $what . ': got ' . var_export($got, true) . ', want ' . var_export($want, true));
    }

    public static function done(string $name): void
    {
        if (self::$failures > 0) {
            fwrite(STDERR, "$name: " . self::$failures . " failure(s)\n");
            exit(1);
        }
        echo "$name: ok\n";
    }

    public static function root(): string
    {
        return dirname(__DIR__, 2);
    }

    /** The C function names of the headers. Fails when it finds none. */
    public static function headerFunctions(): array
    {
        $text = file_get_contents(self::root() . '/capi/include/ricemath_fortranio.h');
        $text = $text === false ? '' : (string) preg_replace('~/\*.*?\*/~s', '', $text);
        preg_match_all('/^[A-Za-z_][\w \*]*?\b(rm_fortranio_\w+)\s*\(/m', $text, $m);
        $names = array_values(array_unique($m[1]));
        if ($names === []) {
            fwrite(STDERR, "FAIL: no function found in the C headers\n");
            exit(1);
        }
        sort($names);
        return $names;
    }

    public static function bits8(string $hex): float
    {
        return unpack('E', (string) hex2bin(str_pad(strtoupper($hex), 16, '0', STR_PAD_LEFT)))[1];
    }

    public static function bits4(string $hex): float
    {
        return unpack('G', (string) hex2bin(str_pad(strtoupper($hex), 8, '0', STR_PAD_LEFT)))[1];
    }

    public static function hex8(float $x): string
    {
        return strtoupper(bin2hex(pack('E', $x)));
    }

    public static function hex4(float $x): string
    {
        return strtoupper(bin2hex(pack('G', $x)));
    }
}
