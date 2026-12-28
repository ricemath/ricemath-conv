<?php

declare(strict_types=1);

// The page php/README.md: the example runs and prints the output of the page; the table is whole.
require __DIR__ . '/bootstrap.php';

use RiceMath\Conv\Signatures;

$page = (string) file_get_contents(repoRoot() . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
check(!preg_match('/composer require ricemath\//', $page), 'the page has a composer require command');
check(!preg_match('/on (Maven Central|Packagist|NuGet)/i', $page), 'the page names a package index as a place of the package');

$example = null;
$expected = null;
$start = strpos($page, '## Example');
if ($start !== false) {
    $rest = substr($page, $start);
    if (preg_match('/```php\n(.*?)```\n.*?```text\n(.*?)```/s', $rest, $m) === 1) {
        [$example, $expected] = [$m[1], $m[2]];
    }
}
check($example !== null, 'the page has no example with its output');

if ($example !== null) {
    $dir = repoRoot() . '/target/php/example';
    if (!is_dir($dir . '/vendor')) {
        mkdir($dir . '/vendor', 0o755, true);
    }
    file_put_contents($dir . '/vendor/autoload.php', "<?php\nrequire " . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ";\n");
    file_put_contents($dir . '/example.php', $example);
    $command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=E_ALL -d display_errors=1 ' . escapeshellarg($dir . '/example.php') . ' 2>&1';
    $output = [];
    $code = 0;
    exec($command, $output, $code);
    $actual = implode("\n", $output) . "\n";
    check($code === 0, "the example exits with code {$code}");
    check($actual === $expected, "the output of the example differs from the page:\n{$actual}");
}

// Each function has a line in the table of the page.
$table = (string) preg_replace('/^.*<!-- functions:begin -->/s', '', $page);
foreach (array_keys(Signatures::TABLE) as $name) {
    check(str_contains($table, "`{$name}`"), "the table of the page has no line for {$name}");
}
foreach (['## Install', '## Example', '## How to read an error', '## How to read a result with a standard deviation', '## Functions', '## Release notes'] as $heading) {
    check(str_contains($page, "\n{$heading}\n"), "the page has no section {$heading}");
}
finish('page');
