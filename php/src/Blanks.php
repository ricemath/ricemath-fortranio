<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** How a field reads a blank: as nothing (`BN`) or as a zero (`BZ`). */
enum Blanks: int
{
    case Null = 0;
    case Zero = 1;
}
