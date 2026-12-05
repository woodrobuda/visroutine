# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D4 (Khoros 2 Design toolbox table, "Program Utilities > General":
#          a file-sequencing utility that steps through files for display in
#          cantata). Ordering and stepping rules are INFERRED (see spec).
# Spec: docs/cleanroom/kcat.md
"""kcat: produce an ordered sequence of files, one per step."""

from __future__ import annotations

import argparse
import glob
import os
import re
import sys
import time
from typing import Iterator

_NUM = re.compile(r"(\d+)")


def natural_key(path: str):
    return [int(t) if t.isdigit() else t for t in _NUM.split(os.path.basename(path))]


def sequence(patterns: list[str], *, reverse: bool = False) -> list[str]:
    files: list[str] = []
    for pat in patterns:
        hits = glob.glob(pat)
        files.extend(sorted(hits, key=natural_key) if hits else ([pat] if os.path.exists(pat) else []))
    seen, out = set(), []
    for f in files:
        if f not in seen:
            seen.add(f)
            out.append(f)
    return out[::-1] if reverse else out


def steps(files: list[str], *, loops: int = 1, bounce: bool = False) -> Iterator[str]:
    order = files + files[-2:0:-1] if bounce and len(files) > 2 else files
    count = 0
    while loops <= 0 or count < loops:
        yield from order
        count += 1


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kcat", description="Step through files in sequence.")
    p.add_argument("files", nargs="+", help="file names or glob patterns")
    p.add_argument("-loops", type=int, default=1, help="number of passes (0 = forever)")
    p.add_argument("-bounce", action="store_true", help="go forward then backward")
    p.add_argument("-reverse", action="store_true")
    p.add_argument("-delay", type=float, default=0.0, help="seconds between steps")
    p.add_argument("-o", dest="output", help="copy each step's file to this path")
    a = p.parse_args(argv)
    for f in steps(sequence(a.files, reverse=a.reverse), loops=a.loops, bounce=a.bounce):
        if a.output:
            with open(f, "rb") as src, open(a.output, "wb") as dst:
                dst.write(src.read())
        print(f, flush=True)
        if a.delay:
            time.sleep(a.delay)
    return 0


if __name__ == "__main__":
    sys.exit(main())
