# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: see CLEANROOM_PROVENANCE.md (D1-D15); each tool module lists its own.
"""Clean-room Python re-implementations of selected Khoros 2.x utilities.

Written only from publicly published Khoros documentation and public
standards. No Khoros source code was read while writing this package.
"""

__version__ = "0.1.0"

TOOLS = (
    "kmsquish",
    "ipostscr",
    "mkproto",
    "kgdbm_dump",
    "kautocolor",
    "kcat",
    "kgeneric",
    "kgenwhatis",
    "kgenman",
    "kfindobj",
    "kgrepobj",
    "kdiffobj",
    "kgentbindex",
)
