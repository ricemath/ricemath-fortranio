<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** The kind of a Fortran value. The numbers are the kind codes of the C library. */
enum Kind: int
{
    case Int4 = 0;
    case Int8 = 1;
    case Real4 = 2;
    case Real8 = 3;
    case Complex4 = 4;
    case Complex8 = 5;
    case Logical = 6;
    case Text = 7;
}
