<?php

declare(strict_types=1);

// The loader tries RICEMATH_FLUID_CHANNEL_LIB, then php/lib/, then the system search, and names each.
require __DIR__ . '/check.php';

use RiceMath\FluidChannel\ErrorKind;
use RiceMath\FluidChannel\FluidChannelException;
use RiceMath\FluidChannel\Library;

$good = getenv('RICEMATH_FLUID_CHANNEL_LIB');
check(is_string($good) && is_file($good), 'the test needs RICEMATH_FLUID_CHANNEL_LIB');
if (($argv[1] ?? '') === 'child') {
    putenv('RICEMATH_FLUID_CHANNEL_LIB=/nonexistent/' . Library::fileName());
    $onSystem = true;
    try {
        \FFI::cdef('', Library::fileName());
    } catch (\Throwable) {
        $onSystem = false;
    }
    try {
        Library::ffi();
        if ($onSystem) {
            echo "loader: the system search finds the library here; the error path is not tested\n";
            exit(0);
        }
        fail('the loader found a library that is not there');
    } catch (FluidChannelException $e) {
        check($e->kind === ErrorKind::LibraryNotFound, 'kind LibraryNotFound');
        foreach (['RICEMATH_FLUID_CHANNEL_LIB', '/nonexistent/', 'php/lib', 'system search'] as $word) {
            check(str_contains($e->reason, $word), "the message does not name: $word");
        }
    }
    echo "loader: ok\n";
    exit(0);
}
check(Library::ffi()->rm_fluidchannel_version() !== null, 'the library from the variable loads');
// A second process, with a path that is wrong and no other library, must fail with the list.
$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg(__FILE__) . ' child 2>&1';
$lines = [];
exec($cmd, $lines, $code);
check($code === 0, "child failed:\n" . implode("\n", $lines));
echo implode("\n", $lines) . "\n";
