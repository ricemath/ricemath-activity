<?php

declare(strict_types=1);

// Shared by the test programs: no message of PHP is allowed, and each check counts.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "FAIL: PHP message ($no) $text in $file:$line\n");
    exit(1);
});

require __DIR__ . '/../src/autoload.php';

/** Count and report one check; any failure ends the program with exit code 1 at the end. */
final class T
{
    public static int $passed = 0;
    public static int $failed = 0;

    public static function check(bool $ok, string $what): void
    {
        if ($ok) {
            self::$passed++;
            return;
        }
        self::$failed++;
        fwrite(STDERR, "FAIL: $what\n");
    }

    public static function done(string $name): never
    {
        echo $name . ': ' . self::$passed . ' checks passed, ' . self::$failed . " failed\n";
        exit(self::$failed === 0 ? 0 : 1);
    }
}

/** Compare two doubles by their bits. */
function same_bits(float $a, float $b): bool
{
    return pack('E', $a) === pack('E', $b);
}
