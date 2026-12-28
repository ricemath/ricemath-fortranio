<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** Result of a comparison: `equal` and the report text. */
final readonly class CompareReport
{
    public function __construct(public bool $equal, public string $text)
    {
    }
}
