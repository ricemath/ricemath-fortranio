<?php

declare(strict_types=1);

/** Errors are exceptions with the fields of the C error detail. */

require __DIR__ . '/bootstrap.php';

use RiceMath\FortranIo\ErrorKind;
use RiceMath\FortranIo\Format;
use RiceMath\FortranIo\Fortranio;
use RiceMath\FortranIo\FortranIoException;
use RiceMath\FortranIo\Value;

try {
    Fortranio::parseRealFree('abc');
    Check::ok(false, 'expected an error');
} catch (FortranIoException $e) {
    Check::eq($e->kind, ErrorKind::InvalidInput, 'kind');
    Check::eq($e->arg, 'text', 'arg');
    Check::eq($e->position, 0, 'position');
    Check::ok($e->reason !== '', 'reason');
}
try {
    Format::parse('(I5');
    Check::ok(false, 'expected a format error');
} catch (FortranIoException $e) {
    Check::eq($e->kind, ErrorKind::InvalidInput, 'format kind');
}
try {
    Fortranio::parseIntField('99999999999999999999', 20);
    Check::ok(false, 'expected an overflow');
} catch (FortranIoException $e) {
    Check::ok($e->kind === ErrorKind::Overflow || $e->kind === ErrorKind::InvalidInput, 'overflow kind');
}
$f = Format::parse('(I5)');
$f->close();
$f->close();
try {
    $f->write([Value::int4(1)]);
    Check::ok(false, 'expected a closed error');
} catch (FortranIoException $e) {
    Check::eq($e->kind, ErrorKind::Library, 'closed kind');
}
// A long output grows the buffer.
$long = Fortranio::trim(str_repeat('a', 5000) . '   ');
Check::eq(strlen($long), 5000, 'long trim');
Check::done('errors');
