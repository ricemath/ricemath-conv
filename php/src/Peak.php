<?php

declare(strict_types=1);

namespace RiceMath\Conv;

/** One peak found in a record. Positions and heights are in the units of the input. */
final readonly class Peak
{
    public function __construct(
        public int $index,
        public float $position,
        public float $height,
        public float $fitHeight,
        public float $prominence,
        public int $leftBase,
        public int $rightBase,
        public float $width,
        public float $leftX,
        public float $rightX,
    ) {
    }
}
