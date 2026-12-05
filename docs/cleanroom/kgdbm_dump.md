<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# kgdbm_dump (clean-room spec)

Sources: D2, D7 s7.2, D8 s8.2, D13 (see CLEANROOM_PROVENANCE.md). Fidelity: partial: record/key decoding from D7; container read via the system gdbm library.
Spec and code were written in the same session from the documents listed only; no Khoros source code was consulted.

## What the documents say (paraphrased)
- D2 (Dataserv toolbox table) lists kgdbm_dump as a utility that prints out a GDBM-format data file.
- D7 section 7.2 explains that the 2.0 VIFF (later renamed GDBM, D8 section 8.2) is a gdbm keyword database. Keys have the form `segment:attribute:`; segment data uses an empty attribute (`value::`), global attributes an empty segment (`:date:`). An attribute value holds an integer data type, an integer argument count, an integer count of values per argument, then the raw data.
- D7 also says KRI changed the gdbm header to record the writing machine's architecture and does not document the change.

## Behaviour implemented
- Lists every key in sorted order, classifies it (segment data, attribute, global attribute, other) and, for attributes, decodes the three integers and shows the raw data in hex (first `-bytes` bytes).
- Integers are big-endian by default; `-little` switches. INFERRED: the byte order is not documented.
- The file is opened with Python's `dbm.gnu` (D13). Files with KRI's modified header may not open; that is the documented gap and why this tool is partial.
- Data-type codes are printed as numbers because their meanings are not publicly documented.
