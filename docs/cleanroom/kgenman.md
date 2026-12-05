<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# kgenman (clean-room spec)

Sources: D7 s5, D8 s5, D10 s5, D11, D14 (see CLEANROOM_PROVENANCE.md). Fidelity: rough: fields from D11, layout INFERRED.
Spec and code were written in the same session from the documents listed only; no Khoros source code was consulted.

## What the documents say (paraphrased)
- D7/D8 section 5: every program needs a section-1 man page.
- D10 section 5: documentation is generated automatically from an object's interface specification.
- D11 (ESIEE tutorial, object creation): the object's name, binary name, author, category, subcategory and short description are entered when an object is created, and the short description is used for the man page.

## Behaviour implemented (INFERRED layout)
- Input: a TOML file with `name`, `binary`, `short_description`, `description`, `toolbox`, `category`, `subcategory`, `author`, `see_also`, and `options` (each with `flag`, `arg`, `required`, `help`).
- Output: a man(7) page with TH, NAME, SYNOPSIS, DESCRIPTION, OPTIONS, CATEGORY, SUBCATEGORY, AUTHOR, SEE ALSO. Text is escaped so a leading dot cannot become a roff request.
- Reading UIS files directly is out of scope (UIS syntax is not publicly documented).
