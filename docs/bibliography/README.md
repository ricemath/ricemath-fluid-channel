# Register of sources and methods

This folder holds the record of where each public function gets its method. `python3 -I tools/bibliography.py --check` reads it (the gate runs it); `--write` makes the generated files.

## Files

- `works.toml`: one table for each work, named by first author and year, for example `[brent1973]`. Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; and `checked` = where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`; and `of` for a same-as entry.
- `docs/methods/<module>.md`: one `##` section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code does, the range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt` (this folder): the names at the start; it only gets shorter.
- Generated, never edited by hand: `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the `Sources` lines of `docs/pages/functions.md` and one line of `README.md`.

## Values

- `kind`: published (a correlation or standard), textbook, derived (this repository derives it), definition (a definition or simple helper), algorithm, constants, same-as (a bulk, `_u`, `_into` or typed form; `of` names the plain function; no refs).
- `read`: `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role`: formula, algorithm, constants, range or see-also.
- A work that nobody read has `read = "none"` and `locator = "missing"`. Never write a locator that was not read.

## Complete

A function is complete when it is: a definition or derived, with the definition or a full derivation from stated starting equations in its section (a derived section has a line that starts `Derivation:`); or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived. An incomplete function stays in `docs/missing-citations.txt` with its reason.

## Check

`--check` fails, with the name and what to write, when: a public function has no entry and is not in the gap list; a complete function is in the gap list; a gap name is not in `first-gaps.txt`; a name does not exist in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no locator; a written file differs from what `--write` gives; or a spec citation with `work: <key>` says more than the register. The tests are in `tests/bibliography/`.
