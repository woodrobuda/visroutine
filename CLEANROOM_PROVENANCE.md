<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# Clean-room provenance

## Procedure
1. **Sources allowed:** publicly published descriptions of Khoros 2.x behaviour (KRI web pages and FAQs as archived by the Internet Archive, a published paper, a public university tutorial) and public standards (PostScript, ISO C, man(7)). Every document is listed below with its terms.
2. **Sources excluded:** all Khoros source code (C, headers, Imakefiles, UIS/pane files) and every document shipped inside the Khoros 2.0.2DR tarball, which falls under the KRI Free Access License (derivative works belong to KRI). Pane files and headers that KRI posted on its web site were also excluded, because they are parts of the licensed software rather than documentation. The private, source-derived port maintained elsewhere was not opened, searched or compared, and no expected test values were taken from it.
3. **No copying of expression:** documents were read for facts (what a tool does, file-key layouts, operator names). All specs, help text and comments are paraphrased. Only identifiers (tool names, option names, key syntax such as `segment:attribute:`) are reused.
4. **Specs:** each tool has a spec in `docs/cleanroom/<tool>.md` citing the documents used. Anything the documents do not state is marked INFERRED. Tools whose formats are not publicly documented are listed in `docs/cleanroom/not-cleanly-recreatable.md` and were not implemented.
5. **Tagging and checks:** every file carries the header `Track: public (clean-room, from manuals)` and each module lists its sources. `tests/test_cleanroom_guard.py` fails the build if a file lacks the tag or refers to the private track's paths.
6. **Tests** use small synthetic inputs written from the specs.
7. **Earlier private notes:** the only prior project note consulted was the docs-only planning section of a private estimate written before any source was obtained (tool list, purpose guesses, licence terms). Its later addenda were not read.

Work done Dec 4, 2026 (America/Chicago) by an AI assistant for Roy Woods.

## Documents used
All accessed Dec 4, 2026. "Terms" records what the document itself says; where nothing is stated, default copyright (all rights reserved) is assumed and the document is used only as a factual reference, never copied.

| Id | Document | URL | Terms |
|---|---|---|---|
| D1 | KRI, "The Bootstrap Toolbox" (operator table) | https://web.archive.org/web/20010210184703/http://www.khoral.com/khoros/khoros2/toolboxes/bootstrap.html | Footer: Copyright 1995-1998 Khoral Research Inc., All Rights Reserved. Facts only. |
| D2 | KRI, Dataserv toolbox page | https://web.archive.org/web/20010116000600/http://www.khoral.com/khoros/khoros2/toolboxes/dataserv.html | KRI copyright, all rights reserved. Facts only. |
| D3 | KRI, Datamanip toolbox page | https://web.archive.org/web/20010210185202/http://www.khoral.com/khoros/khoros2/toolboxes/datamanip.html | Same as D2. |
| D4 | KRI, Design toolbox page | https://web.archive.org/web/20010210185621/http://www.khoral.com/khoros/khoros2/toolboxes/design.html | Same as D2. |
| D5 | KRI, Envision toolbox page | https://web.archive.org/web/20010210190113/http://www.khoral.com/khoros/khoros2/toolboxes/envision.html | Same as D2. |
| D6 | KRI, Image toolbox page | https://web.archive.org/web/20010210190841/http://www.khoral.com/khoros/khoros2/toolboxes/image.html | Same as D2. |
| D7 | KRI, Khoros 2.0.2 Software Development FAQ (sections 1, 5, 7.2) | https://web.archive.org/web/20010715075715/http://www.khoral.com/support/faqs/K2.0.2/k2-swdevel-FAQ.html | No licence stated; KRI-maintained FAQ. Facts only. |
| D8 | KRI, Khoros 2.2 Software Development FAQ (sections 1, 5, 8.2) | https://web.archive.org/web/20010715082720/http://www.khoral.com/support/faqs/K2.2/k2_swdevel_FAQ.html | Same as D7. |
| D9 | KRI, Khoros 2.0.2 General FAQ (format list, operator list) | https://web.archive.org/web/20010715075151/http://www.khoral.com/support/faqs/K2.0.2/k2-general-FAQ.html | Same as D7. |
| D10 | D. Argiro, S. Kubica, M. Young, J. Worley, S. Jorgensen (Khoral Research), "Khoros: A Problem Solving Environment for Scientific Computing and Visualization" (version of March 17, 1998), section 5 | https://www.cs.purdue.edu/homes/enh/PSEbook/PARTII/papersii/khoros.pdf | Published paper; author/KRI copyright. Facts only. |
| D11 | E. Llorens (ESIEE), "Simple Programming with Khoros: A Tutorial", sections 1.1-1.3 | https://perso.esiee.fr/~llorense/Labo5201/Khoros/html/chap1.2.html (and chap1.1, chap1.3) | No licence stated. Facts only. |
| D12 | Adobe, PostScript Language Reference, 3rd edition (image, colorimage, DSC 3.0, EPSF 3.0) | https://www.adobe.com/jp/print/postscript/pdfs/PLRM.pdf | Adobe copyright; a published language specification for anyone writing PostScript producers. Facts only. |
| D13 | Python documentation, `dbm.gnu` module | https://docs.python.org/3/library/dbm.html | PSF documentation licence. API use only. |
| D14 | Linux man-pages, man(7) (NAME section, whatis line) | https://man7.org/linux/man-pages/man7/man.7.html | Linux man-pages licence. Facts only. |
| D15 | ISO/IEC 9899 (C), function definitions (prototype and identifier-list forms) | https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1256.pdf | ISO standard draft. Facts only. |

Note on D12, D14 and D15: these are public standards. Their URLs were confirmed reachable on Dec 4, 2026; the specific facts used (PostScript image operators and EPS header comments, the man NAME-section and whatis conventions, C definition syntax) are long-standing public knowledge and were applied from those standards, not from any Khoros material.

## Per-tool provenance
| Tool | Module | Documents | Status | Fidelity |
|---|---|---|---|---|
| kmsquish | kmsquish.py | D3, D9 | done | close (behaviour); flags INFERRED |
| ipostscr | ipostscr.py | D6, D9, D12 | done | close (output per D12); layout INFERRED |
| mkproto | mkproto.py | D7, D8, D15 | done | close for the documented task |
| kgenwhatis | kgenwhatis.py | D7, D8, D14 | done | close to the conventional format |
| kgdbm_dump | kgdbm_dump.py | D2, D7, D8, D13 | partial | key/record decoding per D7; KRI header changes undocumented |
| kautocolor | kautocolor.py | D5 | done (rough) | purpose only; method INFERRED |
| kcat | kcat.py | D4 | done (rough) | purpose only; INFERRED |
| kgeneric | kgeneric.py | D3, D10 | done (rough) | purpose only; INFERRED |
| kgenman | kgenman.py | D7, D8, D10, D11, D14 | done (rough) | fields from D11; layout INFERRED |
| kfindobj | kfindobj.py, toolbox.py | D7-D11 | done (rough) | INFERRED |
| kgrepobj | kgrepobj.py, toolbox.py | D7-D11 | done (rough) | INFERRED |
| kdiffobj | kdiffobj.py | D10, D11 | done (rough) | INFERRED |
| kgentbindex | kgentbindex.py, toolbox.py | D1-D11 | done (rough) | new index format; INFERRED |
| kdbmcat, ktbupdb, dbcnvrt, ksync, uisupdate | none | see docs/cleanroom/not-cleanly-recreatable.md | not cleanly recreatable | none |
| kdarwin | none | D7, D8 | skipped by instruction | none |
