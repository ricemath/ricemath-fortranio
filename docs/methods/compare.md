# Methods of compare

## compare_text

Calculates: whether two texts hold the same words and numbers, and how far the numbers are apart.

Equation: a line is cut into tokens. A number token is `[+-]digits[.digits][(E|D|Q)[+-]digits | [+-]digits]` (the
exponent without a letter needs a point in the mantissa), `Inf`, `Infinity`, `NaN`, a run of `*` (no value), or
`r*value` with a whole count `r` from 1 to 4096, which gives `r` tokens. A token must not touch a letter, digit or `_`.
The skeleton of a line is its text with one mark for each token, tabs and blanks joined to one blank, and no blank
next to a mark or at the ends. Two lines match when their skeletons are equal. Two numbers `a`, `b` agree when
`a = b`, or `|a-b| <= abs`, or `|a-b| <= rel * max(|a|,|b|)`, or with printed digits `|a-b| <= u` where `u` is
10^k and k is the larger of the exponents of the last printed places (`exponent - digits after the point`).
NaN agrees with NaN only with the option. Units: those of the numbers.

Steps: the lines that a rule ignores are dropped. When both texts have the same count of lines they are compared
line by line. Else the common first and last lines are taken off, and the lines in between are aligned with the
longest common subsequence of the skeletons (a table of `x*y` cells, at most `work_limit`); lines that are not in
the subsequence are reported as only in A or only in B. Above the limit, the lines are paired in order and the report
has a note. A line pair with different skeletons is one text difference. For a pair of number tokens with the same
text no value is read; else both are read with `parse_real_free` and compared. The tolerance of a pair comes from
the options, then the `after` heading rule, then the `column` rule.

Range and errors: any text; no error and no panic. The work grows with the size of the texts.

Source: a definition, and the longest common subsequence of textbook form. Number forms are those of gfortran output
(tests/data/compare.out).

## compare_arrays

Calculates: the same report for two arrays of `f64` with a shape.

Equation: the element `k` (from 0) has the subscripts `i_j = (k / (d_1 ... d_{j-1})) mod d_j + 1`. The difference in
units in the last place is `|key(a) - key(b)|` where `key` maps the bits of a float to an integer that grows with
the value (negative: bitwise not; positive: sign bit set).

Steps: check that both lengths are the product of the shape; compare each pair with the agreement rule above (without
printed digits); fill the report.

Range and errors: kind `Mismatch` when a length is not the product, `Limit` when the product overflows.

Source: a definition.

## Rules parse

Calculates: the rules of a text file: lines `ignore line P`, `ignore from P to Q`, `column N [abs X] [rel Y]`,
`after P [abs X] [rel Y]`, with `#` for comments. A pattern is text with `*` for any text; a line matches when it
contains the pieces between the `*` in order.

Steps: split at line ends; split each line at its first word; read the arguments. Range and errors: `Mismatch` or
`BadNumber` with the byte position of the bad line.

Source: a definition.

## Report to_text

Calculates: the report as lines of text for people. Steps: the result word, the counts, the largest differences, the
note and the first differences. Source: a definition.

## Report to_json

Calculates: the report as one JSON object, written by hand. Steps: the counts, the largest differences, the note and
the first differences; strings are escaped; a number that is not finite is `null`. Source: a definition.

## Report difference_count

Calculates: `outside + text_differences + only_a + only_b`. Source: a definition.
