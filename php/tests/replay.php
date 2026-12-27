<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Activity\Activity;
use RiceMath\Activity\ActivityException;
use RiceMath\Activity\Groups;
use RiceMath\Activity\Interaction;
use RiceMath\Activity\Nrtl;
use RiceMath\Activity\Pressure;
use RiceMath\Activity\Regular;
use RiceMath\Activity\Unifac;
use RiceMath\Activity\Uniquac;

// The reference calls: the same data and the same checks as the Java replay test (result bits and
// error fields), then the pressure rows with the tolerances of the Java pressure test.
const NAMES = [
    'margulesLnGamma', 'margulesGibbsExcess', 'vanLaarLnGamma', 'vanLaarGibbsExcess',
    'wilsonLnGamma', 'wilsonGibbsExcess', 'nrtlLnGamma', 'nrtlGibbsExcess',
    'uniquacLnGamma', 'uniquacGibbsExcess', 'regularLnGamma', 'regularGibbsExcess',
    'regularFloryHugginsLnGamma', 'regularFloryHugginsGibbsExcess', 'unifacLnGamma',
    'unifacGibbsExcess', 'unifacDortmundLnGamma', 'unifacDortmundGibbsExcess',
    'unifacWorkLen', 'margulesLnGammaDx', 'margulesStability', 'vanLaarLnGammaDx',
    'vanLaarStability', 'nrtlLnGammaDn', 'regularLnGammaDn', 'regularFloryHugginsLnGammaDn',
    'uniquacLnGammaDn', 'bubblePressure', 'dewPressure', 'dhllLnGamma', 'edhLnGamma',
    'daviesLnGamma', 'pitzerLnGamma', 'pitzerOsmoticCoefficient',
];

/** @return list<float> */
function decode(string $text): array
{
    if ($text === '-') {
        return [];
    }
    $out = [];
    foreach (explode(',', $text) as $hex) {
        $out[] = unpack('E', hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT)))[1];
    }
    return $out;
}

/** Reads the input slots of a reference row. */
final class Cursor
{
    public int $position = 0;

    /** @param list<float> $values */
    public function __construct(public array $values)
    {
    }

    public function next(): float
    {
        return $this->values[$this->position++];
    }

    /** @return list<float> */
    public function array(): array
    {
        $length = (int) $this->next();
        $out = array_slice($this->values, $this->position, $length);
        $this->position += $length;
        return $out;
    }

    /** @return list<float> */
    public function rest(): array
    {
        $out = array_slice($this->values, $this->position);
        $this->position = count($this->values);
        return $out;
    }

    public function interaction(): Interaction
    {
        $n = (int) $this->next();
        return new Interaction($n, $this->array(), $this->array(), $this->array(), $this->array());
    }

    public function model(int $number): object
    {
        if ($number >= 14 && $number <= 17) {
            $n = (int) $this->next();
            $m = (int) $this->next();
            $r = $this->array();
            $q = $this->array();
            $main = array_map('intval', $this->array());
            $groups = new Groups($n, $m, $r, $q, $main, $this->array());
            return new Unifac($groups, $this->interaction());
        }
        if (($number >= 10 && $number <= 13) || $number === 24 || $number === 25) {
            return new Regular($this->array(), $this->array());
        }
        if ($number === 8 || $number === 9 || $number === 26) {
            $r = $this->array();
            $q = $this->array();
            return new Uniquac($this->interaction(), $r, $q);
        }
        $table = $this->interaction();
        if ($number === 6 || $number === 7 || $number === 23) {
            return new Nrtl($table, $this->array());
        }
        return $table;
    }
}

/** @return list<mixed> */
function arguments(int $number, Cursor $c): array
{
    $args = [];
    if ($number === 18) {
        $args = [(int) $c->next(), (int) $c->next()];
    } elseif ($number <= 3 || ($number >= 19 && $number <= 22) || $number >= 29) {
        while ($c->position < count($c->values)) {
            $args[] = $c->next();
        }
    } elseif ($number === 27 || $number === 28) {
        $args = [$c->array(), $c->array()];
        if ($c->next() !== 0.0) {
            throw new RuntimeException('unknown callback slot');
        }
        $args[] = static fn(array $x): array => array_fill(0, count($x), NAN);
    } else {
        $args = [$c->model($number), $c->next(), $c->rest()];
    }
    if ($c->position !== count($c->values)) {
        throw new RuntimeException('unused input slots');
    }
    return $args;
}

/** @return list<float> */
function result_list(mixed $value): array
{
    if ($value instanceof Pressure) {
        return [$value->pressure, ...$value->fractions];
    }
    return is_array($value) ? array_values($value) : [(float) $value];
}

$path = $argv[1] ?? '';
$lines = is_file($path) ? file($path, FILE_IGNORE_NEW_LINES) : false;
T::check($lines !== false && count($lines) > 1, 'the reference data is missing: ' . $path);
$lines = $lines ?: [''];
$covered = [];
$count = 0;
foreach ($lines as $line) {
    if (str_starts_with($line, 'END ')) {
        continue;
    }
    $row = explode("\t", $line);
    if (count($row) !== 8 || $row[0] !== 'R') {
        T::check(false, "bad reference row: $line");
        continue;
    }
    $single = $row[1] === 'f32';
    $number = (int) $row[2];
    $wanted = (int) $row[6];
    $cursor = new Cursor(decode($row[4]));
    $args = arguments($number, $cursor);
    $method = NAMES[$number] . ($single && $number !== 18 ? 'F32' : '');
    $label = NAMES[$number] . ' ' . $row[1] . ' case ' . $row[3];
    try {
        $got = result_list(Activity::$method(...$args));
        $expected = decode($row[5]);
        T::check($wanted === 0 && count($got) === count($expected), "$label: status or shape");
        foreach ($got as $i => $value) {
            T::check(isset($expected[$i]) && same_bits($value, $expected[$i]), "$label index $i: $value");
        }
    } catch (ActivityException $error) {
        $field = $error->field === '' ? '-' : $error->field;
        T::check($error->kind->value === $wanted && $field === $row[7], "$label: $error");
    }
    $covered[$row[1] . ':' . $number] = true;
    $count++;
}
T::check(end($lines) === "END $count", 'the count of reference rows');
foreach (NAMES as $i => $name) {
    T::check(isset($covered["f64:$i"]) && ($i >= 29 || isset($covered["f32:$i"])), "uncovered reference function $name");
}
echo "replay: $count reference calls compared with the native bits and the error fields\n";

// Functions with no replay data are named, with the reason. This is not a failure.
$replayed = [];
foreach (NAMES as $name) {
    $replayed[$name] = true;
    $replayed[$name . 'F32'] = true;
}
$source = file_get_contents(__DIR__ . '/../src/Activity.php') ?: '';
preg_match_all('/public static function (\w+)\(/', $source, $found);
foreach ($found[1] as $name) {
    if (!isset($replayed[$name])) {
        echo "no replay data: $name: the reference data holds no call of this function\n";
    }
}

// The pressure rows of the oracle files, with the tolerance of each row.
function numbers(string $text): array
{
    if ($text === '-') {
        return [];
    }
    return array_map(static fn(string $s): float => match ($s) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $s,
    }, explode(',', $text));
}

$cases = [];
foreach (file(__DIR__ . '/../../tests/fixtures/cases.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#' || str_starts_with($line, 'case')) {
        continue;
    }
    $row = explode("\t", $line);
    $cases[$row[0]][$row[1]] = numbers($row[2]);
}
$pressureRows = 0;
foreach ([false, true] as $single) {
    $cache = [];
    $file = __DIR__ . '/../../tests/fixtures/' . ($single ? 'values_f32.tsv' : 'values.tsv');
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if (!str_starts_with($line, "bubble_pressure\t") && !str_starts_with($line, "dew_pressure\t")) {
            continue;
        }
        $row = explode("\t", $line);
        if ($row[5] !== '-') {
            continue;
        }
        $key = implode("\t", array_slice($row, 0, 4));
        if (!isset($cache[$key])) {
            $model = $cases[$row[1]];
            $n = (int) $model['n'][0];
            $table = new Interaction($n, $model['a'] ?? [], $model['b'] ?? [], $model['e'] ?? [], $model['f'] ?? []);
            $t = (float) $row[2];
            $lnGamma = static fn(array $x): array => $single
                ? Activity::wilsonLnGammaF32($table, $t, $x)
                : Activity::wilsonLnGamma($table, $t, $x);
            $input = numbers($row[3]);
            $dew = $row[0] === 'dew_pressure';
            $method = ($dew ? 'dewPressure' : 'bubblePressure') . ($single ? 'F32' : '');
            $cache[$key] = result_list(Activity::$method($model['psat'], $input, $lnGamma));
        }
        $got = $cache[$key][(int) $row[4]];
        $want = (float) $row[6];
        $bound = (float) $row[8] * ($single ? 2 ** -23 : 2 ** -52) * (float) $row[7];
        T::check(is_finite($got) && abs($got - $want) <= $bound, "pressure row: $line got=$got bound=$bound");
        $pressureRows++;
    }
}
T::check($pressureRows >= 400, "incomplete pressure data: $pressureRows");
echo "pressure: $pressureRows oracle values at the recorded tolerances\n";
T::done('replay');
