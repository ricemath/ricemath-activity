<?php

declare(strict_types=1);

namespace RiceMath\Activity;

/** A pressure (in the pressure unit of the input) and the mole fractions of the other phase. */
final readonly class Pressure
{
    /** @param list<float> $fractions */
    public function __construct(public float $pressure, public array $fractions)
    {
    }
}
