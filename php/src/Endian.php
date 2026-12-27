<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** Byte order of the record markers of an unformatted file. */
enum Endian: int
{
    case Little = 0;
    case Big = 1;
}
