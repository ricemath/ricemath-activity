<?php

declare(strict_types=1);

namespace RiceMath\Activity;

use FFI;
use FFI\CData;

/** Helpers for the generated class Activity. */
final class Native
{
    private static ?FFI $ffi = null;

    /** The FFI object of the C library; it opens the library on the first call. */
    public static function ffi(): FFI
    {
        if (self::$ffi === null) {
            $env = getenv('RICEMATH_ACTIVITY_LIB');
            $text = file_get_contents(__DIR__ . '/declarations.h');
            if ($text === false) {
                throw ActivityException::load('cannot read declarations.h');
            }
            self::$ffi = Loader::open($text, $env === false ? null : $env, __DIR__ . '/../lib');
        }
        return self::$ffi;
    }

    /** Make a C array from a PHP list. */
    public static function array(FFI $ffi, string $type, array $values): CData
    {
        $array = $ffi->new($type . '[' . max(1, count($values)) . ']');
        $integer = $type === 'size_t' || str_starts_with($type, 'int');
        $i = 0;
        foreach ($values as $value) {
            $array[$i++] = $integer ? (int) $value : (float) $value;
        }
        return $array;
    }

    /**
     * Set a pointer field of a struct to a new C array. An empty list leaves null and length 0.
     *
     * @param list<mixed> $keep
     */
    public static function setPointer(
        FFI $ffi,
        CData $struct,
        string $name,
        string $type,
        array $values,
        array &$keep,
    ): void {
        $length = $name . '_len';
        $struct->$length = count($values);
        if ($values === []) {
            return;
        }
        $array = self::array($ffi, $type, $values);
        $keep[] = $array;
        $struct->$name = $ffi->cast($type . ' *', $array);
    }

    /** Flatten a list of rows. */
    public static function flat(array $matrix): array
    {
        $out = [];
        foreach ($matrix as $row) {
            if (is_array($row)) {
                foreach ($row as $value) {
                    $out[] = $value;
                }
            } else {
                $out[] = $row;
            }
        }
        return $out;
    }

    /** Read the first n entries of a C array. */
    public static function read(CData $array, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $array[$i];
        }
        return $out;
    }

    /** Read a static C text (the FFI gives a PHP string for a C text). */
    public static function text(string|CData|null $text): string
    {
        if ($text === null) {
            return '';
        }
        return is_string($text) ? $text : FFI::string($text);
    }

    /** Throw the exception of a C error code that is not 0. */
    public static function check(int $code, CData $detail): void
    {
        if ($code !== 0) {
            throw ActivityException::fromDetail($code, $detail);
        }
    }

    /** Make a C callback from a PHP function that takes a list and gives a list of logarithms. */
    public static function callback(callable $function, bool $single, CallbackTrap $trap): \Closure
    {
        $type = $single ? 'float' : 'double';
        return static function (CData $x, int $n, CData $out) use ($function, $trap, $type): float {
            try {
                $values = [];
                for ($i = 0; $i < $n; $i++) {
                    $values[] = (float) $x[$i];
                }
                $result = $function($values);
                if (!is_array($result) || count($result) !== $n) {
                    throw new \UnexpectedValueException("the callback must return $n numbers ($type)");
                }
                $i = 0;
                foreach ($result as $value) {
                    $out[$i++] = (float) $value;
                }
                return 0.0;
            } catch (\Throwable $error) {
                $trap->error ??= $error;
                return NAN;
            }
        };
    }

    /** Make a C measured struct (type rm_measured or rm_measured_f32). */
    public static function measured(FFI $ffi, string $type, Measured $m): CData
    {
        $c = $ffi->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /**
     * Read the measured outputs: one result, or a list when the call has several.
     *
     * @return MeasuredResult|list<MeasuredResult>
     */
    public static function measuredOut(CData $out, int $count): MeasuredResult|array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $note = (int) $out[$i]->note;
            $list[] = new MeasuredResult(
                (float) $out[$i]->value,
                (float) $out[$i]->std_dev,
                $note,
                Activity::noteText($note),
            );
        }
        return $count === 1 ? $list[0] : $list;
    }

    /** Read the outputs of a propagate call. */
    public static function propagated(
        int $outputs,
        int $inputs,
        CData $values,
        CData $stdDevs,
        CData $notes,
        CData $gradient,
    ): PropagateResult {
        $rows = [];
        for ($o = 0; $o < $outputs; $o++) {
            $rows[] = self::read(self::offset($gradient, $o * $inputs), $inputs);
        }
        return new PropagateResult(
            self::read($values, $outputs),
            self::read($stdDevs, $outputs),
            array_map('intval', self::read($notes, $outputs)),
            $rows,
        );
    }

    /** A view that starts at an offset of a C array (a copy of the entries is not needed). */
    private static function offset(CData $array, int $start): CData
    {
        return $start === 0 ? $array : FFI::addr($array[$start]);
    }
}
