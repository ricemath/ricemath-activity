<?php

declare(strict_types=1);

namespace RiceMath\Activity;

/** A number with its standard deviation. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }

    /** An exact number: the standard deviation is 0. Use it for each count, such as a charge. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
