# namelist: NAMELIST groups

Reference: gfortran 15.2. The data are in `tests/data/namelist.out` (program `tests/oracle/namelist.f90`, input) and
`tests/data/namelist_write.out` (program `tests/oracle/namelist_write.f90`, output), checked by
`tests/namelist_oracle.rs`.

## Groups

- A group starts with `&name` (or `$name`) and ends with `/`, `&end`, `$end` or `$`. Names have no case; the parser keeps
  them in lower case. Text outside the groups is ignored. Groups with the same name stay in order.
- `! text` runs to the end of the line, in a group.
- Dialect `Datcom`: a line that starts in column 1 with a character other than `$` is skipped outside a group
  (title card). A group starts at `$NAME` (column 2 on a card, or after the `$` that ended a group on the same line)
  and ends at `$`. `$` in a value ends the value.

## Names and values

- Left side: `a`, `a(3)`, `a(1:3)`, `a(2:8:2)`, `a(:,2)`, `s%x`, `s(2)%y`. At most 7 subscripts and 16 components.
- Values: as in list-directed input (`spec/list.md`): separators are blanks, line ends and commas; two commas with nothing
  between them, or a leading comma, give a null value; `n*value` repeats (n from 1 to 1e9); `n*` is `n` null values;
  text in `'` or `"` quotes with the quote doubled; `T`, `.true.`, `f`; `(re,im)`.
- The parser keeps raw values with line and column; the type comes from the call (`get_real`, `get_int`, `get_logical`,
  `get_text`, `get_complex`, `get_array`).
- A later assignment goes over an earlier one, also across groups. A null value leaves the earlier value.
- `get_array`: column-major; the caller gives the lower bounds (default 1). An index out of the bounds, a section with
  step 0, too many values or a wrong number of subscripts is an error. gfortran stops with an error in the same cases
  (seen: `a(0)=1`, six values for five elements).
- A name that is not known to gfortran is an error there; here it is a finding of `check` (kind `UnknownName`).
- Seen with gfortran 15.2: `s%x=4` for an array `s` does not change `s(2)%x` in this program (the oracle reads
  `s(2)%x`); this crate treats `s%x` and `s(2)%x` as two different names.

## Output

- gfortran form: `&G`, one line for each assignment ` NAME=value,value,`, ` /`. Names in upper case. Integer: left-justified
  in 11. Real of 8 bytes: as `write_list` without its first blank, so ` X=  1.5000000000000000     ,`. Logical `T`/`F`.
  Text in `"` quotes (a `"` is doubled), complex `(re,im)`. Equal values that follow each other are written ` n*value`
  (a blank, the count, `*`; for a real the digits are then left-justified in 25). Long lines are not broken.
- The type of a value in this form comes from its text: digits only is an integer; `T`, `F`, `.true.`, `.false.` a logical;
  other numbers are reals of 8 bytes.
- Plain form: `&name`, `  name = v1, 2*v2`, `/`; the values stay as read; a null value is `1*` (or `n*`). It reads back
  to the same values.

## Check

A schema is a list of names (without subscripts; a component is `s%x`) with type, shape, limits and unit. The findings are in
the order of the text, each with offset, line and column: unknown name (with the nearest known name by edit distance),
wrong type, too many values (or a bad subscript), value outside of the limits.
