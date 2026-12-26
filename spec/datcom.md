# DATCOM input and output (spec)

Feature `datcom`. Sources: `docs/sources/datcom/namelist.pdf` and the 11 samples `ex1` to `ex11` (report AFFDL-TR-79-3032, mark
`Approved for public release; distribution unlimited`). No other reader or port was read.

## Input

1. A deck is a list of cases. `NEXT CASE` ends a case. Text after the last `NEXT CASE` is a last case.
2. A group starts at `$NAME` and ends at the next `$`. It is read by the `Datcom` dialect of `src/namelist.rs`. A group can start on the
   line where another ends. A line in column 1 inside a group is part of it.
3. A card that is not in a group starts with a keyword: `CASEID` (the rest of the line is the title), `SAVE`, `DIM`, `DERIV`, `DUMP`,
   `BUILD`, `PLOT`, `NEXT CASE`, `TRIM`, `PART`, `DAMP`. A card that starts with `NACA` (`NACA-W-4-2412`, `NACA-W-S-3-30.0-2.5-20.0`) is a
   NACA card and is kept whole. Another keyword is an error with the line number.
4. Names are upper case. Numbers and logicals are kept as the words of the text, so write and parse again give an equal deck. The card
   numbers are not part of the comparison.
5. `SAVE` in a case keeps the groups for the next case. A variable that is given again replaces the old one (same name and start index).
   Without `SAVE` the next case starts with nothing.
6. `write`: control cards start in column 1; a group starts in column 2 (` $NAME`); a line is at most 80 columns; continuation lines start
   with 7 blanks; the last value is followed by `$`.

## Check (`DatcomDeck::check`)

Each message starts with `card N:` (N is the line where the name is). The checks: unknown group; unknown name in a group of namelist.pdf;
a scalar with a subscript or more than one value; an array with more elements than the limit (from its start index); a count that does
not agree with its array (`NMACH`/`MACH`, `NALPHA`/`ALSCHD`, `NX`/`X`, `NALT`/`ALT`, `NGH`/`GRDHT`, `HNDLTA`/`HDELTA`, `NT`/`TIME`; `NMACH` can
agree with `VINF` instead); a case with no `$FLTCON` or no `$SYNTHS` after `SAVE` is applied; a value that is not a number or a logical;
a whole number written without a point for `NMACH`, `NALPHA`, `NX`, `NALT`, `NDELTA`, `NGH`, `HNDLTA`, `NT`, `NENGSJ`, `NENGSP`, `NOPBPE`.
namelist.pdf does not list `WGPLNF`, `WGSCHR`, `HTPLNF`, `HTSCHR`, `VTPLNF`, `VTSCHR`: they are known groups and their names are not checked.
`EXPR01`, `EXPR02`, ... have the names of `EXPR`.

## Output

1. Column 1 is carriage control: a line with `1` starts a page; a line with the title `AUTOMATED STABILITY AND CONTROL METHODS` starts
   a page too (the hypersonic pages have no `1`). The carriage control is removed.
2. A page with the title line is a page of results: the three lines below it are the kind, the configuration and the case title
   (two lines: kind and title). A page with no such title goes to the list of unknown pages with its first and last line (the echo of
   the cards, the error check, the `BD(`, `IOM(`, `A(` dumps, `END OF JOB`).
3. Flight condition: the line `0 0.600 ... ` below the units line. Its 11 cells are Mach number, altitude, velocity, pressure,
   temperature, Reynolds number, reference area, longitudinal and lateral reference length, moment center horizontal and vertical. A
   cell goes to the heading whose middle is nearest. The units are the 10 words of the units line. The hypersonic pages have
   `MACH NUMBER=`, `REYNOLDS NO./FT=`, `REF. AREA (FT2)=` and `LONG. REF. LENGTH(FT)=`.
4. Table: a line with `0` in column 1 and two or more headings that are separated by two blanks or more and are not numbers; the
   rows are the following lines that have only numbers, `NDM`, `NA` or asterisks. A cell goes to the heading whose middle is
   nearest to the middle of its text. Two cells in one column make the page unknown. The hypersonic tables have a caption line,
   `DELTA= v v v`, `alpha`, and rows of fields of 9 bytes (the numbers can touch: `0.00E+00-2.40E-02`).
5. Cells: `Num(f64)`; `NDM` is `Ndm` (no method); `NA` is `Na`; asterisks are `Stars`; nothing is `Blank`. **Decision:** in a derivative
   column (`CLA`, `CMA`, `CYB`, `CNB`, `CLB`, `CLQ` and the like) a blank cell below a printed cell is `Same` (the derivative is for the
   whole range and printed once, as `CYB` in ex4); everywhere else, and in the first row, a blank is `Blank` (no value). No blank is read as 0.
6. Rows with a label (`0 TIME (SEC)   1.0   2.0 ...`) are `Series`.
7. No input makes a function panic; `parse` fails only for more than 2 million lines. The random test has a fixed seed.
