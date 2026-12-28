<?php

declare(strict_types=1);

namespace RiceMath\Activity;

/** The kind of an error. The numbers 0 to 9 are the kinds of the C library. */
enum ErrorKind: int
{
    case Ok = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case NotConverged = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case BadStdDev = 7;
    case BadCorrelation = 8;
    case Unavailable = 9;
    /** The C library could not be loaded (not a code of the C library). */
    case LoadFailed = 100;

    /** Return the kind of a C error code (the low 8 bits). */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }
}
