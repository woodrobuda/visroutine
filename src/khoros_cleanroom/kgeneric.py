# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D3 (Khoros 2 Datamanip toolbox table, "Program Utilities > Command
#          Icons": a generic routine interface that acts as glue to run
#          another program), D10 (KRI paper, section 5: pane objects give an
#          alternative interface to an existing program). Placeholder syntax
#          is INFERRED (see spec).
# Spec: docs/cleanroom/kgeneric.md
"""kgeneric: run an arbitrary program from a command template."""

from __future__ import annotations

import argparse
import shlex
import subprocess
import sys

PLACEHOLDERS = ("{i1}", "{i2}", "{o1}", "{o2}")


def build_command(template: str, values: dict[str, str]) -> list[str]:
    argv = shlex.split(template)
    out = []
    for tok in argv:
        for key, val in values.items():
            tok = tok.replace("{" + key + "}", val)
        out.append(tok)
    missing = [t for t in out if any(ph in t for ph in PLACEHOLDERS)]
    if missing:
        raise ValueError(f"unfilled placeholders in: {missing}")
    return out


def run(template: str, values: dict[str, str], *, timeout: float | None = None) -> int:
    cmd = build_command(template, values)
    return subprocess.run(cmd, check=False, timeout=timeout).returncode  # no shell


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kgeneric", description="Run a program from a command template.")
    p.add_argument("-command", required=True, help='e.g. "sort -o {o1} {i1}"')
    for k in ("i1", "i2", "o1", "o2"):
        p.add_argument(f"-{k}", default=None)
    p.add_argument("-timeout", type=float, default=None)
    a = p.parse_args(argv)
    vals = {k: getattr(a, k) for k in ("i1", "i2", "o1", "o2") if getattr(a, k) is not None}
    return run(a.command, vals, timeout=a.timeout)


if __name__ == "__main__":
    sys.exit(main())
