<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** The kind of an error. The first five values are the status codes of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case Length = 2;
    case Overflow = 3;
    case NullPointer = 4;
    case Internal = 5;
    /** The C library cannot be loaded, or a handle was closed. */
    case Library = 100;
}
