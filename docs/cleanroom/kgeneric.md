<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# kgeneric (clean-room spec)

Sources: D3, D10 (see CLEANROOM_PROVENANCE.md). Fidelity: rough: purpose from D3/D10, template syntax INFERRED.
Spec and code were written in the same session from the documents listed only; no Khoros source code was consulted.

## What the documents say (paraphrased)
- D3 (Datamanip toolbox table, Program Utilities > Command Icons) lists kgeneric as a generic routine interface that acts as glue.
- D10 section 5 says pane objects give an alternative interface to an existing program.

## Behaviour implemented (INFERRED)
- `-command` holds a command template with placeholders `{i1}`, `{i2}`, `{o1}`, `{o2}` filled from the matching options.
- The template is split with POSIX shell rules but run without a shell (no injection through file names). Unfilled placeholders are an error. Exit status is the program's.
