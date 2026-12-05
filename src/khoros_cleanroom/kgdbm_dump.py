# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D2 (Khoros 2 Dataserv toolbox table: a utility that prints out a
#          GDBM-format data file), D7 section 7.2 (Khoros 2.0.2 software FAQ:
#          the K2 VIFF/GDBM key scheme "segment:attribute:" and the attribute
#          record layout of data type, argument count, values per argument,
#          then raw data), D8 section 8.2 (Khoros 2.2 FAQ: K2 VIFF renamed GDBM).
# Spec: docs/cleanroom/kgdbm_dump.md
"""kgdbm_dump: list the entries of a Khoros 2 GDBM data file.

The record and key encoding follow D7. The FAQ states that KRI modified the
gdbm file header for portability and does not document those changes, so the
on-disk container is read through the system gdbm library when available
(standard GNU gdbm files only) or from any key/value mapping supplied by the
caller. Data-type codes are not documented publicly and are printed as numbers.
"""

from __future__ import annotations

import argparse
import struct
import sys
from dataclasses import dataclass
from typing import Iterable, Mapping


@dataclass
class Entry:
    key: bytes
    segment: str
    attribute: str
    kind: str  # "segment-data", "attribute", "global-attribute", "other"
    value: bytes


@dataclass
class AttributeRecord:
    data_type: int
    num_args: int
    values_per_arg: int
    raw: bytes


def parse_key(key: bytes) -> tuple[str, str, str]:
    text = key.decode("latin-1").rstrip("\x00")
    parts = text.split(":")
    if len(parts) >= 3 and parts[-1] == "":
        seg, attr = parts[0], ":".join(parts[1:-1])
        if seg and not attr:
            return seg, "", "segment-data"
        if not seg and attr:
            return "", attr, "global-attribute"
        if seg and attr:
            return seg, attr, "attribute"
    return "", "", "other"


def decode_attribute(value: bytes, byteorder: str = ">") -> AttributeRecord | None:
    if len(value) < 12:
        return None
    dtype, nargs, nvals = struct.unpack(byteorder + "iii", value[:12])
    if nargs < 0 or nvals < 0:
        return None
    return AttributeRecord(dtype, nargs, nvals, value[12:])


def entries(db: Mapping[bytes, bytes]) -> list[Entry]:
    out = []
    for key in sorted(db.keys()):
        seg, attr, kind = parse_key(key)
        out.append(Entry(key, seg, attr, kind, db[key]))
    return out


def format_dump(items: Iterable[Entry], *, byteorder: str = ">", max_bytes: int = 32) -> str:
    lines = []
    for e in items:
        label = e.key.decode("latin-1", "replace").rstrip("\x00")
        if e.kind in ("attribute", "global-attribute"):
            rec = decode_attribute(e.value, byteorder)
            if rec is not None:
                lines.append(
                    f"{label}\tattribute type={rec.data_type} args={rec.num_args} "
                    f"per_arg={rec.values_per_arg} bytes={len(rec.raw)} data={rec.raw[:max_bytes].hex()}"
                )
                continue
        lines.append(f"{label}\t{e.kind} bytes={len(e.value)} data={e.value[:max_bytes].hex()}")
    return "\n".join(lines) + ("\n" if lines else "")


def open_gdbm(path: str) -> Mapping[bytes, bytes]:
    try:
        import dbm.gnu as gnu
    except ImportError as exc:
        raise SystemExit("kgdbm_dump needs Python's dbm.gnu module (python3-gdbm)") from exc
    db = gnu.open(path, "r")
    return {k: db[k] for k in db.keys()}


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kgdbm_dump", description="Print the entries of a GDBM data file.")
    p.add_argument("-i", dest="input", required=True)
    p.add_argument("-little", action="store_true", help="attribute integers are little-endian")
    p.add_argument("-bytes", type=int, default=32, help="bytes of each value to show")
    a = p.parse_args(argv)
    sys.stdout.write(format_dump(entries(open_gdbm(a.input)), byteorder="<" if a.little else ">", max_bytes=a.bytes))
    return 0


if __name__ == "__main__":
    sys.exit(main())
