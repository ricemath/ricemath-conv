<?php

declare(strict_types=1);

// Replays the reference data that the Java tests replay, with the same bounds.
require __DIR__ . '/bootstrap.php';

use RiceMath\Conv\Conv;
use RiceMath\Conv\ConvException;
use RiceMath\Conv\ErrorKind;
use RiceMath\Conv\Result;
use RiceMath\Conv\Signatures;
use RiceMath\Conv\Uncertain;

$replayed = [];

function number(string $s): float
{
    return match ($s) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $s,
    };
}

/** @return list<float> */
function values(string $s): array
{
    return ($s === 'empty' || $s === '-' || $s === '') ? [] : array_map('number', explode(',', $s));
}

function phpName(string $function, bool $single): string
{
    $parts = explode('_', $function);
    $name = array_shift($parts) . implode('', array_map('ucfirst', $parts));
    return $name . (($single && isset(Signatures::TABLE[$name . 'F32'])) ? 'F32' : '');
}

/** Compare a result with the reference at the bound of the Java test. */
function bound(array $actual, string $reference, string $tolerance, string $scales, bool $single, string $routeX, string $label): void
{
    $expected = values($reference);
    $scale = values($scales);
    check(count($actual) === count($expected), "{$label}: result length " . count($actual) . ' ' . count($expected));
    if (count($actual) !== count($expected)) {
        return;
    }
    $eps = $single ? 2 ** -23 : 2 ** -52;
    $tiny = $single ? 1.1754943508222875e-38 : 2.2250738585072014e-308;
    [$mode, $factor] = explode(':', $tolerance);
    $factor = (float) $factor;
    $norm = $mode === 'norm';
    $x = $routeX === '-' ? $expected : values($routeX);
    $error = 0.0;
    $divergence = 0.0;
    $dx = 0.0;
    foreach ($expected as $i => $want) {
        if (!is_finite($want)) {
            check(is_nan($want) ? is_nan($actual[$i]) : $actual[$i] === $want, "{$label}: nonfinite result");
            continue;
        }
        $limit = $factor * ($eps * $scale[$norm ? 0 : $i] + $tiny);
        check(is_finite($actual[$i]), "{$label}: finite result");
        $d = abs($actual[$i] - $want);
        if ($norm) {
            $error = hypot($error, $d);
            $divergence = hypot($divergence, $want - $x[$i]);
            $dx = hypot($dx, $actual[$i] - $x[$i]);
        } else {
            check($d <= $limit, "{$label}: element bound {$d} > {$limit}");
            check(!is_finite($x[$i]) || abs($actual[$i] - $x[$i]) <= $limit + abs($x[$i] - $want), "{$label}: route X element bound");
        }
    }
    if ($norm) {
        $limit = $factor * ($eps * $scale[0] + $tiny);
        check($error <= $limit, "{$label}: norm bound {$error} > {$limit}");
        check($dx <= $limit + $divergence, "{$label}: route X norm bound");
    }
}

/** @return list<list<string>> */
function tsv(string $path): array
{
    $rows = [];
    foreach (file(repoRoot() . '/' . $path, FILE_IGNORE_NEW_LINES) as $line) {
        if ($line !== '' && $line[0] !== '#' && !str_starts_with($line, 'function')) {
            $rows[] = explode("\t", $line);
        }
    }
    return $rows;
}

function scratchLen(string $function, array $x, array $k, string $block, bool $single): int
{
    $f32 = $single ? 'F32' : '';
    return match ($function) {
        'wiener_deconvolve' => Conv::{'wienerScratchLen' . $f32}(count($x)),
        'overlap_save' => Conv::{'streamScratchLen' . $f32}(count($k), (int) $block),
        default => Conv::{'fftScratchLen' . $f32}(count($x), count($k)),
    };
}

function fixtureRows(bool $single): void
{
    global $replayed;
    $rows = 0;
    foreach (tsv('tests/fixtures/values' . ($single ? '_f32' : '') . '.tsv') as $f) {
        if ($f[2] !== 'r') {
            continue;
        }
        $name = phpName($f[0], $single);
        $x = values($f[5]);
        $k = values($f[6]);
        $scratch = 0;
        try {
            $scratch = scratchLen($f[0], $x, $k, $f[4], $single);
        } catch (ConvException) {
            // The function itself checks an invalid fixture input.
        }
        $args = [];
        foreach (Signatures::TABLE[$name]['params'] as [$role, $pname]) {
            if ($role === 'array' || $role === 'scalar') {
                $args[$pname] = match ($pname) {
                    'x', 'y' => $x,
                    'k' => $k,
                    'mode' => match ($f[3]) { 'same' => 1, 'valid' => 2, default => 0 },
                    'block' => (int) $f[4],
                    'snr' => number($f[4]),
                    'nout' => (int) $f[7],
                    'nscratch' => $scratch,
                    'nhistory' => max(0, count($k) - 1),
                    default => throw new LogicException("unexpected parameter {$pname} of {$name}"),
                };
            }
        }
        $label = ($single ? 'f32 ' : 'f64 ') . $f[0] . ' ' . $f[1];
        try {
            $out = Conv::$name(...$args);
            check($f[8] === '-', "{$label}: expected error {$f[8]}");
            $out = $out instanceof Result ? $out->fields['out'] : $out;
            bound($out, $f[9], $f[10], $f[11], $single, $f[12], $label);
        } catch (ConvException $e) {
            check($e->kind === ErrorKind::InvalidInput && $f[8] === 'InvalidInput:' . $e->field, "{$label}: unexpected error {$e->getMessage()}");
        }
        $replayed[$name] = true;
        $rows++;
    }
    check($rows > 100, 'the fixture file has too few rows');
    echo 'PHP ' . ($single ? 'f32' : 'f64') . " replay: {$rows} rows at repository bounds\n";
}

/** True when a decimal text is above the largest PHP integer. */
function aboveRange(string $t): bool
{
    $t = ltrim($t, '0');
    $max = (string) PHP_INT_MAX;
    return strlen($t) > strlen($max) || (strlen($t) === strlen($max) && strcmp($t, $max) > 0);
}

/** @return list<int>|null */
function exactArgs(string $tokens): ?array
{
    $args = [];
    foreach (explode(',', $tokens) as $t) {
        $named = match ($t) {
            'full', 'direct' => 0,
            'same', 'fft' => 1,
            'valid', 'overlap_add' => 2,
            default => null,
        };
        if ($named === null && (!ctype_digit($t) || aboveRange($t))) {
            return null;
        }
        $args[] = $named ?? (int) $t;
    }
    return $args;
}

function exactRows(): void
{
    global $replayed;
    $rows = 0;
    $skipped = 0;
    foreach (tsv('tests/fixtures/exact.tsv') as $f) {
        $args = exactArgs($f[1]);
        if ($args === null) {
            $skipped += 2;
            continue;
        }
        foreach ([false, true] as $single) {
            $name = phpName($f[0], $single);
            try {
                $got = Conv::$name(...$args);
                $text = $f[0] === 'choose_method' ? ['direct', 'fft', 'overlap_add'][$got] : sprintf('%u', $got);
                check($f[2] === '-' && $text === $f[3], implode(' ', $f) . " got {$text}");
                if ($f[4] !== '-') {
                    check($text === $f[4], 'exact route X');
                }
            } catch (ConvException $e) {
                $got = $e->kind === ErrorKind::NoValue ? 'NoValue' : 'InvalidInput:' . $e->field;
                check($f[2] === $got, implode(' ', $f) . " got {$e->getMessage()}");
            }
            $replayed[$name] = true;
            $rows++;
        }
    }
    check($rows > 1000, 'the exact file has too few rows');
    echo "PHP exact replay: {$rows} rows, {$skipped} rows left out (a value above the PHP integer range)\n";
}

function baselineAndPeaks(): void
{
    global $replayed;
    $rows = 0;
    foreach (tsv('tests/data/baseline.tsv') as $r) {
        if ($r[0] !== 'baseline_two_ranges') {
            continue;
        }
        $x = values($r[6]);
        $out = Conv::baselineTwoRanges($x, values($r[7]), [number($r[2]), number($r[3])], [number($r[4]), number($r[5])], count($x), count($x));
        foreach (values($r[8]) as $i => $w) {
            check(abs($out->fields['baseline'][$i] - $w) <= 1e-12, "two ranges {$r[1]}");
        }
        $replayed['baselineTwoRanges'] = true;
        $rows++;
    }
    foreach (tsv('tests/data/peaks.tsv') as $r) {
        if ($r[0] !== 'find_peaks' || $r[1] === 'gauss') {
            continue;
        }
        $x = values($r[6]);
        $want = values($r[8]);
        $limits = [number($r[5]), number($r[3]), number($r[4]), NAN, number($r[2])];
        $limits = array_map(static fn (float $v): float => is_finite($v) ? $v : NAN, $limits);
        $peaks = Conv::findPeaks($x, values($r[7]), $limits, count($x), 8 * count($x) + 8);
        check(count($peaks) * 10 === count($want), "peak count {$r[1]}");
        foreach ($peaks as $i => $p) {
            check($p->index === (int) $want[$i * 10] && abs($p->height - $want[$i * 10 + 2]) <= 1e-12, "peak {$r[1]}");
        }
        if ($peaks !== []) {
            check(Conv::peakSnr($peaks[0], 2.0) > 0, 'snr');
        }
        $replayed['findPeaks'] = true;
        $rows++;
    }
    check($rows > 0, 'no baseline or peak rows');
    echo "PHP baseline and peaks: {$rows} rows\n";
}

/** @return array<string, mixed> */
function namedArgs(string $function, array $given): array
{
    $args = [];
    foreach (Signatures::TABLE[$function]['params'] as [$role, $p]) {
        if ($role === 'array' || $role === 'scalar') {
            $args[$p] = $given[$p] ?? 64;
        }
    }
    return $args;
}

function expectedVariance(string $base, int $t): float
{
    $x = [1.0, -2.0, 3.0];
    $k = [2.0, -0.5];
    $sd = [0.1, 0.2, 0.3];
    $sk = 0.05;
    $circular = str_starts_with($base, 'circular');
    $correlate = str_ends_with($base, 'orrelate');
    $variance = 0.0;
    foreach (array_keys($k) as $j) {
        $index = $circular ? (($t + ($correlate ? $j : -$j)) % 3 + 3) % 3 : $t - $j;
        $tap = ($correlate && !$circular) ? count($k) - 1 - $j : $j;
        if ($index >= 0 && $index < count($x)) {
            $variance += ($sd[$index] * $k[$tap]) ** 2 + ($x[$index] * $sk) ** 2 + ($sd[$index] * $sk) ** 2;
        }
    }
    return $variance;
}

function uncertainCase(string $base, bool $single): void
{
    global $replayed;
    $n = str_starts_with($base, 'circular') ? 3 : 4;
    $plain = $base . ($single ? 'F32' : '');
    $uncertain = $base . 'U' . ($single ? 'F32' : '');
    $given = ['x' => [1.0, -2.0, 3.0], 'k' => [2.0, -0.5], 'stdDev' => [0.1, 0.2, 0.3], 'stdDevK' => [0.05],
        'mode' => 0, 'noutStd' => $n, 'nout' => $n];
    $args = namedArgs($uncertain, $given);
    $result = Conv::$uncertain(...$args);
    check($result instanceof Uncertain && count($result->value) === $n, "{$uncertain} count");
    check($result->value === Conv::$plain(...namedArgs($plain, $given)), "{$uncertain} value bits");
    for ($t = 0; $t < $n; $t++) {
        $u = $result->stdDev[$t];
        check(abs($u * $u - expectedVariance($base, $t)) < ($single ? 1e-6 : 1e-13), "{$uncertain} direct variance");
    }
    foreach ([[-1.0], [NAN], [INF], [], [0.0, 0.0]] as $invalid) {
        try {
            Conv::$uncertain(...[...$args, 'stdDev' => $invalid]);
            check(false, "{$uncertain} accepted an invalid std_dev");
        } catch (ConvException $e) {
            check($e->field === 'std_dev', "{$uncertain} error field {$e->field}");
        }
    }
    $zero = Conv::$uncertain(...[...$args, 'stdDev' => [0.0], 'stdDevK' => [0.0]]);
    check($zero->stdDev === array_fill(0, $n, 0.0), "{$uncertain} zero uncertainty");
    $replayed[$uncertain] = true;
    $replayed[$plain] = true;
}

function uncertainty(): void
{
    global $replayed;
    foreach (['convolve', 'correlate', 'fftconvolve', 'fftcorrelate', 'oaconvolve', 'oacorrelate', 'circularConvolve', 'circularCorrelate'] as $base) {
        uncertainCase($base, false);
        uncertainCase($base, true);
    }
    $out = Conv::convolve3d([1.0, -2.0, 3.0, 0.5], [1, 2, 2], [0.25, -0.5], [1, 1, 2], 0, 6);
    check(count($out) === 6, 'volume count');
    $replayed['convolve3d'] = true;
    echo "PHP expanded: uncertainty bits, direct variances, invalid inputs, zero uncertainty and volume passed\n";
}

fixtureRows(false);
fixtureRows(true);
exactRows();
baselineAndPeaks();
uncertainty();

$names = array_values(array_filter(array_keys(Signatures::TABLE), static fn (string $n): bool => !isset($replayed[$n])));
echo 'Functions with no replay data (not a failure): ' . count($names) . "\n";
foreach ($names as $name) {
    echo "  {$name}: the reference data of the repository has no rows for this function\n";
}
finish('replay');
