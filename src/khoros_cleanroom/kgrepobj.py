# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D10, D11, D7/D8/D9 via toolbox.py (documented toolbox layout).
#          Output format is INFERRED (grep-style).
# Spec: docs/cleanroom/toolbox-utilities.md
"""kgrepobj: search the files of software objects for a regular expression."""

from __future__ import annotations

import argparse
import os
import re
import sys

from .toolbox import OBJECT_TYPES, find_objects


def grep(objects, pattern: str, *, ignore_case: bool = False, subdir: str | None = None):
    rx = re.compile(pattern, re.I if ignore_case else 0)
    for o in objects:
        for rel in o.files():
            if subdir and not rel.startswith(subdir.rstrip("/") + "/"):
                continue
            try:
                with open(os.path.join(o.path, rel), encoding="utf-8", errors="strict") as fh:
                    for n, line in enumerate(fh, 1):
                        if rx.search(line):
                            yield o, rel, n, line.rstrip("\n")
            except (UnicodeDecodeError, OSError):
                continue  # binary or unreadable file


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kgrepobj", description="Grep inside software objects.")
    p.add_argument("pattern")
    p.add_argument("-tb", dest="toolboxes", action="append", required=True)
    p.add_argument("-name", default="*")
    p.add_argument("-type", dest="otype", choices=OBJECT_TYPES)
    p.add_argument("-subdir", help="limit to one object subdirectory, e.g. src or uis")
    p.add_argument("-i", dest="ignore_case", action="store_true")
    a = p.parse_args(argv)
    found = False
    for o, rel, n, line in grep(find_objects(a.toolboxes, a.name, a.otype), a.pattern,
                                ignore_case=a.ignore_case, subdir=a.subdir):
        found = True
        print(f"{o.toolbox}/{o.name}/{rel}:{n}:{line}")
    return 0 if found else 1


if __name__ == "__main__":
    sys.exit(main())
