<?php

declare(strict_types=1);

/** The loader tries RICEMATH_FORTRANIO_LIB, then php/lib/, then the system search. */

require __DIR__ . '/bootstrap.php';

use RiceMath\FortranIo\ErrorKind;
use RiceMath\FortranIo\Fortranio;
use RiceMath\FortranIo\FortranIoException;
use RiceMath\FortranIo\Native;

$good = getenv('RICEMATH_FORTRANIO_LIB');
Check::ok(is_string($good) && is_file($good), 'RICEMATH_FORTRANIO_LIB names the built library');
Check::eq(Fortranio::parseRealFree('2.5'), 2.5, 'load with the environment variable');

// A second process with a wrong path: the library is found later in the order, or the error names all tries.
$code = 'require ' . var_export(__DIR__ . '/bootstrap.php', true)
    . '; try { RiceMath\FortranIo\Fortranio::parseRealFree("1"); echo "LOADED"; }'
    . ' catch (RiceMath\FortranIo\FortranIoException $e) { echo $e->kind->name, "|", $e->reason; }';
$cmd = 'RICEMATH_FORTRANIO_LIB=/nonexistent/' . Native::fileName() . ' ' . escapeshellarg(PHP_BINARY)
    . ' -d ffi.enable=1 -r ' . escapeshellarg($code) . ' 2>&1';
$out = (string) shell_exec($cmd);
if (!str_starts_with($out, 'LOADED')) {
    Check::ok(str_starts_with($out, ErrorKind::Library->name . '|'), "bad path: $out");
    Check::ok(str_contains($out, 'RICEMATH_FORTRANIO_LIB'), 'the error names the variable');
    Check::ok(str_contains($out, 'php/lib'), 'the error names php/lib');
    Check::ok(str_contains($out, 'system search'), 'the error names the system search');
}
Check::done('loader');
