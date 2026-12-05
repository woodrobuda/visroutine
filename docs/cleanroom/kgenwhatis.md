<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# kgenwhatis (clean-room spec)

Sources: D7 s5, D8 s5, D14 (see CLEANROOM_PROVENANCE.md). Fidelity: close match to the conventional whatis format; Khoros-specific file location INFERRED.
Spec and code were written in the same session from the documents listed only; no Khoros source code was consulted.

## What the documents say (paraphrased)
- D7/D8 section 5 require each Khoros program to ship a completed section-1 man page, read with kman.
- D14 (man(7)) defines the NAME section convention `name[, name...] \- summary`, and the conventional whatis line `name (section) - summary`.

## Behaviour implemented
- Walks the given directories, takes files whose names end in `.<digit>[suffix]`, reads the NAME section, and writes one line per name, sorted case-insensitively, without duplicates.
- INFERRED: the column padding and that the output goes to one file given by `-o`.
