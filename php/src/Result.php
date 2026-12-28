<?php

declare(strict_types=1);

namespace RiceMath\Conv;

/** A result with several named parts. */
final readonly class Result
{
    /** @param array<string, mixed> $fields the parts, by name */
    public function __construct(public array $fields)
    {
    }
}
