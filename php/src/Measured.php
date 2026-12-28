<?php

declare(strict_types=1);

namespace RiceMath\FluidNetwork;

/** An input with its standard deviation. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }

    /** Make a number with no deviation. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
