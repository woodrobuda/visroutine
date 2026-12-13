<!-- Copyright 2026 Roy Woods -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Track: public (clean-room, from manuals) -->

# Security scan

Scanned on 13 December 2026 from this branch. No credentials are stored in the tree. The advisory layer does not run tools or write files unless `VISROUTINE_AI_AUDIT` is set, and it is off unless the `ai` feature and `VISROUTINE_AI` are both enabled. The default build does not link GNU gdbm.

## What was run

| check | result |
|---|---|
| `cargo audit` 0.23.0 | passed. 205 crate dependencies. No vulnerability advisories. |
| `cargo deny check` 0.22.3 | passed (`advisories ok, bans ok, licenses ok, sources ok`). |
| `pip-audit` on the project (`pip-audit . --skip-editable`) | passed. `No known vulnerabilities found`. |
| `pytest -q` | 17 passed |
| `cargo test --workspace` | passed (32 tests) |
| `cargo test -p visroutine --features gdbm` | passed, including the standard-gdbm roundtrip and the rejection of a non-gdbm file |
| `cargo run -p parity` | 35 match, 0 gap, 0 fail |

`cargo audit` and `cargo deny check` use `rust/Cargo.lock` and `rust/deny.toml`. `pip-audit .` audits this repository from `pyproject.toml`. The same commands are the `security` job in `.github/workflows/ci.yml`.

## `cargo audit`

No advisory was reported, so `rust/.cargo/audit.toml` has an empty ignore list. Nothing in that file is a vulnerability waiver. GNU gdbm is not in the Cargo graph.

## `cargo deny`

`cargo deny check` exits 0. Warnings that do not fail the check:

- duplicate versions of `base64`, `miniz_oxide`, and `windows-sys` (`multiple-versions = "warn"`)
- license allowances that this graph does not use: `BSD-2-Clause`, `CC0-1.0`, `MPL-2.0`, `Unicode-DFS-2016`

`deny.toml` bans a crate named `gdbm` so a GPL wrapper is not added as a normal dependency. The optional reader links the system library from a C shim and is compiled only with `--features gdbm`.

## Python

`pip-audit . --skip-editable` reported no known vulnerabilities in the resolved project dependencies (numpy, Pillow, pytest, and their dependencies).

## AI layer

The audit log is not written unless `VISROUTINE_AI_AUDIT` is set. HTTP on loopback rejects a missing bearer token. The model key is not part of `Debug` output. Tests cover that without a live model.
