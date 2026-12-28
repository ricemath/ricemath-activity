<?php

declare(strict_types=1);

namespace RiceMath\Activity;

use FFI;
use FFI\CData;

/** The groups of the UNIFAC models: n components, m subgroups, and the group tables. */
final readonly class Groups
{
    /**
     * @param list<float> $r volumes of the subgroups, no unit
     * @param list<float> $q surfaces of the subgroups, no unit
     * @param list<int> $main zero-based main group of each subgroup
     * @param list<float> $nu whole counts, n by m, row-major
     */
    public function __construct(
        public int $n,
        public int $m,
        public array $r,
        public array $q,
        public array $main,
        public array $nu,
    ) {
    }

    /** @param list<mixed> $keep */
    public function fill(CData $s, FFI $ffi, bool $single, array &$keep): void
    {
        $type = $single ? 'float' : 'double';
        $s->n = $this->n;
        $s->m = $this->m;
        Native::setPointer($ffi, $s, 'r', $type, $this->r, $keep);
        Native::setPointer($ffi, $s, 'q', $type, $this->q, $keep);
        Native::setPointer($ffi, $s, 'main', 'size_t', $this->main, $keep);
        Native::setPointer($ffi, $s, 'nu', $type, $this->nu, $keep);
    }
}
