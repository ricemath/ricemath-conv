<?php

declare(strict_types=1);

// Coverage: each function of the C headers has a wrapper or a line in php/not-in-this-package.tsv.
require __DIR__ . '/bootstrap.php';

use RiceMath\Conv\Conv;
use RiceMath\Conv\Signatures;

/**
 * Names of the functions that have no wrapper and no reason.
 *
 * @param list<string> $symbols the names in the headers
 * @param list<string> $wrapped the names with a wrapper
 * @param list<string> $excluded the names with a reason
 * @return list<string>
 */
function uncovered(array $symbols, array $wrapped, array $excluded): array
{
    return array_values(array_diff($symbols, $wrapped, $excluded));
}

/** @return list<string> */
function headerSymbols(): array
{
    $found = [];
    foreach (glob(repoRoot() . '/capi/include/*.h') ?: [] as $file) {
        preg_match_all('/\b(rm_conv_[a-z0-9_]+)\(/', (string) file_get_contents($file), $m);
        $found = [...$found, ...$m[1]];
    }
    return array_values(array_unique($found));
}

$symbols = headerSymbols();
check($symbols !== [], 'the headers have no function: the reader is wrong');
$wrapped = [];
foreach (Signatures::TABLE as $php => $sig) {
    check(method_exists(Conv::class, $php), "{$php} has no static method");
    $wrapped[] = $sig['symbol'];
}
$excluded = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line !== '' && $line[0] !== '#') {
        $parts = explode("\t", $line);
        check(count($parts) === 2 && $parts[1] !== '', "line of not-in-this-package.tsv needs a reason: {$line}");
        $excluded[] = $parts[0];
    }
}
foreach (uncovered($symbols, $wrapped, $excluded) as $name) {
    check(false, "no PHP call and no line in not-in-this-package.tsv for {$name}");
}
$declared = (string) file_get_contents(dirname(__DIR__) . '/src/declarations.h');
foreach ($symbols as $name) {
    check(str_contains($declared, $name . '('), "{$name} is not in declarations.h");
}

// The check itself: a function with no call and no reason is found and named.
$missing = uncovered([...$symbols, 'rm_conv_invented_function'], $wrapped, $excluded);
check($missing === ['rm_conv_invented_function'], 'the check does not name a missing function');
check(uncovered([...$symbols, 'rm_conv_invented_function'], $wrapped, [...$excluded, 'rm_conv_invented_function']) === [], 'a reason must close a function');

echo 'coverage: ' . count($symbols) . ' functions in the headers, ' . count($excluded) . " with a reason\n";
finish('coverage');
