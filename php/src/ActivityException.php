<?php

declare(strict_types=1);

namespace RiceMath\Activity;

use FFI\CData;

/** The one exception of the package. It has the fields of the C error detail. */
final class ActivityException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message = '',
        public readonly int $position = -1,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
        public readonly string $field = '',
        public readonly string $reason = '',
    ) {
        parent::__construct($message);
    }

    /** Make the exception of a C error code and its detail struct. */
    public static function fromDetail(int $code, CData $detail): self
    {
        $kind = ErrorKind::fromCode($code);
        $position = ($code >> 8) - 1;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        $message = $kind->name . ' at position ' . $position;
        if ($field !== '') {
            $message .= ', field ' . $field;
        }
        if ($reason !== '') {
            $message .= ': ' . $reason;
        }
        return new self(
            $kind,
            $message,
            $position,
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
            $field,
            $reason,
        );
    }

    /** Make the exception of a library that did not load; the text names what was tried. */
    public static function load(string $message): self
    {
        return new self(ErrorKind::LoadFailed, $message);
    }
}
