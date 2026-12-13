<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# visroutine

Python re-implementations of a set of Khoros 2.x utilities, written **only from public documentation** (clean-room). No Khoros source code was used, so the code can be released under the Apache License 2.0. See [CLEANROOM_PROVENANCE.md](CLEANROOM_PROVENANCE.md) for every document used and the procedure followed.

Not affiliated with or endorsed by Khoros, Khoral Research, Inc., the University of New Mexico, or Lawrence Berkeley National Laboratory (LBL). See [NOTICE](NOTICE).

## Tools

| Tool | What it does | Fidelity |
|---|---|---|
| kmsquish | Collapses a multi-column map to one column (mean, RMS or max) | close |
| ipostscr | Writes a gray or RGB image as EPS or a PostScript page | close |
| mkproto | Prints ANSI prototypes for C function definitions, including old-style ones | close |
| kgenwhatis | Builds a whatis index from man pages | close |
| kgdbm_dump | Lists the keys and attribute records of a 2.x GDBM data file | partial |
| kautocolor | Colours data with an automatic colour map | rough |
| kcat | Steps through a sequence of files | rough |
| kgeneric | Runs any program from a command template | rough |
| kgenman | Generates a section-1 man page from object metadata (TOML) | rough |
| kfindobj, kgrepobj, kdiffobj, kgentbindex | Find, search, compare and index software objects in a toolbox tree | rough |

"Rough" means the purpose comes from the documents but the details are inferred; each spec in `docs/cleanroom/` marks inferred behaviour as INFERRED. kdbmcat, ktbupdb, dbcnvrt, ksync and uisupdate are not included because their file formats are not publicly documented (see `docs/cleanroom/not-cleanly-recreatable.md`).

## Install and run

```bash
python -m pip install .            # or: pip install '.[test,images]'
visroutine kmsquish -i map.csv -o out.csv -method rms
vr-ipostscr -i image.npy -o image.eps -w 3
vr-mkproto -s legacy.c
```

Each tool is available as `visroutine <tool>` and as `vr-<tool>` (prefixed so it cannot shadow other programs).

## Rust port

The same tools are implemented in `rust/` (library, `visroutine` binary, parity harness, and an advisory AI layer that is off unless you enable it). Python remains the reference. See `docs/USER_MANUAL.md`, `docs/DEVELOPER_SPEC.md`, and `docs/PARITY_REPORT.md`. Build with Rust 1.100.1:

```bash
cargo test --manifest-path rust/Cargo.toml --workspace
cargo run --manifest-path rust/Cargo.toml -p parity
```

The optional `gdbm` feature links the system GNU gdbm library and is off by default.

## Tests

```bash
pip install '.[test]'
pytest
```

`tests/test_cleanroom_guard.py` enforces the clean-room rules: every file must carry the `Track: public (clean-room, from manuals)` header, and nothing may refer to the separate source-derived work.

## Contributing

Contributions must follow the same clean-room rule: do not read or copy Khoros source code or files from the Khoros distributions. Cite the public document a change is based on in the module header and in the tool's spec.

## Dependencies

Runtime: [numpy](https://pypi.org/project/numpy/) (BSD-3-Clause and other OSI terms listed in NOTICE). Optional: [Pillow](https://pypi.org/project/Pillow/) (MIT-CMU) for non-`.npy` image input, and GNU gdbm (GPL-3.0) via Python's `dbm.gnu` for the `kgdbm_dump` command. Tests use [pytest](https://pypi.org/project/pytest/) (MIT).

## License

Apache License 2.0. Copyright 2026 Roy Woods.
