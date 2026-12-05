# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D7/D8 (Khoros 2.0.2 and 2.2 software-development FAQs: the migration
#          toolbox lists mkproto as the tool that produces ANSI prototypes),
#          D15 (ISO C function-definition grammar, both prototype and
#          old-style identifier-list forms).
# Spec: docs/cleanroom/mkproto.md
"""mkproto: emit ANSI C prototypes for the functions defined in C files."""

from __future__ import annotations

import argparse
import re
import sys

_IDENT = re.compile(r"[A-Za-z_]\w*")
_FIRST_DECL = re.compile(r"^(.*?)\s*(\**)\s*([A-Za-z_]\w*)\s*((?:\[[^\]]*\])*)$")
_KR_HEAD = re.compile(r"^\s*[\w\s*]*?\b[A-Za-z_]\w*\s*\(\s*[A-Za-z_]\w*(?:\s*,\s*[A-Za-z_]\w*)*\s*\)")
_KEYWORDS = {"if", "while", "for", "switch", "return", "sizeof", "do", "else"}


def _strip(src: str) -> str:
    """Remove comments, string/char literals and preprocessor lines."""
    out, i, n = [], 0, len(src)
    while i < n:
        c = src[i]
        if src.startswith("/*", i):
            j = src.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append(" " + "\n" * src.count("\n", i, j))
            i = j
        elif src.startswith("//", i):
            j = src.find("\n", i)
            i = n if j < 0 else j
        elif c in "\"'":
            j = i + 1
            while j < n and src[j] != c:
                j += 2 if src[j] == "\\" else 1
            out.append(c + c)
            i = j + 1
        else:
            out.append(c)
            i += 1
    lines, cont = [], False
    for line in "".join(out).split("\n"):
        if cont or line.lstrip().startswith("#"):
            cont = line.rstrip().endswith("\\")
            lines.append("")
        else:
            lines.append(line)
    return "\n".join(lines)


def _norm(s: str) -> str:
    s = re.sub(r"\s+", " ", s).strip()
    s = re.sub(r"\s*\*\s*", " *", s).replace("( *", "(*")
    s = re.sub(r"\s*,\s*", ", ", s)
    s = re.sub(r"\(\s+", "(", s)
    return re.sub(r"\s+\)", ")", s)


def _split_top(s: str, sep: str = ",") -> list[str]:
    parts, depth, cur = [], 0, []
    for ch in s:
        if ch in "([":
            depth += 1
        elif ch in ")]":
            depth -= 1
        if ch == sep and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    parts.append("".join(cur))
    return [p.strip() for p in parts if p.strip()]


def _declared_name(decl: str) -> str | None:
    names = [m.group(0) for m in _IDENT.finditer(re.sub(r"\[.*?\]", "", decl))]
    return names[-1] if names else None


def find_prototypes(src: str, *, include_static: bool = False) -> list[str]:
    text = _strip(src)
    protos: list[str] = []
    depth, i, n, stmt_start = 0, 0, len(text), 0
    while i < n:
        ch = text[i]
        if ch == "{":
            if depth == 0:
                head = text[stmt_start:i]
                if not head.strip().endswith(")") and not head.strip().endswith(";"):
                    head = head[head.rfind(";") + 1 :]
                elif head.strip().endswith(")") and ";" in head:
                    head = head[head.rfind(";") + 1 :]
                proto = _try_definition(head, include_static)
                if proto:
                    protos.append(proto)
            depth += 1
        elif ch == "}":
            depth = max(depth - 1, 0)
            if depth == 0:
                stmt_start = i + 1
        elif ch == ";" and depth == 0:
            if not _KR_HEAD.match(text[stmt_start:i]):
                stmt_start = i + 1
        i += 1
    return protos


def _try_definition(head: str, include_static: bool) -> str | None:
    head = head.strip()
    # find the parameter list that follows the function name
    m = None
    for m2 in re.finditer(r"([A-Za-z_]\w*)\s*\(", head):
        if m2.group(1) not in _KEYWORDS:
            m = m2
            break
    if not m:
        return None
    name = m.group(1)
    start = m.end() - 1
    depth, j = 0, start
    while j < len(head):
        if head[j] == "(":
            depth += 1
        elif head[j] == ")":
            depth -= 1
            if depth == 0:
                break
        j += 1
    else:
        return None
    rtype = head[: m.start()].strip()
    params = head[start + 1 : j].strip()
    tail = head[j + 1 :].strip()
    if "=" in rtype or "(" in rtype or ")" in rtype:
        return None
    if not rtype:
        rtype = "int"  # implicit int (old C)
    if re.match(r"^(typedef)\b", rtype):
        return None
    if re.search(r"\bstatic\b", rtype) and not include_static:
        return None
    if params and tail:  # old-style definition: identifier list + declarations
        idents = [p.strip() for p in params.split(",")]
        types: dict[str, str] = {}
        for decl in tail.split(";"):
            decl = decl.strip()
            if not decl:
                continue
            first = _split_top(decl)
            m1 = _FIRST_DECL.match(first[0])
            if not m1:
                continue
            base = m1.group(1).strip() or "int"
            decls = [m1.group(2) + m1.group(3) + m1.group(4)] + first[1:]
            for d in decls:
                nm = _declared_name(d)
                if nm:
                    types[nm] = f"{base} {d.strip()}"
        plist = [types.get(idt, f"int {idt}") for idt in idents if idt]
        params = ", ".join(plist)
    elif tail:
        return None
    if params == "":
        params = "void"
    return _norm(f"{rtype} {name}({params})") + ";"


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="mkproto", description="Print ANSI prototypes for C function definitions.")
    p.add_argument("files", nargs="+")
    p.add_argument("-s", dest="static", action="store_true", help="include static functions")
    a = p.parse_args(argv)
    for path in a.files:
        with open(path, encoding="utf-8", errors="replace") as fh:
            for proto in find_prototypes(fh.read(), include_static=a.static):
                print(proto)
    return 0


if __name__ == "__main__":
    sys.exit(main())
