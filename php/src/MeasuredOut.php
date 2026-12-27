<?php

declare(strict_types=1);

namespace RiceMath\FluidNetwork;

/** A result with its standard deviation and its note. A note of 0 means nothing to report. */
final readonly class MeasuredOut
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }
}
