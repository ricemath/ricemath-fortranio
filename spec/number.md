# number: rules

Source of the rules: the output of `tests/oracle/numread.f90` compiled with gfortran 15.2 (data in `tests/data/numread.out`).
Rules taken only from the text of the standard have `read: none` in PROVENANCE.md.

## Reading
- Free form (`parse_real_free`): optional sign; digits with an optional point (`1.5`, `.5`, `5.`); an exponent with the
  letter E, D or Q (any case), or with no letter and a sign (`1.5+3`); `inf`, `infinity`, `nan`, `nan(...)`. Blanks at
  both ends are ignored. The result is rounded once from the decimal text.
- Field (`parse_real_field`, for F, E, D, G input): the first `w` bytes. Blanks before the first character are ignored.
  `BN` (default): other blanks are not there. `BZ`: they are zeros. An all-blank field is 0.
  Without a point, the last `d` digits are the fraction, also when there is an exponent (`1E2` with d=1 is 10).
  The scale factor `k` divides by 10^k only when there is no exponent. A field of only `.` or a sign is 0
  (gfortran; the text of the standard is silent).
- Integer (`parse_int_field`): sign and digits; overflow of `i64` is an error of kind `Overflow`.
- B, O, Z (`parse_radix_field`): digits of the base; a sign is accepted, a minus gives the two's complement
  (gfortran). Result `u64`.
- Logical (`parse_logical_field`): blanks, an optional point, `T` or `F` in any case; the rest is ignored.
  A blank field is an error (gfortran).

## Writing digits
`digits_fixed(x, d)` and `digits_exp(x, n)` use exact integers (no float arithmetic). The binary value is rounded once;
a tie goes to the even digit: 0.25 with d=1 gives `0.2`, 0.35 gives `0.3` as the binary value is below 0.35.
`core::fmt` is not used by the library; the test with 100000 values compares both.

## Errors
Each error has a kind, a byte position in the input and a reason. No input makes a function panic (the fuzz test uses
a fixed seed).
