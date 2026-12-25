# compare: rules

The module `compare` compares two outputs by their numbers. This page is the rule set; the code follows it.

## Tokens of a line
A line is cut into numbers and other text.
- Number: optional sign, digits with an optional point (`1.`, `.5`, `1.5`), then an optional exponent: a letter `E`, `D` or `Q` (any case) with a signed or unsigned integer, or, when the mantissa has a point, a sign and an integer with no letter (`1.5-3` is 0.0015).
- `Inf`, `Infinity`, `NaN` with an optional sign, in any case.
- A run of `*`: "no value" (a field that was too narrow). It agrees only with another run of `*`, whatever its length.
- `r*value`: `r` is a whole number from 1 to 4096; it counts as `r` values. A count outside this range is text.
- A token must not touch a letter, a digit or `_`. So `x1` and `1abc` are text.

## Text
The text between the numbers must be equal after blanks are joined: a run of blanks and tabs is one blank, and no blank is
kept at the ends of the line or next to a number. With the option `exact_blanks` the text is compared as it is. Two lines
with equal text and a different count of numbers are a text difference.

## Agreement of two numbers
`a` and `b` agree when one of these holds:
1. `a == b` (so `-0` agrees with `0`, and `Inf` with `Inf` of the same sign);
2. `|a - b| <= abs_tol`;
3. `|a - b| <= rel_tol * max(|a|, |b|)`;
4. with `printed_digits`: `|a - b| <= u`, where `u` is the unit of the last printed place of the shorter number
   (the larger one of the two units). `0.33` and `0.3333` agree; `1.5E+03` has the unit 100.
NaN agrees with NaN only with `nan_equal`. A NaN or an infinity never agrees with a finite number.
The report counts a pair as equal bits when the bits are the same, as within tolerance when they agree with other bits,
and as outside otherwise. The largest absolute and relative differences are taken over the finite pairs.

## Lines that one file has alone
Lines that a rule ignores are first dropped (line numbers stay those of the file). If both files have the same count
of lines, they are compared line by line. Else the common first and last lines are taken off and the lines in between
are aligned with a longest common subsequence. Two lines match when their text parts and their count of numbers are
equal (the numbers may differ). The unmatched lines are reported as only in A or only in B. The table has
`work_limit` cells (default 4 000 000); above it the lines are compared in order and the report has a note.

## Rules file
One rule on a line. Blank lines and lines that start with `#` are skipped. A pattern is plain text where `*` means any
text; a line matches when it contains the pieces of the pattern in order. There is no other special sign.
```
ignore line Date:*                 # lines that contain the pattern
ignore from Run started to Run ended   # the lines between two marks, both included
column 3 abs 1e-6 rel 1e-4         # the third number of each line
after Table 2 abs 1e-3             # the lines after a heading, up to the next heading of an `after` rule
```
`abs` and `rel` are optional; a missing one keeps the value of the options. A `column` rule goes before an `after` rule,
and an `after` rule before the options. A bad rule is an error with the position of its line.

## Arrays
`compare_arrays(a, b, shape, options)` pairs the elements in order. The subscripts are from 1 and the first one runs
fastest (column-major). Differences are also given in units in the last place of the type (`f64` or `f32`).
`printed_digits` and the rules do not apply.

## Command
`fortranio-compare old.txt new.txt [--abs X] [--rel X] [--rules FILE] [--json] [--printed-digits] [--nan-equal]
[--exact-blanks]`. Result 0: equal; 1: different; 2: error (usage, a file that cannot be read, a bad rule).
The text of a file that is not UTF-8 is read with replacement signs.

## Differences from gfortran
None found. The forms of one value that gfortran writes (list-directed, ES, D, E, F) are compared in
tests/compare_oracle.rs; the program is tests/oracle/compare.f90.
