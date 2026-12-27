<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** Loads the C library once and keeps the FFI object. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** The name of the library file on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_fortranio_capi.dylib',
            'Windows' => 'ricemath_fortranio_capi.dll',
            default => 'libricemath_fortranio_capi.so',
        };
    }

    /** The FFI object. The first call loads the library. */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            self::$ffi = self::load();
        }
        return self::$ffi;
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new FortranIoException(
                ErrorKind::Library,
                'ffi',
                0,
                'the PHP extension ffi is not loaded; set ffi.enable=1 (or preload) and load ext-ffi',
            );
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new FortranIoException(ErrorKind::Library, 'declarations', 0, 'declarations.h is not readable');
        }
        $name = self::fileName();
        $tried = [];
        $candidates = [];
        $env = getenv('RICEMATH_FORTRANIO_LIB');
        if (is_string($env) && $env !== '') {
            $candidates[] = ['RICEMATH_FORTRANIO_LIB', $env];
        }
        $candidates[] = ['php/lib', dirname(__DIR__) . '/lib/' . $name];
        $candidates[] = ['system search', $name];
        foreach ($candidates as [$origin, $path]) {
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $origin . ' (' . $path . '): ' . $e->getMessage();
            }
        }
        throw new FortranIoException(
            ErrorKind::Library,
            'library',
            0,
            'cannot load ' . $name . '; tried ' . implode('; ', $tried),
        );
    }
}
