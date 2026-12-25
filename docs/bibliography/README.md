# Bibliography register

Every public function shows its sources and its method. The register has five parts.

- `works.toml`: one table for each work, named by first author and year (`[brent1973]`). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; and `checked` (where the data were checked and the date, or "no").
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs` (a list of `{work, locator, read, via, role}`) and `note`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also. `kind` is published, textbook, derived, definition, algorithm, constants or same-as (a bulk, `_u`, `_into` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with units, the steps of the code, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the names that were in the gap list at the start. It only gets shorter.

A function is complete when it is `definition` or `derived` with its method section, or has one ref with a locator and `read` direct or via, or is same-as a complete function. A work that nobody read has `read: none` and `locator: "missing"`; its function stays in the gap list.

Commands (from the repository root):

- `python3 -I tools/bibliography.py --check` fails, with the name and what to write, on a missing entry, a complete function in the gap list, a gap name not in `first-gaps.txt`, an unknown name, a ref with no work, a missing `via` or heading, a direct or via ref with no locator, or a generated file that differs.
- `python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the Sources lines of `docs/pages/functions.md` and the count line of the README.

A spec citation of a publication has `work: <key>`; its `read` may not say more than the register.
