<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** Options of a comparison. No options (null) means exact numbers. */
final readonly class CompareOptions
{
    public function __construct(
        public float $absTol = 0.0,
        public float $relTol = 0.0,
        public int $printedDigits = 0,
        public bool $nanEqual = false,
        public bool $exactBlanks = false,
    ) {
    }

    /** Options with the two tolerances only. */
    public static function tolerance(float $absTol, float $relTol): self
    {
        return new self($absTol, $relTol);
    }
}
