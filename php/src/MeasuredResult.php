<?php

declare(strict_types=1);

namespace RiceMath\Activity;

/** A result with its standard deviation and its note (0 when there is nothing to report). */
final readonly class MeasuredResult
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }

    /** False when the library gives no value for this output (the note kind is 2). */
    public function isAvailable(): bool
    {
        return ($this->note & 255) !== 2;
    }

    /** True when an input is within 2 standard deviations of its limit (the note kind is 1). */
    public function isNearLimit(): bool
    {
        return ($this->note & 255) === 1;
    }
}
