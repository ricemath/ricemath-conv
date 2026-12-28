<?php

declare(strict_types=1);

namespace RiceMath\Conv;

/** The one exception of the package. It holds the fields of the C error detail. */
final class ConvException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $position = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
        public readonly string $field = '',
        public readonly string $reason = '',
    ) {
        parent::__construct($message, $kind->value);
    }

    /** Make the exception for a bad argument that PHP finds before the C call. */
    public static function argument(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, "invalid argument {$field}: {$reason}", 1, 0, 0, 0, 0, 0.0, 0.0, $field, $reason);
    }
}
