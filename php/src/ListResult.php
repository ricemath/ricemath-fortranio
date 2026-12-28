<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** Result of `listRead`: the values, and a flag for each value that a null item left unset. */
final readonly class ListResult
{
    /**
     * @param list<Value> $values
     * @param list<bool> $defaulted
     */
    public function __construct(public array $values, public array $defaulted)
    {
    }
}
