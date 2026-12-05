<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# kmsquish (clean-room spec)

Sources: D3, D9 (see CLEANROOM_PROVENANCE.md). Fidelity: close match (behaviour); interface INFERRED.
Spec and code were written in the same session from the documents listed only; no Khoros source code was consulted.

## What the documents say (paraphrased)
- D3 (Datamanip toolbox table, Map Operators row) and D9 (operator list in the 2.0.2 general FAQ) describe kmsquish as an operator that collapses a map to a single column, using a mean, a root-mean-square or a maximum.

## Behaviour implemented
- Input: a map as a 2-D array of entries (rows) by map columns. A 1-D map is treated as one column.
- Output: an entries-by-1 array.
- `-method ave`: arithmetic mean across the columns of each entry. `rms`: square root of the mean of squares. `max`: the largest value.
- INFERRED: whether MAX means largest value or largest magnitude is not stated, so largest value is the default and `-abs` selects magnitude.
- INFERRED: option names (`-i`, `-o`, `-method`) follow the general Khoros command-line habit of single-dash flags; the original flag spellings are not in the public documents.
- INFERRED: file I/O uses `.npy` or CSV rather than Khoros data files (KDF/VIFF readers are out of scope for this package).
