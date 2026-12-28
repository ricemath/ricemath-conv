<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
use RiceMath\Conv\Conv;
echo Conv::version(), "\n";
print_r(Conv::convolve([1.0,2.0,3.0],[1.0,1.0],0,4));
echo Conv::fftLen(3,2), "\n";
var_dump(Conv::fftconvolveU([1.0,2,3],[1.0,1],[0.1],[0.1],0,4,16,8,8));
