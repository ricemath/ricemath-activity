# Source register

Every public function shows where its method comes from and how it works inside. A gap stays visible until it is closed. Owner decision of 2026-12-25: use only public academic papers, government publications and open source works whose licence fits MIT OR Apache-2.0; do not read or use a paid standard, a draft or a copy of one. A free paper gives the formula, not the right to copy its text, tables or figures. Write "the formula is published in ...".

Files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` tells where the data were checked and the date, or "no". A check of the publication data does not show that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{ work, locator, read, via, role }`; `note`; `starts` (the functions that a derivation starts from); `of` (for same-as).
- `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also. A work that nobody read has `read = "none"` and `locator = "missing"`.
- `kind` is published (a correlation or standard), textbook, derived (this repository derives it), definition (a definition or simple helper), algorithm, constants, or same-as (a bulk, `_u`, `_into` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code really does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is: definition or derived, with its section, and (for derived) every function in `starts` complete; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.

Commands: `python3 -I tools/bibliography.py --check` (in the gate) and `--write` (makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of the rustdoc, the Sources lines of `docs/pages/functions.md` and one README line). The tests are in `tests/bibliography.rs`.
