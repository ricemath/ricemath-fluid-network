<?php

declare(strict_types=1);

namespace RiceMath\FluidNetwork;

/** The only exception of the package. It holds the fields of the C error detail. */
final class FluidNetworkException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $argumentPosition = 0,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
        public readonly string $field = '',
        public readonly string $reason = '',
    ) {
        $text = $kind->name . ($field !== '' ? " ($field)" : '') . ($reason !== '' ? ": $reason" : '');
        parent::__construct($text, $kind->value);
    }

    /** Make an error that has only a kind and a reason. */
    public static function of(ErrorKind $kind, string $reason): self
    {
        return new self($kind, reason: $reason);
    }
}
