# Bibliography register

Every public function shows where its method comes from and how it works inside. A gap stays visible
until it is closed. Only works allowed by rule 1 of `AGENTS.md` may be cited.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` (where the data were checked and
  the date, or "no").
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the
  functions of a type that have no entry of their own. Keys: `kind`; `method` =
  `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
  `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula,
  algorithm, constants, range or see-also. `kind` is published, textbook, derived, definition, algorithm,
  constants or same-as (`of` = the plain function, no refs).
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the equation,
  the steps that the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is `definition` or `derived` with a method section that gives the definition or a
full derivation from stated starting equations; or another kind with one ref that has a locator and `read` direct
or via; or same-as a complete function. A fitted coefficient cannot be derived. A work that nobody read has
`read: none` and `locator: "missing"`. A function whose only named source is a paid standard stays in the gap
list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25".

## Commands

- `python3 -I tools/bibliography.py --check` fails with the name and what to write. The gate runs it.
- `python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References`
  part of each rustdoc, the "Sources" line of each function in `docs/pages/functions.md` and the Sources line of
  `README.md`. Do not edit these by hand.
