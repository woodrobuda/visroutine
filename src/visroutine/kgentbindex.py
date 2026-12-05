# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D10, D11, D7/D8/D9 via toolbox.py (toolbox and object layout),
#          D1-D6 (KRI toolbox pages list each operator with a category,
#          subcategory, title, description and executable name; that column
#          set is reused here). File format is INFERRED.
# Spec: docs/cleanroom/toolbox-utilities.md
"""kgentbindex: write an index of the software objects in a toolbox."""

from __future__ import annotations

import argparse
import sys

from .toolbox import list_objects


def index_lines(tb_path: str) -> list[str]:
    lines = ["# type\tname\trelative-path"]
    for o in list_objects(tb_path):
        lines.append(f"{o.otype}\t{o.name}\tobjects/{o.otype}/{o.name}")
    return lines


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kgentbindex", description="Index the objects in a toolbox.")
    p.add_argument("-tb", dest="toolbox", required=True)
    p.add_argument("-o", dest="output")
    a = p.parse_args(argv)
    text = "\n".join(index_lines(a.toolbox)) + "\n"
    if a.output:
        with open(a.output, "w", encoding="utf-8") as fh:
            fh.write(text)
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
