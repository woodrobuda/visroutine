<!-- Copyright 2026 Roy Woods -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Track: public (clean-room, from manuals) -->

# Developer specification

The Python package in `src/visroutine` is the reference and is left in place. The Rust port translates that package. It does not reverse-engineer a vendor runtime. Copyright 2026 Roy Woods.

## Layout

| path | role |
|---|---|
| `src/visroutine/` | Python reference, unchanged in behaviour |
| `rust/` | Cargo workspace |
| `rust/crates/visroutine` | library: the fourteen tools |
| `rust/crates/visroutine-cli` | binary `visroutine` |
| `rust/crates/ai_access` | shared read-only AI layer, adapted from the same owner's Apache-2.0 riaguard port |
| `rust/crates/visroutine-ai` | visroutine adapter: tool finder, output explainer, format identifier |
| `rust/crates/parity` | compares the library and CLI to `rust/goldens/expected.json` and writes `docs/PARITY_REPORT.md` |
| `rust/scripts/gen_goldens.py` | regenerates those goldens from Python |
| `docs/cleanroom/` | existing per-tool specs the port follows |

`ndarray` holds map rows for `kmsquish` and colour-map columns for `kautocolor`. `image` decodes PNG and PNM when the `images` feature is on (the default). `nom` parses C declarators inside `mkproto`. The EPS writer is hand-written and follows the Python DSC/EPSF 3.0 layout.

## CLI

`visroutine <tool>` dispatches to the same names as `visroutine.TOOLS`. Invoking the binary as `vr-<tool>` inserts that tool name (`vr-kgdbm-dump` becomes `kgdbm_dump`).

Python's single-dash long options (`-method`, `-tb`, `-loops`, `-command`, and the rest of that set) are rewritten to clap long options before parsing. Single-letter options stay single-letter, so `ipostscr -h` is height and `--help` is help. Exit code 2 is a usage error, matching argparse. Exit code 1 is a library or I/O error, or an empty `kfindobj` / `kgrepobj` / differing `kdiffobj` result.

Flag names are listed once in `catalog.rs` and again in the clap builders. `catalog.rs` is what the advisor searches, after `kgenman` and `kgenwhatis` turn it into man and whatis text.

## Numeric and file formats

`kmsquish` reductions match NumPy: mean, root-mean-square, and max, with NaN propagating. CSV output uses NumPy's `%.18e` with a comma delimiter. `.npy` read and write follow the version-1.0 header (sorted keys, growth padding, 64-byte alignment) so a file written by one side loads in the other.

`ipostscr` scales non-`uint8` samples with the same min/max rule and half-even rounding, wraps hex at 72 characters, and emits the EPS or page prologue from the Python module, including `image` / `colorimage` and `%%EOF`.

`mkproto` strips comments, strings, and preprocessor lines the way the Python scanner does, then uses `nom` for the declarator at the end of a K&R declaration. Prototype text, including `char * *argv`, is part of the goldens.

`kgdbm_dump` formatting (`parse_key`, `decode_attribute`, sorted keys) does not need gdbm. Opening a file does. The `gdbm` feature compiles `src/gdbm_shim.c`, which calls `gdbm_open` / `gdbm_fetch` / `gdbm_firstkey` and nothing else. A failed open returns an error that says KRI-modified headers are not documented and are not parsed. There is no fallback reader.

`kdiffobj` unified diffs follow CPython `difflib.SequenceMatcher` (autojunk when the second sequence has at least 200 lines) and `unified_diff` with three lines of context.

## AI layer

`ai_access` is the shared piece: OpenAI-compatible chat completions, a mock backend, newline-delimited MCP (`initialize`, `tools/list`, `tools/call`, `ping`), and a loopback HTTP server with a one-page chat UI. Mutating tools are rejected at registration.

`visroutine-ai` registers three read-only tools:

1. `find_tool` — scores the question against each tool's generated man page and whatis line and returns flags plus a suggested command string.
2. `explain_output` — `mkproto` runs the real prototype scanner on pasted text; `eps` reads DSC header lines; `gdbm` explains a text dump. Binary KRI headers are not decoded.
3. `identify_input` — a toolbox directory (an `objects/` tree), a `.viff` / `.kdbm` / `.gdbm` name, an EPS magic, or a `.npy` magic. VIFF and KDBM suggestions point at `kgdbm_dump` and state that modified headers are not parsed. The identifier does not read those records.

Every proposal has `requires_human_approval: true` and `applied: false`. `run_chat` is called with no audit file unless `VISROUTINE_AI_AUDIT` is set. The default path writes nothing.

Switches, any of which disables the layer:

| switch | effect |
|---|---|
| cargo feature `ai` absent | the CLI has no server and does not link the adapter |
| `VISROUTINE_AI` unset or `off` | `AiConfig::from_env` returns disabled |
| config JSON `"enabled": false` | disabled; `VISROUTINE_AI=off` overrides a file that says enabled |

`AiConfig` does not print the API key. Loopback model URLs may be `http`. Any other host needs `https` and `VISROUTINE_AI_ALLOW_REMOTE`. The HTTP bind must be loopback. Tests use `MockBackend` and do not open a socket to a model. The HTTP unit test binds `127.0.0.1:0` only to check the bearer token.

## Parity

`rust/scripts/gen_goldens.py` imports the Python package and writes `rust/goldens/expected.json`. The file records `git log -1 --format=%H -- src/visroutine` at generation time. `cargo run -p parity --manifest-path rust/Cargo.toml` reruns those cases in Rust, writes `docs/PARITY_REPORT.md`, and exits 1 on a fail. The `source_commit` row runs `git diff --quiet <recorded> HEAD -- src/visroutine` and fails only when that tree differs. A pull-request head or merge ref may have a different SHA. `--check` on the generator fails if the committed goldens drift from the current Python. CI checks out with `fetch-depth: 0` so the recorded commit is present.

Regenerate only when the Python reference changes, and put the new SHA in the report by rerunning the generator. Do not create a git tag for this.

## Known deviations

- Clap's own help lines show `--method`. The parser accepts the Python spelling `-method` as well.
- Raster decoding is the `image` crate (PNG and PNM), not Pillow. A default Rust build can read those files without an extra install. Palette images are not in the goldens.
- `kgrepobj` patterns use the Rust `regex` crate. The goldens use the same literal and case-insensitive patterns as the Python tests.
- `kcat -loops 0` repeats until interrupted, as in Python. An empty match returns immediately instead of spinning.
- Usage text for a bad flag is clap's, not argparse's. The exit code is still 2. The top-level `visroutine` and `visroutine --help` lines match Python exactly.
- The advisor is new. It is not part of the Python package, so it is not a parity row. Its tests are cargo tests.

## Build

```bash
pip install '.[test,images]'
pytest -q
python rust/scripts/gen_goldens.py --check
cargo test --manifest-path rust/Cargo.toml --workspace
cargo test --manifest-path rust/Cargo.toml -p visroutine --features gdbm
cargo test --manifest-path rust/Cargo.toml -p visroutine-cli --features ai
cargo run --manifest-path rust/Cargo.toml -p parity
```

Rust 1.100.1. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo audit`, and `cargo deny check` are the CI bar. The default graph does not link gdbm.
