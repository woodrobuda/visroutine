# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D10, D11 via toolbox.py (a software object is a set of files in
#          a standard directory tree). Report format is INFERRED.
# Spec: docs/cleanroom/toolbox-utilities.md
"""kdiffobj: compare two software object directories."""

from __future__ import annotations

import argparse
import difflib
import filecmp
import os
import sys


def compare(a_dir: str, b_dir: str) -> dict[str, list[str]]:
    def files(d):
        out = set()
        for root, dirs, fs in os.walk(d):
            dirs[:] = [x for x in dirs if x not in ("CVS", ".git")]
            out.update(os.path.relpath(os.path.join(root, f), d) for f in fs)
        return out

    fa, fb = files(a_dir), files(b_dir)
    common = sorted(fa & fb)
    changed = [f for f in common if not filecmp.cmp(os.path.join(a_dir, f), os.path.join(b_dir, f), shallow=False)]
    return {"only_a": sorted(fa - fb), "only_b": sorted(fb - fa), "changed": changed,
            "same": [f for f in common if f not in changed]}


def unified(a_dir: str, b_dir: str, rel: str) -> str:
    def read(p):
        with open(p, encoding="utf-8", errors="replace") as fh:
            return fh.readlines()
    return "".join(difflib.unified_diff(read(os.path.join(a_dir, rel)), read(os.path.join(b_dir, rel)),
                                        fromfile=f"a/{rel}", tofile=f"b/{rel}"))


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kdiffobj", description="Compare two software objects.")
    p.add_argument("obj_a")
    p.add_argument("obj_b")
    p.add_argument("-diff", action="store_true", help="print unified diffs of changed files")
    a = p.parse_args(argv)
    r = compare(a.obj_a, a.obj_b)
    for f in r["only_a"]:
        print(f"only in A: {f}")
    for f in r["only_b"]:
        print(f"only in B: {f}")
    for f in r["changed"]:
        print(f"differs: {f}")
        if a.diff:
            sys.stdout.write(unified(a.obj_a, a.obj_b, f))
    return 1 if (r["only_a"] or r["only_b"] or r["changed"]) else 0


if __name__ == "__main__":
    sys.exit(main())
