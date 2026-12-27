<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** Result of `digitsExp`: the significant digits and the decimal exponent. */
final readonly class DigitsExp
{
    public function __construct(public string $digits, public int $exponent)
    {
    }
}
