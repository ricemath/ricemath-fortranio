# Methods of datcom

## Datcom functions

`DatcomDeck::{parse, write, resolved, check}` and `DatcomOutput::{parse, case_titles, to_csv, to_json}` are definitions of this
crate. They apply the rules of `spec/datcom.md`. The sources are the files in `docs/sources/datcom/`: `namelist.pdf` (the
names and array limits, made into `src/datcom/schema.rs` by `tools/gen_datcom_schema.py`) and the 11 sample inputs and outputs
`ex1.inp` to `ex11.out` of the report AFFDL-TR-79-3032. No other DATCOM reader or port was read, and `datcom.f` is not in the
repository.

- `parse` (deck): one pass over the lines; a group is the text from `$NAME` to the next `$` and is read by the `Datcom` dialect of
  `Namelist::parse_with`; any other card starts with a keyword.
- `write`: a group starts in column 2, each value is written as read, and a line is broken before a token that would pass column 80.
- `resolved`: groups merge by variable name and start index; `SAVE` in a case keeps the groups for the next case.
- `check`: names and limits from namelist.pdf; counts by `(NMACH, MACH)`, `(NALPHA, ALSCHD)`, `(NX, X)` and four more pairs.
- `DatcomOutput::parse`: pages by carriage control `1` or by the title line; a cell goes to the column whose heading is nearest to
  its middle (the printed numbers are not under the heading words but about 2 to 3 bytes to the right of its end, so the middle of
  the text is used, not the end).
