<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Activity\ActivityException;
use RiceMath\Activity\ErrorKind;
use RiceMath\Activity\Loader;

$name = Loader::libraryName();
T::check(Loader::candidates(null, '/a/lib') === ['/a/lib/' . $name, $name], 'order without the variable');
T::check(
    Loader::candidates('/env/x.so', '/a/lib/') === ['/env/x.so', '/a/lib/' . $name, $name],
    'order with the variable',
);
T::check(Loader::candidates('', '/a/lib') === ['/a/lib/' . $name, $name], 'an empty variable is skipped');

$declarations = file_get_contents(__DIR__ . '/../src/declarations.h');
T::check($declarations !== false && !str_contains($declarations, '#'), 'declarations.h has a preprocessor line');

// Nothing can load: the message names each place.
try {
    Loader::open((string) $declarations, '/nonexistent-dir/env.so', '/nonexistent-dir/lib');
    T::check(false, 'the loader found a library that is not there');
} catch (ActivityException $error) {
    $text = $error->getMessage();
    T::check($error->kind === ErrorKind::LoadFailed, 'the kind of a load error');
    T::check(str_contains($text, '/nonexistent-dir/env.so'), 'the message names the variable path');
    T::check(str_contains($text, '/nonexistent-dir/lib'), 'the message names the lib folder');
    T::check(str_contains($text, $name), 'the message names the system name');
    T::check(str_contains($text, 'RICEMATH_ACTIVITY_LIB'), 'the message names the variable');
}

// The variable wins; then the lib folder.
$built = getenv('RICEMATH_ACTIVITY_LIB');
T::check(is_string($built) && is_file($built), 'RICEMATH_ACTIVITY_LIB must name the built library');
if (is_string($built) && is_file($built)) {
    $ffi = Loader::open((string) $declarations, $built, '/nonexistent-dir/lib');
    T::check($ffi->rm_activity_error_kind(257) === 1, 'open with the variable');
    $dir = sys_get_temp_dir() . '/ricemath-php-loader-' . getmypid();
    mkdir($dir);
    copy($built, $dir . '/' . $name);
    $ffi = Loader::open((string) $declarations, '/nonexistent-dir/env.so', $dir);
    T::check($ffi->rm_activity_error_kind(257) === 1, 'open from the lib folder after a bad variable');
    unlink($dir . '/' . $name);
    rmdir($dir);
}
T::done('loader');
