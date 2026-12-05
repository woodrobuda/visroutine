<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# Toolbox utilities (kfindobj, kgrepobj, kdiffobj, kgentbindex)

## Shared toolbox model (D10, D11, D7/D8/D9)
- D10 section 5: a toolbox has a fixed directory layout and a configuration database; a software object groups the files of one program, library or pane.
- D11: object types are kroutine, xvroutine, pane, library and script; an object's files fall into UIS, source, documentation, configuration, info and misc groups.
- FAQ paths (D7/D8/D9) show objects stored as `<toolbox>/objects/<type>/<name>/` with subdirectories such as `src`, and toolbox configuration under `<toolbox>/repos/`.
- `toolbox.py` models exactly this and nothing more. The configuration database (KDBM/CMS records) is not publicly documented and is not read.
