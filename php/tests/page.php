<?php

declare(strict_types=1);

/** The page php/README.md: its example runs and gives the output that the page shows. */

require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(Check::root() . '/php/README.md');
Check::ok(!str_contains($page, '<!-- package: in preparation -->'), 'the page has no in-preparation line');
Check::ok(str_contains($page, "\n## Release notes"), 'release notes');
Check::ok(str_contains($page, "\n## Functions"), 'functions');
Check::ok(preg_match('/composer require ricemath\//', $page) === 0, 'no composer require command');
Check::ok(preg_match('/(on|in) (Maven Central|Packagist|NuGet)/i', $page) === 0, 'no claim of a package index');
$haveCode = preg_match('/```php\n(.*?)```/s', $page, $code) === 1;
$haveWant = preg_match('/Output:\n\n```text\n(.*?)```/s', $page, $want) === 1;
Check::ok($haveCode && $haveWant, 'the page has an example and its output');
if ($haveCode && $haveWant) {
    $dir = $argv[1] ?? '';
    Check::ok($dir !== '' && is_dir($dir), 'usage: page.php <work folder>');
    file_put_contents($dir . '/example.php', $code[1]);
    $stub = "<?php\nrequire " . var_export(__DIR__ . '/bootstrap.php', true) . ";\n";
    if (!is_dir($dir . '/vendor')) {
        mkdir($dir . '/vendor');
    }
    file_put_contents($dir . '/vendor/autoload.php', $stub);
    $cmd = 'cd ' . escapeshellarg($dir) . ' && ' . escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 example.php 2>&1';
    $got = (string) shell_exec($cmd);
    Check::eq($got, $want[1], 'the example output');
}
Check::done('page');
