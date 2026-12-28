<?php

declare(strict_types=1);

namespace RiceMath\Activity;

use FFI;
use FFI\CData;

/** A row-major n by n table: a + b/t + e ln(t) + f t. An empty array means no coefficient. */
final readonly class Interaction
{
    /**
     * @param list<float> $a no unit
     * @param list<float> $b K
     * @param list<float> $e no unit
     * @param list<float> $f 1/K
     */
    public function __construct(
        public int $n,
        public array $a = [],
        public array $b = [],
        public array $e = [],
        public array $f = [],
    ) {
    }

    /** @param list<mixed> $keep */
    public function fill(CData $s, FFI $ffi, bool $single, array &$keep): void
    {
        $type = $single ? 'float' : 'double';
        $s->n = $this->n;
        foreach (['a', 'b', 'e', 'f'] as $name) {
            Native::setPointer($ffi, $s, $name, $type, $this->$name, $keep);
        }
    }

    /** @param list<mixed> $keep */
    public function toC(FFI $ffi, bool $single, array &$keep): CData
    {
        $s = $ffi->new($single ? 'rm_activity_interaction_f32' : 'rm_activity_interaction');
        $this->fill($s, $ffi, $single, $keep);
        return $s;
    }
}
