<?php

declare(strict_types=1);

namespace RiceMath\Conv;

/** A result with its standard deviation. Both fields have the same shape and unit. */
final readonly class Uncertain
{
    /**
     * @param list<float>|float $value the result
     * @param list<float>|float $stdDev the standard deviation of each value
     */
    public function __construct(public array|float $value, public array|float $stdDev)
    {
    }
}
