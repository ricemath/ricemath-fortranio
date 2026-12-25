# Methods of the FORMAT modules

## Format parse

Calculates: the tree of a FORMAT text: items (data, control and text descriptors), groups with a repeat count, and the
unlimited group `*( )`.

Steps: if the text starts with `(`, one group is read and nothing may follow the closing `)`; else the text is read as
an item list and a stray `)` is an error. A recursive descent reads items: a repeat count, a descriptor letter or
letters, and its numbers (`w`, `d`, `m`, `e`, `k`, `n`). Blanks are free outside text; letters are not case sensitive.
A comma may be missing next to `/` and `:` and after `kP`. Quoted text takes doubled quotes; `nH` takes `n` bytes.

Valid range and errors: more than 8 nested groups or a number above 100000 is kind `Limit`. Any other fault is kind
`BadFormat` with the byte position and the missing part.

Source: the syntax rules come only from the text of the Fortran standard (read: none, PROVENANCE.md). gfortran was not
used for this parser.

## write_formatted

Calculates: the records that a Fortran `WRITE` with a FORMAT makes for a list of values.

Steps:
1. The values are flattened: a complex value gives two real values.
2. The items are run in order by a state machine that holds the record buffer, the position, the scale factor `k`,
   the sign mode, the rounding mode, the blank mode and a work budget of `MAX_WORK` (20 000 000) characters and items.
   A data item takes the next value and writes it in its field; a control item changes the state or the position.
3. `/` ends a record. When the items end and values are left, the record ends and the run restarts at the last group
   of the first level with its repeat count, or at the start when there is none. If the part to repeat has no data
   descriptor, the call fails with `NoData`.
4. At the end the last record is closed and the records are returned without line ends.

Digits of real numbers come from `digits_fixed` and `digits_exp`, so the digits are exact and ties go to the even
digit. Valid range and errors: `Mismatch` (a value does not agree with its descriptor, `G` excepted), `NoData`,
`BadFormat` (a width that is too small, `d = 0` for `E`, `D`, `EN`, `ES`, `G` of a real), `Unsupported` for `EX`,
`Limit` above the work budget.

Source: the text of 20 000 lines of gfortran 15.2 output (tests/data/fmtwrite.out) was read and the crate is checked
against it. The descriptor meanings and the reversion rule were taken from the text of the Fortran standard (read:
none); that part is not a source of this register.

## write_formatted_to

Same method as `write_formatted`; each record is then written to a `core::fmt::Write` followed by a line feed. A
failure of the writer is reported as kind `Limit`.
