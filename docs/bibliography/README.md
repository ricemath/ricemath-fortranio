# Bibliography register

The register shows, for each public function, where its method comes from and how the function works inside.
`tools/bibliography.py --check` runs in `tools/gate.sh`. `--write` makes the generated files; never edit them by hand:
`works.bib`, `docs/pages/bibliography.md`, the `# References` part of each function's rustdoc, the `Sources` lines of
`docs/pages/functions.md` and the `Sources:` line of `README.md`.

## Files

- `works.toml`: one table for each work, `[key]` (first author and year; a data set has a descriptive key). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` is where and when the data
  were checked, or `"no"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. `["Type::*"]` covers the
  functions of a type that have no entry of their own. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`),
  `refs` (a list of `{work, locator, read, via, role}`), `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  - `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published, textbook, derived, definition, algorithm, constants or same-as. A same-as entry has `of`, the
    plain function, and no refs.
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with
  symbols and units, the steps that the code does, the valid range and the errors, and the derivation or the source.
  The anchor is the heading in lower case, with spaces as `-` and other signs removed.
- `docs/missing-citations.txt`: `name<TAB>reason`, a line for each function that is not complete.
- `first-gaps.txt`: the names that were gaps at the start. It only gets shorter.

A function is complete when it is: `definition` or `derived`, with a section that has the definition or the full
derivation; or another kind with a ref that has a locator and `read` direct or via; or same-as a complete function.
Fitted coefficients cannot be derived. A work that nobody read has `read = "none"` and `locator = "missing"`.

A new public function comes with its entry and its method section in the same change.
