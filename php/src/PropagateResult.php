<?php

declare(strict_types=1);

namespace RiceMath\FluidNetwork;

/** The outputs of a propagate call, and the gradient (one row for each output) when asked. */
final readonly class PropagateResult
{
    /**
     * @param list<MeasuredOut> $outputs
     * @param list<list<float>>|null $gradient
     */
    public function __construct(public array $outputs, public ?array $gradient)
    {
    }
}
