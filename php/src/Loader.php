<?php

declare(strict_types=1);

namespace RiceMath\Activity;

use FFI;

/** Finds and opens the C library. Order: RICEMATH_ACTIVITY_LIB, then php/lib/, then the system. */
final class Loader
{
    /** The file name of the C library on this system. */
    public static function libraryName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_activity_capi.dll',
            'Darwin' => 'libricemath_activity_capi.dylib',
            default => 'libricemath_activity_capi.so',
        };
    }

    /**
     * The places to try, in order.
     *
     * @return list<string>
     */
    public static function candidates(?string $env, string $libDir): array
    {
        $list = [];
        if ($env !== null && $env !== '') {
            $list[] = $env;
        }
        $list[] = rtrim($libDir, '/\\') . DIRECTORY_SEPARATOR . self::libraryName();
        $list[] = self::libraryName();
        return $list;
    }

    /** Open the library. The exception names each place that was tried and why it failed. */
    public static function open(string $declarations, ?string $env, string $libDir): FFI
    {
        if (!extension_loaded('ffi')) {
            throw ActivityException::load('the PHP extension ffi is not loaded');
        }
        $tried = [];
        foreach (self::candidates($env, $libDir) as $place) {
            $isPath = str_contains($place, '/') || str_contains($place, '\\');
            if ($isPath && !is_file($place)) {
                $tried[] = $place . ' (no such file)';
                continue;
            }
            try {
                return FFI::cdef($declarations, $place);
            } catch (\FFI\Exception $error) {
                $tried[] = $place . ' (' . $error->getMessage() . ')';
            }
        }
        throw ActivityException::load(
            'cannot load the C library; tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_ACTIVITY_LIB to the full path of ' . self::libraryName()
            . ' and check that ffi.enable is 1 or preload.',
        );
    }
}
