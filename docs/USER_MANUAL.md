<!-- Copyright 2026 Roy Woods -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Track: public (clean-room, from manuals) -->

# visroutine user manual

visroutine is a clean-room set of command-line utilities. The Python package under `src/visroutine` is the reference. The Rust port in `rust/` implements the same tools: `visroutine <tool>` and `vr-<tool>`. It does not read Khoros source code. See `CLEANROOM_PROVENANCE.md`.

Copyright 2026 Roy Woods. Apache License 2.0.

## Install

Python:

```bash
python -m pip install '.[test,images]'
visroutine kmsquish -i map.csv -o out.csv -method rms
```

Rust (toolchain 1.100.1, pinned in `rust-toolchain.toml`):

```bash
cargo build --manifest-path rust/Cargo.toml --release
./rust/target/release/visroutine --help
```

The release binary accepts the same flag names as the Python tools, including single-dash options such as `-method` and `-tb`. `vr-kmsquish` is the same binary invoked under that name (hyphens in the `vr-` name become underscores, so `vr-kgdbm-dump` is `kgdbm_dump`).

GNU gdbm is not linked unless you build with `--features gdbm`. That feature is off by default because gdbm is GPL-3.0. PNG and PGM input is included by default through the Rust `image` crate.

## Roles

### Map and image user

You have a numeric table or a small raster and you want a single column, a colour picture, or a page a printer or a drawing tool can read. Use `kmsquish`, `kautocolor`, and `ipostscr`. You choose the method and the output path. The tools write that file and stop.

### Toolbox maintainer

You keep a directory of software objects (`objects/kroutine`, `objects/library`, and the other documented types). Use `kfindobj`, `kgrepobj`, `kdiffobj`, and `kgentbindex` to list, search, compare, and index those directories. They read the tree you point at. They do not modify it.

### Developer reading C or man pages

`mkproto` prints ANSI prototypes for the functions defined in a C file, including old-style definitions. `kgenman` writes a section-1 man page from a TOML description. `kgenwhatis` builds a whatis index from man pages you already have. `kgeneric` runs a command template you wrote, with `{i1}` `{i2}` `{o1}` `{o2}` filled in, and does not invoke a shell.

### Operator deciding whether to enable the advisor

The advisory layer is off in a normal build. It does not listen, and it does not call a model. Turn it on only after you have chosen a model endpoint. It may suggest a command as text. It does not run that command, and it does not write your files. You approve every action yourself.

## Workflows

### Collapse a map

`kmsquish` reduces each row of a map to one column. `-method` is `ave` (mean), `rms`, or `max`. `-abs` uses magnitudes for `max`.

```bash
visroutine kmsquish -i map.npy -o column.npy -method rms
visroutine kmsquish -i map.csv -o column.csv -method max -abs
```

Input is `.npy` or comma-separated text. Output follows the same choice from the `-o` name.

### Write EPS or a PostScript page

`ipostscr` writes DSC/EPSF 3.0. The default is an EPS file. `-ps` writes a page that includes `showpage`. `-w` and `-h` are inches. `-h` is height, not help; use `--help`. `-x` and `-y` are offsets in inches. `-invert` flips sample values.

```bash
visroutine ipostscr -i image.npy -o image.eps -w 3
visroutine ipostscr -i image.png -o page.ps -ps
```

Gray input is `(height, width)`. Colour input is `(height, width, 3)`. The first row of the array is the top of the picture.

### Print C prototypes

```bash
visroutine mkproto src/widget.c
visroutine mkproto -s src/widget.c
```

`-s` includes `static` functions. Definitions inside comments and strings are not treated as functions. Old-style parameter lists are rewritten as ANSI prototypes.

### Inspect a GDBM, VIFF, or KDBM file

`kgdbm_dump` lists keys in sorted order and, for attribute records, prints the three integers (data type, argument count, values per argument) and a hex prefix of the raw bytes. `-little` selects little-endian integers. `-bytes` sets how many value bytes to show (default 32).

```bash
cargo build --manifest-path rust/Cargo.toml --features gdbm
./rust/target/debug/visroutine kgdbm_dump -i data.gdbm
```

The reader opens a standard GNU gdbm file. KRI-modified headers are not documented. This program does not invent a parser for them. If the file is not standard gdbm, the command stops and says the header was not parsed. A build without the `gdbm` feature refuses to open a file for the same reason.

### Colour a data array

```bash
visroutine kautocolor -i labels.npy -o rgb.npy -method distinct
visroutine kautocolor -i field.npy -o rgb.npy -method grey -levels 16
```

Integer arrays with few distinct values get one colour per value. Other arrays are quantised into `-levels` bins (default 256). Methods are `grey`, `rainbow`, and `distinct`.

### Step through files

```bash
visroutine kcat frame*.viff
visroutine kcat frame*.viff -reverse -o current.viff
visroutine kcat frame*.viff -bounce -loops 2 -delay 0.2
```

Names are ordered so `frame2` comes before `frame10`. `-loops 0` repeats until you stop the process. `-o` copies each step onto that path.

### Run a command template

```bash
visroutine kgeneric -command "sort -o {o1} {i1}" -i1 "in file.txt" -o1 out.txt
```

Placeholders are replaced after the template is split, so a value may contain spaces. Unfilled `{i1}` `{i2}` `{o1}` `{o2}` is an error. The command is not passed to a shell.

### Man pages and a whatis index

Write TOML with `name`, `short_description`, `options`, and any of `description`, `author`, and `see_also`. Then:

```bash
visroutine kgenman -i kthresh.toml -o kthresh.1 -date 2026-12-04
visroutine kgenwhatis man1 -o whatis
```

### Find, search, compare, and index a toolbox

A toolbox has `objects/<type>/<name>/...` for types `kroutine`, `xvroutine`, `pane`, `library`, and `script`.

```bash
visroutine kfindobj -tb mytb -name 'k*' -type kroutine
visroutine kgrepobj thresh -i -tb mytb -subdir src
visroutine kdiffobj obj_a obj_b -diff
visroutine kgentbindex -tb mytb -o index.tsv
```

`-tb` may be repeated for `kfindobj` and `kgrepobj`. `kfindobj` and `kgrepobj` exit 1 when nothing matches. `kdiffobj` exits 1 when the trees differ. `kgrepobj` skips files that are not UTF-8 text.

### Ask which tool to use

This stays off until both of the following are true: the binary was built with `--features ai`, and `VISROUTINE_AI` is `on` (or a config file sets `enabled` and the variable is not `off`).

```bash
export VISROUTINE_AI=on
export VISROUTINE_AI_BASE_URL=http://127.0.0.1:11434/v1
export VISROUTINE_AI_MODEL=llama3.2
export VISROUTINE_AI_HTTP_TOKEN="$(openssl rand -hex 16)"
cargo build --manifest-path rust/Cargo.toml --features ai
```

Then:

```bash
visroutine ai status
visroutine ai find which tool writes encapsulated postscript and which flags set the size
visroutine ai explain eps header.eps
visroutine ai identify ./mytb
visroutine ai identify ./frame.viff
```

`find` answers from the man and whatis text of the tools, including the flags. `explain` describes mkproto prototypes, an EPS or PostScript header, or a GDBM dump listing. `identify` recognises a toolbox directory, a VIFF or KDBM file name, an EPS header, or a `.npy` file, and suggests an inspection command. The suggestion is text. The program does not run it.

`visroutine ai serve` listens on loopback only, and only when AI is enabled and `VISROUTINE_AI_HTTP_TOKEN` is set. The page at `/` is a small chat form. `POST /mcp` and `POST /api/chat` require `Authorization: Bearer`. MCP tools are read-only.

A local OpenAI-compatible server is the expected backend:

| server | typical base URL |
|---|---|
| Ollama | `http://127.0.0.1:11434/v1` |
| llama.cpp | `http://127.0.0.1:8080/v1` |

Loopback HTTP is allowed. Any other host requires `https` and `VISROUTINE_AI_ALLOW_REMOTE=on`. A key, if the server needs one, comes from `VISROUTINE_AI_API_KEY` or `VISROUTINE_AI_API_KEY_FILE`. It is not written into the repository and it is not printed by `Debug`.

### Turn AI off

Any one of these is enough:

- Build without `--features ai`. The `ai` subcommand exits and does not listen.
- Leave `VISROUTINE_AI` unset, or set it to `off`.
- Point `VISROUTINE_AI_CONFIG` at a JSON file with `"enabled": false`. `VISROUTINE_AI=off` wins over the file.

With AI off, the other tools behave as they do without it. No model URL is contacted. Tests of the advisor use a mock backend and do not open a network connection to a model.

## What this manual does not cover

`kdbmcat`, `ktbupdb`, `dbcnvrt`, `ksync`, and `uisupdate` are not included. Their file formats are not publicly documented (`docs/cleanroom/not-cleanly-recreatable.md`). Data-type codes inside a GDBM attribute record are printed as numbers for the same reason.
