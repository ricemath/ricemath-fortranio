# Methods of namelist.rs

## Namelist functions

`parse`, `parse_with`, `select`, `get_*`, `write` and `check` of `Namelist` are definitions of this crate: they apply the
rules of `spec/namelist.md`. The rules for values are those of list-directed input (`spec/list.md`). The behaviour of
gfortran 15.2 is the reference; the data are in `tests/data/namelist.out` (input) and `tests/data/namelist_write.out`
(output), checked by `tests/namelist_oracle.rs`.

- `parse`: a scan from left to right in one pass. A group starts at `&name` or `$name`, and ends at `/`, `&end`,
  `$end` or `$`. Each assignment is a name, `=` and values; the values end at the next name followed by `=`, or at the
  end of the group.
- `get_*`: the last assignment to the same name and subscripts wins. `get_array` applies the assignments in order to a
  column-major vector: with no subscripts from the first element; with only indices from that element on; with a section
  on the elements of the section, the first subscript changing fastest.
- `write`: the form of gfortran writes integers left-justified in 11 characters, reals as `write_list` without the first
  blank, and `n*value` for equal values that follow each other. The plain form writes the raw values.
- `check`: the edit distance (Levenshtein) between the unknown name and each known name; the smallest wins, the first on
  a tie.
