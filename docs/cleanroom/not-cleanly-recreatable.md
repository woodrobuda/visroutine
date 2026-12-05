<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# Tools not cleanly recreatable from public documents

Searched: the KRI web site as archived (toolbox pages, 2.0.2/2.1/2.2 FAQs), the Funet Khoros 1.0 release documents, the Purdue PSE paper, the ESIEE tutorial, and general web search (Dec 4, 2026). Documents inside the 2.0.2DR source tarball were not used (KRI licence).

| Tool | What the public record gives | Why not recreated |
|---|---|---|
| kdbmcat | Nothing beyond the name. | Prints KDBM records; the KDBM file format is not publicly documented. |
| ktbupdb | Nothing beyond the name. | Updates the toolbox configuration database, whose format is not publicly documented. |
| dbcnvrt | Nothing beyond the name. | Converts between Khoros database formats that are not publicly documented. |
| ksync | Nothing beyond the name. | Synchronisation rules are not described anywhere public; an rsync wrapper would be a new tool, not a recreation. |
| uisupdate | D7/D8 migration list: it upgrades a Khoros 1 `.form` file to the Khoros 2 form syntax. | The Khoros 1 form syntax is in the 1992 UNM manuals (Funet), but the Khoros 2 UIS syntax is not publicly documented, so the target format cannot be defined cleanly. |
| kdarwin | D7/D8: front end that turns a Khoros 1 `.prog`/`.pane` pair into a 2.x kroutine object. | Out of scope by instruction; also depends on undocumented 2.x formats. |

Any of these could become INFERRED tools if Roy supplies surviving example files (his own data, not KRI source) that show the formats.
