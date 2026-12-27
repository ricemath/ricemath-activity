<?php

declare(strict_types=1);

namespace RiceMath\Activity;

use FFI;
use FFI\CData;

/** The NRTL model: the table tau and the dimensionless n by n table alpha. */
final readonly class Nrtl
{
    /** @param list<float> $alpha */
    public function __construct(public Interaction $tau, public array $alpha)
    {
    }

    /** @param list<mixed> $keep */
    public function toC(FFI $ffi, bool $single, array &$keep): CData
    {
        $s = $ffi->new($single ? 'rm_activity_nrtl_f32' : 'rm_activity_nrtl');
        $this->tau->fill($s->tau, $ffi, $single, $keep);
        Native::setPointer($ffi, $s, 'alpha', $single ? 'float' : 'double', $this->alpha, $keep);
        return $s;
    }
}
