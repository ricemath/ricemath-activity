<?php

declare(strict_types=1);

namespace RiceMath\Activity;

/** Keeps an exception thrown in a callback, so that it can pass the C frames. */
final class CallbackTrap
{
    public ?\Throwable $error = null;

    /** Throw the kept exception, if there is one. */
    public function rethrow(): void
    {
        if ($this->error !== null) {
            $error = $this->error;
            $this->error = null;
            throw $error;
        }
    }
}
