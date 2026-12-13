<!-- Copyright 2026 Roy Woods -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Track: public (clean-room, from manuals) -->

# Parity report

Python in `src/visroutine` is the reference. Golden outputs were generated from that package by `rust/scripts/gen_goldens.py`. The Python source commit is `b09c5397c30887c3ccc990e74cd9972263e1fd33`. No git tag was created. The `source_commit` row passes when `src/visroutine` is unchanged between that commit and HEAD, including on a pull-request merge ref.

Strings, exit codes, EPS/PostScript bodies, prototypes, man pages, and `.npy` bytes are exact. Floating values use an absolute tolerance of `1e-9`.

| case | status | note |
|---|---|---|
| `source_commit` | match | Python sources unchanged since b09c5397c30887c3ccc990e74cd9972263e1fd33 (src/visroutine) |
| `kmsquish.ave` | match | exact |
| `kmsquish.rms` | match | exact |
| `kmsquish.max` | match | exact |
| `kmsquish.max.abs` | match | exact |
| `kmsquish.csv` | match | exact |
| `kmsquish.median` | match | error contains method must be one of |
| `kmsquish.npy` | match | exact |
| `ipostscr.gray_eps` | match | exact |
| `ipostscr.colour_page` | match | exact |
| `ipostscr.offset` | match | exact |
| `ipostscr.png` | match | exact |
| `mkproto.sample` | match | exact |
| `mkproto.static` | match | exact |
| `mkproto.pointers` | match | exact |
| `kgdbm.dump` | match | exact |
| `kgdbm.little` | match | exact |
| `kautocolor.distinct` | match | exact |
| `kautocolor.grey` | match | exact |
| `kautocolor.rainbow` | match | exact |
| `kcat.order` | match | exact |
| `kcat.bounce` | match | exact |
| `kgeneric.build` | match | exact |
| `kgeneric.quotes` | match | exact |
| `kgeneric.missing` | match | error contains unfilled placeholders |
| `kgenman.page` | match | exact |
| `kgenwhatis.scan` | match | exact |
| `kfindobj.names` | match | exact |
| `kfindobj.miss` | match | exact |
| `kgentbindex.lines` | match | exact |
| `kgrepobj.thresh` | match | exact |
| `kdiffobj.sample` | match | exact |
| `kdiffobj.identical` | match | exact |
| `cli.empty` | match | exact |
| `cli.help` | match | exact |

**Summary:** 35 match, 0 gap, 0 fail, 35 rows.
