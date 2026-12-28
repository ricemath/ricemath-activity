<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// The page: no preparation line, the words that must not be there, the example and its output.
$root = dirname(__DIR__, 2);
$page = file_get_contents($root . '/php/README.md');
T::check($page !== false, 'the page is missing');
$page = (string) $page;
T::check(!str_contains($page, 'in preparation'), 'the page still says that the package is in preparation');
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath'] as $word) {
    T::check(!str_contains($page, $word), "the page must not say: $word");
}
foreach (['## Release notes', '## Install', '## Example', 'ffi.enable', 'preload', 'path repository'] as $word) {
    T::check(str_contains($page, $word), "the page lacks: $word");
}
T::check(str_contains($page, '<!-- php-functions:begin -->') && str_contains($page, '<!-- php-functions:end -->'), 'markers');

// Take the first php block and the first text block after the Example title.
$start = strpos($page, "\n## Example");
T::check($start !== false, 'no Example title');
$part = substr($page, (int) $start);
$code = preg_match('/```php\n(.*?)```/s', $part, $c) === 1 ? $c[1] : '';
$want = preg_match('/\nOutput:\n\n```text\n(.*?)```/s', $part, $o) === 1 ? $o[1] : '';
T::check($code !== '' && $want !== '', 'the example or its output is not on the page');

$dir = $root . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$file = $dir . '/example.php';
file_put_contents($file, $code);
$lib = getenv('RICEMATH_ACTIVITY_LIB');
T::check(is_string($lib) && is_file($lib), 'RICEMATH_ACTIVITY_LIB must name the built library');
$command = 'cd ' . escapeshellarg($root) . ' && RICEMATH_ACTIVITY_LIB=' . escapeshellarg((string) $lib)
    . ' ' . escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 '
    . escapeshellarg($file) . ' 2>&1';
$got = (string) shell_exec($command);
T::check($got === $want, "the output of the example differs.\n--- page:\n$want--- run:\n$got");
echo "page: the example ran and its output was compared\n";
T::done('page');
