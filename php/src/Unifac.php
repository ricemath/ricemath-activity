<?php

declare(strict_types=1);

namespace RiceMath\Activity;

use FFI;
use FFI\CData;

/** A UNIFAC model: the groups and the m by m table of the main-group interactions. */
final readonly class Unifac
{
    public function __construct(public Groups $groups, public Interaction $psi)
    {
    }

    /** @param list<mixed> $keep */
    public function toC(FFI $ffi, bool $single, array &$keep): CData
    {
        $s = $ffi->new($single ? 'rm_activity_unifac_f32' : 'rm_activity_unifac');
        $this->groups->fill($s->groups, $ffi, $single, $keep);
        $this->psi->fill($s->psi, $ffi, $single, $keep);
        return $s;
    }
}
