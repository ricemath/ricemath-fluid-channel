<?php

declare(strict_types=1);

namespace RiceMath\FluidChannel;

/** Loads the C library one time. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** The file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_fluid_channel_capi.dylib',
            'Windows' => 'ricemath_fluid_channel_capi.dll',
            default => 'libricemath_fluid_channel_capi.so',
        };
    }

    /** Return the FFI object. Order: RICEMATH_FLUID_CHANNEL_LIB, php/lib/, the system search. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        $candidates = [];
        $env = getenv('RICEMATH_FLUID_CHANNEL_LIB');
        if (is_string($env) && $env !== '') {
            $candidates[] = ['RICEMATH_FLUID_CHANNEL_LIB', $env];
        }
        $candidates[] = ['php/lib', dirname(__DIR__) . '/lib/' . self::fileName()];
        $candidates[] = ['system search', self::fileName()];
        foreach ($candidates as [$label, $path]) {
            try {
                if ($label !== 'system search' && !is_file($path)) {
                    throw new \RuntimeException('no such file');
                }
                self::$ffi = \FFI::cdef($declarations, $path);
                return self::$ffi;
            } catch (\Throwable $e) {
                $tried[] = $label . ' (' . $path . '): ' . $e->getMessage();
            }
        }
        throw new FluidChannelException(
            ErrorKind::LibraryNotFound,
            'the C library did not load. Tried: ' . implode('; ', $tried),
        );
    }
}
