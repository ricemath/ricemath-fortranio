# format: rules of the parser

`Format::parse(text)` reads a FORMAT with or without the outer parentheses. Blanks are free outside text; upper and
lower case are the same.

Items: repeat counts (1 to 100000), groups, the unlimited group `*( )` (the last item), `I w[.m]`, `B`, `O`, `Z` (same
form), `F w.d`, `E w.d[Ee]`, `D w.d`, `EN`, `ES`, `EX` (parse only), `G w.d[Ee]`, `G0[.d]`, `L w`, `A[w]`, `nX`, `X`
(= 1X), `T n`, `TL n`, `TR n`, `/` (also with a count), `:`, `S`, `SP`, `SS`, `kP` (k may have a sign), `BN`, `BZ`,
`DC`, `DP`, `RU`, `RD`, `RZ`, `RN`, `RC`, `RP`, text in `'..'` or `".."` with doubled quotes, `nH` text.

Comma: needed between items, except next to `/` and `:`, and after `kP`. A comma before `)` or at the start is an error.

Limits: 8 nested groups inside the outer list (more: kind `Limit`); every number at most 100000.
`F w.d` needs `.d`. `T n` needs n >= 1. A repeat count is only for data descriptors, groups and `/`.

Normal form (`Display`): outer parentheses, upper case, no blanks, commas between items, text in single quotes with
doubled quotes, `nH` printed as quoted text, `X` printed as `1X`. It parses to the same parts.

Errors have the byte position and name the missing part. The rules come from the text of the standard
(`read: none`); gfortran was not used for this parser.

# format: rules of writing (src/format/write.rs)

The reference is gfortran 15.2; the program tests/oracle/fmtwrite.f90 makes 20 000 lines (tests/data/fmtwrite.out) and
tests/format_write_oracle.rs compares each one. Where gfortran and the text of the standard differ, gfortran is right.

- Digits are exact: the decimal value of the binary number, rounded by the mode (`RU`, `RD`, `RZ`, `RN`, `RC`; the
  default and `RN` round ties to even, `RC` away from zero). For `RU` and `RD` in `F`, the value is first rounded to nearest at
  20 digits below the last written digit (1e-20 with RU F10.0 is `1.`, 1e-21 is `0.`).
- `Fw.d`: a result that does not fit is `w` asterisks. The 0 before the point is written when there is room and left out
  when not (`0.5` F4.3 `.500`; `-0.5` F3.2 `***`). `w = 0` leaves it out (`F0.3` of 0.5 and of 0 give `.500`, `.000`).
  A negative value that rounds to zero keeps its minus sign. `kP` multiplies the value by 10^k.
- `Ew.d[Ee]`, `Dw.d`: `0.ddd` and an exponent `E+dd`; an exponent of three digits drops the letter; with `Ee` the letter
  stays and a larger exponent gives asterisks. `w = 0` writes an exponent of 3 digits for real(8) and 2 for real(4), with the
  letter. `kP` with k > 0: k digits before the point and d-k+1 after; -d < k <= 0: |k| zeros after the point and d-|k| digits;
  other k is an error. `E` with `d = 0` and `k <= 0` is an error.
- `ES`: one digit before the point that is not 0. `EN`: the exponent is a multiple of 3, 1 to 3 digits before the point.
  `kP` has no effect on them. `d = 0` is allowed. Zero gives `0.000E+00`.
- `Gw.d[Ee]`: the choice looks at the value rounded to 16 digits, then to `d` digits with ties away from zero (9.9995 with
  G12.4 chooses the F form with 2 decimals: `10.00`, as the oracle shows). Value in [0.1, 10^d): the F form with `d - e` decimals and `e + 2` blanks (4 without
  `Ee`) at the end, and no scale factor; else the E form. A result that does not fit is `w` asterisks. For integers,
  logicals and text `Gw.d` is `Iw`, `Lw`, `Aw`. `G0` and `G0.d` use the widths that are needed; `G0` without `d` uses 17 digits
  for real(8) and 9 for real(4).
- `Inf`, `-Inf`, `NaN` at the right end (`Infinity` with room for it); `NaN` has no sign.
- `Iw.m`: `m > w` with `w > 0` is an error; `I0.0` of 0 is one blank. `SP` writes `+`. `B`, `O`, `Z`: two's complement of 4 or 8
  bytes for negative numbers; they also take reals (the bits).
- `Lw`: right-justified `T` or `F`; gfortran also accepts a number (non-zero is `T`). `Aw`: shorter than the text takes the
  left part, longer is right-justified.
- `T`, `TL`, `TR`, `X` move the position; data written later overwrites; skipped places are blanks; a move at the end of
  the record does not make the record longer.
- `:` stops when no value is left. Text edit descriptors are written until the first data descriptor that has no value.
- A value that does not agree with the descriptor is an error, except for `G`. `EX` is not written (error `Unsupported`).
- End of format with values left: a new record; return to the last group of the first level (with its repeat count), or to
  the start. No data descriptor there: error `NoData`.
- Differences of gfortran from the standard text that the oracle shows: `E`, `D`, `G` with `d = 0` are errors; the G choice
  rounds twice; the 20-digit rule of `RU` and `RD`; `L` accepts numbers.

## Reading (`read_formatted`)

- Each record is a line; the position starts at column 1. `X`, `TR`, `T`, `TL` move it; `/` goes to the next record.
- `PAD='YES'` (default): a field that runs past the end of the record is filled with blanks, so `BZ` turns them into zeros
  and `BN` ignores them. With `PAD='NO'` it is an error (`EndOfInput`).
- Numbers follow the rules of `spec/number.md`. `kP` divides when the field has no exponent. `DC` makes the comma the
  decimal mark. `S`, `SP`, `SS` and rounding modes do nothing on input. `A` without width takes the length of the text kind;
  `Aw` with `w` larger than the kind takes the right part.
- Reversion and `:` as for output. A complex value takes two real descriptors. A field width of 0 is an error.
- Error text: `record R, column C, descriptor D: reason`; `position` is the 0-based column in the record.
