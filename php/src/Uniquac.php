<?php

declare(strict_types=1);

namespace RiceMath\Activity;

use FFI;
use FFI\CData;

/** The UNIQUAC model: the table tau, and the volumes r and the surfaces q (no unit). */
final readonly class Uniquac
{
    /**
     * @param list<float> $r
     * @param list<float> $q
     */
    public function __construct(public Interaction $tau, public array $r, public array $q)
    {
    }

    /** @param list<mixed> $keep */
    public function toC(FFI $ffi, bool $single, array &$keep): CData
    {
        $s = $ffi->new($single ? 'rm_activity_uniquac_f32' : 'rm_activity_uniquac');
        $type = $single ? 'float' : 'double';
        $this->tau->fill($s->tau, $ffi, $single, $keep);
        Native::setPointer($ffi, $s, 'r', $type, $this->r, $keep);
        Native::setPointer($ffi, $s, 'q', $type, $this->q, $keep);
        return $s;
    }
}
