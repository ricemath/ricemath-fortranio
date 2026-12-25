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
