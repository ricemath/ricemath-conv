<?php

declare(strict_types=1);

// Shared helpers of the test programs. A failed check prints a line and sets the exit code 1.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ({$no}) {$text} at {$file}:{$line}\n");
    exit(1);
});
require dirname(__DIR__) . '/src/autoload.php';

$GLOBALS['failures'] = 0;

function check(bool $ok, string $what): void
{
    if (!$ok) {
        $GLOBALS['failures']++;
        fwrite(STDERR, "FAIL: {$what}\n");
    }
}

function finish(string $name): never
{
    if ($GLOBALS['failures'] > 0) {
        fwrite(STDERR, "{$name}: {$GLOBALS['failures']} failures\n");
        exit(1);
    }
    echo "{$name}: ok\n";
    exit(0);
}

/** The root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}
