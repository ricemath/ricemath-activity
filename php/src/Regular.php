<?php

declare(strict_types=1);

namespace RiceMath\Activity;

use FFI;
use FFI\CData;

/** The regular solution model: molar volumes v in m^3/mol, solubility parameters in Pa^(1/2). */
final readonly class Regular
{
    /**
     * @param list<float> $v
     * @param list<float> $delta
     */
    public function __construct(public array $v, public array $delta)
    {
    }

    /** @param list<mixed> $keep */
    public function toC(FFI $ffi, bool $single, array &$keep): CData
    {
        $s = $ffi->new($single ? 'rm_activity_regular_f32' : 'rm_activity_regular');
        $type = $single ? 'float' : 'double';
        Native::setPointer($ffi, $s, 'v', $type, $this->v, $keep);
        Native::setPointer($ffi, $s, 'delta', $type, $this->delta, $keep);
        return $s;
    }
}
