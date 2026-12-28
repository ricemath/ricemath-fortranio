<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** A tagged Fortran value. To read, make a placeholder with `expect` or `expectText`. */
final readonly class Value
{
    public function __construct(
        public Kind $kind,
        public int $i = 0,
        public float $re = 0.0,
        public float $im = 0.0,
        public string $text = '',
        public int $width = 0,
    ) {
    }

    public static function int4(int $x): self
    {
        return new self(Kind::Int4, i: $x);
    }

    public static function int8(int $x): self
    {
        return new self(Kind::Int8, i: $x);
    }

    public static function real4(float $x): self
    {
        return new self(Kind::Real4, re: $x);
    }

    public static function real8(float $x): self
    {
        return new self(Kind::Real8, re: $x);
    }

    public static function complex4(float $re, float $im): self
    {
        return new self(Kind::Complex4, re: $re, im: $im);
    }

    public static function complex8(float $re, float $im): self
    {
        return new self(Kind::Complex8, re: $re, im: $im);
    }

    public static function logical(bool $x): self
    {
        return new self(Kind::Logical, i: $x ? 1 : 0);
    }

    public static function text(string $x): self
    {
        return new self(Kind::Text, text: $x, width: strlen($x));
    }

    /** A placeholder of a number or logical kind, for a read. */
    public static function expect(Kind $kind): self
    {
        return new self($kind);
    }

    /** A placeholder of a text of `$width` bytes, for a read. */
    public static function expectText(int $width): self
    {
        return new self(Kind::Text, width: $width);
    }
}
