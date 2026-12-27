<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

/** The C function names of the header text (each name after rm_activity_ and a prototype line). */
function header_names(string $text): array
{
    preg_match_all('/^[A-Za-z_][\w *]*?\b(rm_activity_\w+)\(/m', $text, $found);
    return array_values(array_unique($found[1]));
}

/** The names that have no call in the PHP source and no reason in the list. */
function missing(array $names, string $source, array $reasons): array
{
    $out = [];
    foreach ($names as $name) {
        if (!str_contains($source, '->' . $name . '(') && !isset($reasons[$name])) {
            $out[] = $name;
        }
    }
    return $out;
}

$headers = '';
foreach (glob(__DIR__ . '/../../capi/include/*.h') ?: [] as $file) {
    $headers .= file_get_contents($file) . "\n";
}
$names = header_names($headers);
T::check($names !== [], 'the headers hold no function name');

$source = '';
foreach (glob(__DIR__ . '/../src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file) . "\n";
}
$reasons = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line, 2);
    T::check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $reasons[$parts[0]] = $parts[1] ?? '';
}
foreach (array_keys($reasons) as $name) {
    T::check(in_array($name, $names, true), "not-in-this-package.tsv names an unknown function: $name");
}
foreach (missing($names, $source, $reasons) as $name) {
    T::check(false, "no PHP call and no reason for $name");
}

// A function with no call and no reason must fail, and the failure must name it.
$fake = $headers . "\nint32_t rm_activity_fake_function_for_test(void);\n";
$gap = missing(header_names($fake), $source, $reasons);
T::check($gap === ['rm_activity_fake_function_for_test'], 'a function without a call is not found');
// A line in the list is enough.
$gap = missing(header_names($fake), $source, $reasons + ['rm_activity_fake_function_for_test' => 'test']);
T::check($gap === [], 'a reason in the list does not count');

// The page names each function.
$page = file_get_contents(__DIR__ . '/../README.md') ?: '';
foreach ($names as $name) {
    $method = lcfirst(str_replace('_', '', ucwords(substr($name, strlen('rm_activity_')), '_')));
    T::check(
        isset($reasons[$name]) || str_contains($page, '`' . $method . '`') || str_contains($page, '::' . $method . '('),
        "the page does not name $method",
    );
}
echo 'coverage: ' . count($names) . " functions of the headers checked\n";
T::done('coverage');
