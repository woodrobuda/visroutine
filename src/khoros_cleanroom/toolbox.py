# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D10 (KRI paper, section 5: toolboxes impose a fixed directory
#          layout; software objects group a program's or library's files),
#          D11 (ESIEE tutorial: object types kroutine, xvroutine, pane,
#          library, script; file groups UIS, source, doc, config, info, misc),
#          D7/D8/D9 (FAQ paths of the form <toolbox>/objects/<type>/<name>/...
#          and <toolbox>/repos/...).
# Spec: docs/cleanroom/toolbox-utilities.md
"""Shared model of a Khoros 2 toolbox directory tree (layout from the docs)."""

from __future__ import annotations

import fnmatch
import os
from dataclasses import dataclass

OBJECT_TYPES = ("kroutine", "xvroutine", "pane", "library", "script")


@dataclass(frozen=True)
class SoftwareObject:
    toolbox: str
    otype: str
    name: str
    path: str

    def files(self) -> list[str]:
        out = []
        for root, dirs, files in os.walk(self.path):
            dirs[:] = sorted(d for d in dirs if d not in ("CVS", ".git"))
            for f in sorted(files):
                out.append(os.path.relpath(os.path.join(root, f), self.path))
        return out


def toolbox_name(tb_path: str) -> str:
    return os.path.basename(os.path.normpath(tb_path))


def list_objects(tb_path: str) -> list[SoftwareObject]:
    objs = []
    base = os.path.join(tb_path, "objects")
    for otype in OBJECT_TYPES:
        tdir = os.path.join(base, otype)
        if not os.path.isdir(tdir):
            continue
        for name in sorted(os.listdir(tdir)):
            p = os.path.join(tdir, name)
            if os.path.isdir(p) and name not in ("CVS",):
                objs.append(SoftwareObject(toolbox_name(tb_path), otype, name, p))
    return objs


def find_objects(toolboxes: list[str], pattern: str = "*", otype: str | None = None) -> list[SoftwareObject]:
    out = []
    for tb in toolboxes:
        for o in list_objects(tb):
            if fnmatch.fnmatchcase(o.name, pattern) and (otype is None or o.otype == otype):
                out.append(o)
    return out
