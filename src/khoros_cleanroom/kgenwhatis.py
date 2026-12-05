# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D7/D8 section 5 (Khoros 2 FAQs: every program carries a section-1
#          man page; kman reads them), D14 (man(7) NAME-section convention
#          and the conventional whatis line "name (section) - summary").
# Spec: docs/cleanroom/kgenwhatis.md
"""kgenwhatis: build a whatis index from roff man pages."""

from __future__ import annotations

import argparse
import os
import re
import sys

_SECT = re.compile(r"\.(\d[a-z]*)$")


def name_line(text: str) -> str | None:
    lines = text.splitlines()
    for i, line in enumerate(lines):
        if re.match(r'^\.SH\s+"?NAME"?\s*$', line.strip(), re.I):
            body = []
            for nxt in lines[i + 1 :]:
                if nxt.startswith(".SH"):
                    break
                if nxt.startswith((".", "'")) and not nxt.startswith(("\\", ".B ", ".I ")):
                    continue
                body.append(re.sub(r"^\.[BI]\s+", "", nxt).strip())
            joined = " ".join(b for b in body if b)
            return joined or None
    return None


def whatis_entries(text: str, section: str) -> list[str]:
    nl = name_line(text)
    if not nl:
        return []
    nl = nl.replace("\\-", "-").replace("\\(em", "-").replace('\\"', "")
    nl = re.sub(r"\\f[BIRP]", "", nl)
    if " - " not in nl:
        return []
    names, summary = nl.split(" - ", 1)
    out = []
    for n in names.split(","):
        n = n.strip()
        if n:
            out.append(f"{n} ({section})".ljust(20) + f" - {summary.strip()}")
    return out


def scan(dirs: list[str]) -> list[str]:
    entries: list[str] = []
    for d in dirs:
        for root, _subdirs, files in os.walk(d):
            for f in sorted(files):
                m = _SECT.search(f)
                if not m:
                    continue
                with open(os.path.join(root, f), encoding="utf-8", errors="replace") as fh:
                    entries.extend(whatis_entries(fh.read(), m.group(1)))
    return sorted(set(entries), key=str.lower)


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kgenwhatis", description="Build a whatis file from man pages.")
    p.add_argument("dirs", nargs="+", help="man page directories to scan")
    p.add_argument("-o", dest="output", help="output file (default stdout)")
    a = p.parse_args(argv)
    text = "\n".join(scan(a.dirs)) + "\n"
    if a.output:
        with open(a.output, "w", encoding="utf-8") as fh:
            fh.write(text)
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
