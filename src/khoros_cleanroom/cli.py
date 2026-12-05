# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: none beyond the tool modules it dispatches to.
"""Single entry point: khoros-cleanroom <tool> [args]."""

from __future__ import annotations

import importlib
import sys

from . import TOOLS


def main(argv=None) -> int:
    argv = list(sys.argv[1:] if argv is None else argv)
    if not argv or argv[0] in ("-h", "--help") or argv[0] not in TOOLS:
        print("usage: khoros-cleanroom <tool> [args]\ntools: " + ", ".join(TOOLS))
        return 0 if argv and argv[0] in ("-h", "--help") else 2
    mod = importlib.import_module(f"khoros_cleanroom.{argv[0]}")
    return mod.main(argv[1:])


if __name__ == "__main__":
    sys.exit(main())
