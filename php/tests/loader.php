<?php

declare(strict_types=1);

// The loader: the order of the places, and the text of the exception.
require __DIR__ . '/bootstrap.php';

use RiceMath\Conv\Conv;
use RiceMath\Conv\ConvException;
use RiceMath\Conv\ErrorKind;
use RiceMath\Conv\Native;

$good = getenv('RICEMATH_CONV_LIB');
check(is_string($good) && $good !== '', 'the test needs RICEMATH_CONV_LIB');

putenv('RICEMATH_CONV_LIB=/nonexistent/place/' . Native::fileName());
$list = Native::candidates();
check(count($list) === 3, 'three places are tried');
check($list[0] === '/nonexistent/place/' . Native::fileName(), 'first the environment variable');
check(str_ends_with($list[1], '/php/lib/' . Native::fileName()) || str_ends_with($list[1], '/lib/' . Native::fileName()), 'second the folder php/lib');
check($list[2] === Native::fileName(), 'last the system search');

if (!is_file($list[1])) {
    try {
        Conv::version();
        check(false, 'the loader found a library that is not there');
    } catch (ConvException $e) {
        check($e->kind === ErrorKind::LibraryNotFound, 'kind is LibraryNotFound');
        foreach ($list as $place) {
            check(str_contains($e->getMessage(), $place), "the message names {$place}");
        }
    }
}

putenv('RICEMATH_CONV_LIB=' . $good);
check(preg_match('/^[0-9]+\./', Conv::version()) === 1, 'the library loads after a failed try');
putenv('RICEMATH_CONV_LIB');
check(Native::candidates()[0] !== $good, 'without the variable the first place is php/lib');
finish('loader');
