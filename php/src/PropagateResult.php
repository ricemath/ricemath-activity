<?php

declare(strict_types=1);

namespace RiceMath\Activity;

/** The result of a propagate call: one entry for each output; the gradient has one row for each. */
final readonly class PropagateResult
{
    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<int> $notes
     * @param list<list<float>> $gradient
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public array $gradient,
    ) {
    }
}
