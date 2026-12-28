<?php

declare(strict_types=1);

// Errors: the kind, the position, the fields of the C detail, and the argument checks of PHP.
require __DIR__ . '/bootstrap.php';

use RiceMath\Conv\Conv;
use RiceMath\Conv\ConvException;
use RiceMath\Conv\ErrorKind;

// A failed call: the output space is too short.
try {
    Conv::convolve([1.0, 2.0], [1.0], 0, 1);
    check(false, 'a short output space was accepted');
} catch (ConvException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind is InvalidInput');
    check($e->field === 'out', "field is out, got {$e->field}");
    check($e->reason !== '', 'reason is not empty');
    check($e->position > 0, 'position of the argument is set');
    check(str_contains($e->getMessage(), 'out'), 'message names the field');
    check($e->getCode() === ErrorKind::InvalidInput->value, 'code is the kind');
}

// A bad degree names the argument.
try {
    Conv::baselinePolynomial([0.0, 1.0, 2.0, 3.0], [0.0, 1.0, 2.0, 3.0], 9, 0, 4, 4);
    check(false, 'degree 9 was accepted');
} catch (ConvException $e) {
    check(str_contains($e->getMessage(), 'degree'), "bad degree: {$e->getMessage()}");
}

// A length that does not fit gives NoValue.
try {
    Conv::fftLen(PHP_INT_MAX, PHP_INT_MAX);
    check(false, 'a huge length was accepted');
} catch (ConvException $e) {
    check($e->kind === ErrorKind::NoValue || $e->kind === ErrorKind::InvalidInput, 'kind of a huge length');
}

// PHP checks the arguments before the C call.
foreach ([
    'negative size' => static fn () => Conv::fftLen(-1, 2),
    'text in array' => static fn () => Conv::convolve(['a'], [1.0], 0, 1),
    'array is not a list of numbers' => static fn () => Conv::convolve([[1.0]], [1.0], 0, 1),
] as $name => $call) {
    try {
        $call();
        check(false, "{$name}: no exception");
    } catch (ConvException $e) {
        check($e->kind === ErrorKind::InvalidInput && $e->field !== '', "{$name}: {$e->getMessage()}");
    } catch (TypeError) {
        // PHP strict types refuse the argument before the library is called.
    }
}

// Text functions and a good call.
check(Conv::errorKindName(1) !== '', 'error kind name');
check(preg_match('/^[0-9]+\.[0-9]+\.[0-9]+/', Conv::version()) === 1, 'version');
check(Conv::convolve([1.0, 2.0, 3.0], [1.0, 1.0], 0, 4) === [1.0, 3.0, 5.0, 3.0], 'convolve result');
check(Conv::fftconvolve([1.0, 2.0, 3.0], [1.0, 1.0], 0, 2 * Conv::fftScratchLen(3, 2), 4) === [1.0, 3.0, 5.0, 3.0], 'fftconvolve result');
check(Conv::convolveF32([1.0, 2.0], [1.0], 0, 2) === [1.0, 2.0], 'f32 result');
finish('errors');
