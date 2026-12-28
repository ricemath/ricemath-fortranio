<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** An error of the library. It has the fields of the error detail of the C library. */
final class FortranIoException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $arg = '',
        public readonly int $position = 0,
        public readonly string $reason = '',
    ) {
        parent::__construct($kind->name . ' ' . $arg . ' at ' . $position . ': ' . $reason);
    }
}
