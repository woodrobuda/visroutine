# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D7/D8 section 5 (Khoros 2 FAQs: each program needs a completed
#          section-1 man page), D10 (KRI paper, section 5: documentation is
#          generated from an object's interface specification), D11 (ESIEE
#          tutorial: object name, binary name, icon, author, category,
#          subcategory and short description entered at object creation feed
#          the man page), D14 (man(7) macros). Page layout is INFERRED.
# Spec: docs/cleanroom/kgenman.md
"""kgenman: generate a section-1 roff man page from object metadata."""

from __future__ import annotations

import argparse
import datetime as _dt
import sys
import tomllib


def _esc(s: str) -> str:
    s = str(s).replace("\\", "\\\\").replace("-", "\\-")
    return "\n".join(("\\&" + ln) if ln.startswith((".", "'")) else ln for ln in s.splitlines())


def generate(meta: dict, *, date: str | None = None) -> str:
    name = meta["name"]
    binary = meta.get("binary", name)
    short = meta.get("short_description", "")
    date = date or _dt.date.today().isoformat()
    toolbox = meta.get("toolbox", "")
    out = [f'.TH {binary.upper()} 1 "{date}" "{_esc(toolbox)}" "Khoros clean-room"']
    out += [".SH NAME", f"{_esc(binary)} \\- {_esc(short)}"]
    opts = meta.get("options", [])
    synopsis = " ".join(
        (f"\\fB\\-{o['flag']}\\fR" + (f" \\fI{o['arg']}\\fR" if o.get("arg") else ""))
        if o.get("required") else
        (f"[\\fB\\-{o['flag']}\\fR" + (f" \\fI{o['arg']}\\fR" if o.get("arg") else "") + "]")
        for o in opts
    )
    out += [".SH SYNOPSIS", f"\\fB{_esc(binary)}\\fR {synopsis}".rstrip()]
    if meta.get("description"):
        out += [".SH DESCRIPTION", _esc(meta["description"])]
    if opts:
        out.append(".SH OPTIONS")
        for o in opts:
            out += [".TP", f"\\fB\\-{o['flag']}\\fR" + (f" \\fI{o['arg']}\\fR" if o.get("arg") else ""),
                    _esc(o.get("help", ""))]
    for sect, key in (("CATEGORY", "category"), ("SUBCATEGORY", "subcategory"), ("AUTHOR", "author")):
        if meta.get(key):
            out += [f".SH {sect}", _esc(meta[key])]
    if meta.get("see_also"):
        out += [".SH SEE ALSO", ", ".join(f"{_esc(s)}(1)" for s in meta["see_also"])]
    return "\n".join(out) + "\n"


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kgenman", description="Generate a man page from object metadata (TOML).")
    p.add_argument("-i", dest="input", required=True, help="TOML metadata file")
    p.add_argument("-o", dest="output", help="output .1 file (default stdout)")
    p.add_argument("-date", default=None)
    a = p.parse_args(argv)
    with open(a.input, "rb") as fh:
        page = generate(tomllib.load(fh), date=a.date)
    if a.output:
        with open(a.output, "w", encoding="utf-8") as fh:
            fh.write(page)
    else:
        sys.stdout.write(page)
    return 0


if __name__ == "__main__":
    sys.exit(main())
