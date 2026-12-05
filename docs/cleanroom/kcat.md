<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# kcat (clean-room spec)

Sources: D4 (see CLEANROOM_PROVENANCE.md). Fidelity: rough: purpose from D4, stepping rules INFERRED.
Spec and code were written in the same session from the documents listed only; no Khoros source code was consulted.

## What the documents say (paraphrased)
- D4 (Design toolbox table, Program Utilities > General) lists kcat as a file-sequencing tool used to step through files for display in cantata.

## Behaviour implemented (INFERRED)
- Takes file names or glob patterns, orders matches naturally (frame2 before frame10), removes duplicates, optional `-reverse`.
- Steps through them `-loops` times (0 = forever), optional `-bounce` (forward then back), optional `-delay` seconds.
- Each step prints the current file name; with `-o` it also copies that file to a fixed output path, so a downstream viewer can watch one file.
