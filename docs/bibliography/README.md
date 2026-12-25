# Bibliography register

Every public function shows its sources and its method. The files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when
  they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`.
  `checked` says where the data were checked and the date, or `"no"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`;
  `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` =
  `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
  `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is
  formula, algorithm, constants, range or see-also. `kind` is published, textbook, derived,
  definition, algorithm, constants or same-as (a bulk, `_u`, `_into` or typed form; `of` is the
  plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates,
  the equation, the steps the code does, the valid range and errors, and the derivation or source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt`: the names at the start; it only gets shorter.

A function is complete when it is: definition or derived, with the definition or a full derivation
in its section; or another kind with one ref that has a locator and `read` direct or via; or
same-as a complete function. A work that nobody read has `read: none` and `locator: "missing"`.
Sources follow the owner decision of 2026-12-25 in `AGENTS.md` (no paid standard).

`python3 -I tools/bibliography.py --check` runs in the gate. `--write` makes `works.bib`,
`docs/pages/bibliography.md`, the `# References` part of each rustdoc and the counts line of
`README.md`; never edit those by hand. Functions of later parts have the reason `next part`.
