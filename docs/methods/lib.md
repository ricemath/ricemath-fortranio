# Methods of the crate root

## trim

Calculates: the text without its trailing blanks, as Fortran `TRIM` does.

Equation: for a text `s` of `n` bytes, the result is `s[0..k]`, where `k` is the least index so that bytes `k..n` are
all the blank `' '` (0x20). Units: bytes.

Steps: `str::trim_end_matches(' ')` cuts blanks from the end; the result is copied to a `String`. Tabs and other white
space stay.

Range and errors: any text; no error. The work grows with the length of the text.

Source: a definition. No source is needed.
