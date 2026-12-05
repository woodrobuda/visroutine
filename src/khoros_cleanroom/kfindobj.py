# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D10, D11, D7/D8/D9 via toolbox.py (documented toolbox layout).
#          Behaviour beyond "locate software objects" is INFERRED.
# Spec: docs/cleanroom/toolbox-utilities.md
"""kfindobj: locate software objects by name pattern and type."""

from __future__ import annotations

import argparse
import sys

from .toolbox import OBJECT_TYPES, find_objects


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kfindobj", description="Find software objects in toolboxes.")
    p.add_argument("-tb", dest="toolboxes", action="append", required=True, help="toolbox directory (repeatable)")
    p.add_argument("-name", default="*", help="object name glob")
    p.add_argument("-type", dest="otype", choices=OBJECT_TYPES)
    a = p.parse_args(argv)
    hits = find_objects(a.toolboxes, a.name, a.otype)
    for o in hits:
        print(f"{o.toolbox}\t{o.otype}\t{o.name}\t{o.path}")
    return 0 if hits else 1


if __name__ == "__main__":
    sys.exit(main())
