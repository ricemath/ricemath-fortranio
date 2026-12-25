# Methods of number.rs

All text readers share one scanner. The text is cleaned (blanks and tabs at both ends for the free form; the field of
`w` bytes with the blank rule for the field form), then scanned into a sign and either `inf`, `nan` or a digit string
`D` with a decimal exponent `e10`. The value is `(-1)^s × D × 10^e10`.

## parse_real_free

Calculates: a real number from free-form Fortran text, to the nearest `f64`.

Equation: `x = (-1)^s × D × 10^(E - f)`, where `D` is the integer of all digits, `f` the number of digits after the
point and `E` the exponent. Dimensionless.

Steps: trim blanks and tabs; empty text is an error. Read an optional sign. A letter word is checked in lower case:
`inf`, `infinity`, `nan` or `nan(...)`; any other word is an error. Else read digits, an optional point and digits;
no digit at all is an error. Then an optional exponent: letter `e`, `d` or `q`, or only a sign, then digits (a value
that grows past a large cap stops growing, so the scan cannot overflow). Leading zeros of `D` are dropped. The text
`<digits>e<exp10>` is parsed by the standard library, which rounds once, to nearest, ties to even.

Range and errors: kind `BadNumber` with the byte position of the first wrong character. A too large value gives
infinity, a too small one 0. Any length.

Source: the output of a compiled gfortran 15.2 program (tests/data/numread.out) decides the accepted forms.

## parse_real_free_f32

Same method as `parse_real_free`, with the last step rounded once to the nearest `f32`.

## parse_real_field

Calculates: a real number from a field of width `w`, for the input rules of `F`, `E`, `D` and `G`.

Equation: as `parse_real_free`, with `f = d` when the field has no point, and `e10 = E - f - k` when it has no
exponent (`k` is the scale factor of `kP`; the value is divided by `10^k`). With an exponent the scale factor is not
used.

Steps: the first `w` bytes are taken; blanks are dropped, except that with `Blanks::Zero` a blank after the first
non-blank is a `0`. An all-blank field is 0. A field of only `.` or only a sign is 0. Then the scanner of
`parse_real_free` runs with the digit count `d`.

Range and errors: kind `BadNumber`; the position is the byte in `text`. No limit on `w`.

Source: tests/data/numread.out (gfortran 15.2 output).

## parse_real_field_f32

Same method as `parse_real_field`, rounded once to the nearest `f32`.

## parse_int_field

Calculates: an integer from a field of width `w` (`I w` input).

Steps: clean the field as for `parse_real_field`; an optional sign; digits of base 10 are summed in a `u64` with checked
multiplication and addition. A negative value may reach 2^63. An all-blank field is 0; a lone sign is an error.

Range and errors: `BadNumber` for another character; `Overflow` when the value is not in `i64`.

Source: tests/data/numread.out (gfortran 15.2 output).

## parse_radix_field

Calculates: an unsigned integer in base 2, 8 or 16 (`B`, `O`, `Z` input).

Steps: as `parse_int_field`, with `char::to_digit(radix)` for each digit (letters in either case); a minus sign gives the
two's complement (`wrapping_neg`) of the value.

Range and errors: a base other than 2, 8, 16 is `BadNumber`; a digit that is not of the base is `BadNumber`; a value
above 64 bits is `Overflow`.

Source: tests/data/numread.out (gfortran 15.2 output).

## parse_logical_field

Calculates: a logical from a field of width `w` (`L w` input).

Steps: skip blanks; skip one `.`; the next byte is `T` or `t` (true) or `F` or `f` (false). Any text after it is
ignored (`.TRUE.`, `Tx`).

Range and errors: `BadLogical` for another letter or a blank field, with the position of that byte.

Source: tests/data/numread.out (gfortran 15.2 output).

## digits_fixed

Calculates: the decimal digits of `|x|` with `d` digits after the point, correctly rounded, ties to the even digit.

Derivation. Start from the definition of a binary64 number: a finite `x` is `±m × 2^e` with `m` an integer below 2^53
and `e` an integer (`decompose`: `m = frac + 2^52`, `e = exp - 1075`; for a subnormal `m = frac`, `e = -1074`). The
digits are the integer `N = round(|x| × 10^d)`, so `N = round(m × 2^e × 10^d)`. This is the ratio `n / q` of two
integers: `n = m × 2^max(e,0) × 10^max(d,0)` and `q = 2^max(-e,0)`. (`d` is not negative, so only the powers of 2 can be
in `q`.) Integer division of `n` by `q` gives a quotient and a remainder `r`; compare `2r` with `q`: above rounds up,
below rounds down, equal rounds to the even quotient. Every step is on exact integers (32-bit limbs of an own big
number), so no rounding error enters. The text of `N` is padded with leading zeros to `d + 1` digits and the point is
put `d` digits from the end.

Range and errors: NaN or infinity gives the empty text; no error. The work grows with `d` and with `|e|`.

Source: derived in this section. tests/data/numread.out only checks the result.

## digits_exp

Calculates: the `n` significant digits of `|x|` and the exponent `k`, so that `|x| ≈ d.ddd × 10^k`.

Derivation. With `x = m × 2^e` as for `digits_fixed`, let `e2 = e + bitlen(m) - 1`, so `2^e2 ≤ |x| < 2^(e2+1)`. Then
`k = floor(log10 |x|)` is `floor(e2 × log10 2)` or one more, and `log10 2` is estimated by `78913 / 2^18`
(0.301029...). The `n` digits are `N = round(|x| × 10^(n-1-k))`, computed as in `digits_fixed` (exact big integers, ties
to even; when the power `n-1-k` of 10 is negative it multiplies the denominator `q`). If `N` has more than `n` digits, `k` was too small: add 1 and repeat; if it has fewer, subtract 1 and repeat.
At most 8 tries are made. A rounding that carries (9.99 → 10.0) has `n + 1` digits and is repaired by the same step.

Range and errors: zero gives `n` zeros and `k = 0`. NaN, infinity or `n = 0` give empty digits and `k = 0`. No error.

Source: derived in this section. tests/data/numread.out only checks the result.
