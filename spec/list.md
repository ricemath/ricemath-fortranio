# list: list-directed input and output, and card columns

Reference: gfortran 15.2. The data are in `tests/data/listout.out` (program `tests/oracle/listout.f90`) and
`tests/data/listin.out` (program `tests/oracle/listin.f90`), checked by `tests/list_oracle.rs`.

List-directed output is the choice of each compiler. `write_list` copies gfortran. A comparison with the output of
another compiler needs the number-aware compare tool, not text equality.

## Output (`write_list`)

- Each record starts with one blank. Each item has a blank before it, except a text that follows a text (no blank
  between two texts). The blank of the first item is the blank at the start of the record.
- Integer of 4 bytes: right-justified in 11. Integer of 8 bytes: in 20. Logical: `T` or `F`.
- Real of 8 bytes: 17 significant digits; real of 4 bytes: 9. When `0.1 <= |x| < 10^digits` (after rounding to the digits)
  the F form is written with `digits - e` decimals, right-justified in 20 (8 bytes) or 12 (4 bytes), then 5 or 4 blanks.
  Else the E form `d.ddd` and `E+ddd` (3 exponent digits, 8 bytes) or `E+dd` (2 digits, 4 bytes), right-justified in 25
  or 16. Zero is `0.0000000000000000` (17 digits) with the sign of `-0`. `NaN`, `Infinity`, `-Infinity` are right-justified in
  25 or 16, without trailing blanks.
  Examples: 1.5 (8 bytes) `   1.5000000000000000     `, 0.1 (4 bytes) `  0.100000001    `.
- Complex: `(re,im)` right-justified in 53 (8 bytes) or 35 (4 bytes). Each part has no blanks around it. The F form is
  as above; the E form has one more digit (`9.99899999999999956E-002`); `Inf`, `-Inf`, `NaN`.
- No repeat counts: gfortran never writes `3*1` outside NAMELIST, so this function has no option for them.
- Line length: gfortran does not start a new record when a value does not fit in the line (with `RECL=80` it stops
  with the error `End of record`). `write_list(values, 0)` is the gfortran form. With `line_length > 0` this crate starts a
  new record (with its blank) before an item that would not fit; this is a choice of this crate and is not
  compared with gfortran. The task text asked for 80 columns; gfortran differs, so the default of the examples is 0.

## Input (`read_list`, `read_list_with`)

- Separators: blank, tab, line end, comma (`;` with `decimal_comma`). `/` ends the read; later values stay.
- Null values: `,,`, a leading comma, `r*`. The old value stays and the result is `false` for it.
- `r*c` repeats `c` r times (r from 1 to 1000000000); `0*` is an error. A repeat may go over the wanted number of values.
- The text ends before all values are read: error `EndOfInput`; values already read stay.
- Reals: the free form of `number::parse_real_free`. Integers: sign and digits. Logicals: `T`, `F`, `.TRUE.`, `.FALSE.`.
  Complex: `(re, im)` with blanks allowed. Text: in `'` or `"` with doubled quotes, or without quotes up to a
  separator (a text may contain `;` in point mode). Text over a line end: the line end is dropped and the blanks of the
  lines stay. Text is padded or cut to its length.
- gfortran details that the oracle shows: with decimal point, `1;2;3` as reals sets `1` and then fails; as integers it fails
  at once. With `decimal_comma`, a point is an error, except in a value after a repeat count (`3*1.5` is read, and the
  comma after it is a separator); `1,` is `1`; a lone comma is a null value; `1,,3` fails.

## Card columns (`fixed_columns`)

`fixed_columns(line, widths, tabs)` cuts the line into fields of the given widths in characters; a field after the end
is empty. With `tabs`, tabs go to the next column that is a multiple of 8 plus one before the cut.
