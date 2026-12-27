<?php

declare(strict_types=1);

/** Each C function has a call in the wrapper or a line in php/not-in-this-package.tsv. */

require __DIR__ . '/bootstrap.php';

$names = Check::headerFunctions();
$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= (string) file_get_contents($file);
}
$excluded = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line);
    Check::ok(count($parts) === 2 && trim($parts[1]) !== '', "not-in-this-package.tsv: need function, tab, reason: $line");
    $excluded[$parts[0]] = true;
}
foreach ($names as $name) {
    $called = preg_match('/\b' . preg_quote($name, '/') . '\b/', $source) === 1;
    Check::ok($called || isset($excluded[$name]), "function without a PHP call or a reason: $name");
    Check::ok(!($called && isset($excluded[$name])), "function with a call and a line in the tsv: $name");
}
foreach (array_keys($excluded) as $name) {
    Check::ok(in_array($name, $names, true), "the tsv names a function that the headers do not have: $name");
}
$page = (string) file_get_contents(Check::root() . '/php/README.md');
foreach ($names as $name) {
    Check::ok(str_contains($page, '`' . $name . '`'), "function not on php/README.md: $name");
}
echo 'coverage: ' . count($names) . " functions read from the headers\n";
Check::done('coverage');
