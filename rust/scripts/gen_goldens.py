# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
"""Write rust/goldens/expected.json from the Python reference.

The source commit is the latest commit that touched src/visroutine. No git
tags are created.
"""

from __future__ import annotations

import argparse
import base64
import io
import json
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "src"))

from visroutine import (  # noqa: E402
    cli,
    ipostscr,
    kautocolor,
    kcat,
    kdiffobj,
    kfindobj,
    kgeneric,
    kgdbm_dump,
    kgenman,
    kgentbindex,
    kgenwhatis,
    kgrepobj,
    kmsquish,
    mkproto,
)

OUT = ROOT / "rust" / "goldens" / "expected.json"


def source_commit() -> str:
    return subprocess.check_output(
        ["git", "log", "-1", "--format=%H", "--", "src/visroutine"],
        cwd=ROOT,
        text=True,
    ).strip()


def npy_hex(arr: np.ndarray) -> str:
    buf = io.BytesIO()
    np.save(buf, arr)
    return buf.getvalue().hex()


def capture_cli(argv: list[str]) -> dict:
    buf = io.StringIO()
    err = io.StringIO()
    old_out, old_err = sys.stdout, sys.stderr
    sys.stdout, sys.stderr = buf, err
    try:
        code = cli.main(argv)
    finally:
        sys.stdout, sys.stderr = old_out, old_err
    return {"code": code, "stdout": buf.getvalue(), "stderr": err.getvalue()}


def toolbox_files() -> dict[str, str]:
    return {
        "mytb/objects/kroutine/kthresh/src/kthresh.c": "int main(void) { return THRESH; }\n",
        "mytb/objects/kroutine/kthresh/uis/kthresh.pane": "-F 4.2\n",
        "mytb/objects/kroutine/kblur/src/kblur.c": "int main(void) { return 0; }\n",
        "mytb/objects/library/kutil/src/util.c": "/* THRESH helper */\n",
    }


def build() -> dict:
    m = np.array([[1.0, 3.0], [-4.0, 2.0], [0.0, 0.0]])
    cases: list[dict] = []

    def add(case: dict) -> None:
        cases.append(case)

    for method, absolute in (("ave", False), ("rms", False), ("max", False), ("max", True)):
        out = kmsquish.squish(m, method, absolute=absolute)
        add(
            {
                "id": f"kmsquish.{method}{'.abs' if absolute else ''}",
                "op": "kmsquish",
                "rows": m.tolist(),
                "method": method,
                "absolute": absolute,
                "expect": out.tolist(),
            }
        )
    add(
        {
            "id": "kmsquish.csv",
            "op": "kmsquish_csv",
            "rows": m.tolist(),
            "method": "ave",
            "absolute": False,
            "expect": _savetxt(kmsquish.squish(m, "ave")),
        }
    )
    add(
        {
            "id": "kmsquish.median",
            "op": "kmsquish_err",
            "rows": [[0.0, 0.0], [0.0, 0.0]],
            "method": "median",
            "expect_error": "method must be one of",
        }
    )
    row = np.array([[1.0, 2.0, 3.0]])
    squ = kmsquish.squish(row, "max")
    add(
        {
            "id": "kmsquish.npy",
            "op": "npy_squish",
            "input_hex": npy_hex(row),
            "method": "max",
            "expect_hex": npy_hex(squ),
            "expect": squ.tolist(),
        }
    )

    img = np.arange(12, dtype=np.uint8).reshape(3, 4)
    buf = io.StringIO()
    bbox = ipostscr.write_postscript(img, buf, width_in=2.0)
    add(
        {
            "id": "ipostscr.gray_eps",
            "op": "ipostscr",
            "dtype": "u8",
            "shape": [3, 4],
            "values": img.reshape(-1).tolist(),
            "width_in": 2.0,
            "eps": True,
            "invert": False,
            "expect_bbox": list(bbox),
            "expect": buf.getvalue(),
        }
    )
    colour = np.zeros((2, 2, 3))
    colour[0, 0] = [1.0, 0.5, 0.0]
    buf = io.StringIO()
    bbox = ipostscr.write_postscript(colour, buf, eps=False, invert=True)
    add(
        {
            "id": "ipostscr.colour_page",
            "op": "ipostscr",
            "dtype": "f64",
            "shape": [2, 2, 3],
            "values": colour.reshape(-1).tolist(),
            "eps": False,
            "invert": True,
            "expect_bbox": list(bbox),
            "expect": buf.getvalue(),
        }
    )
    buf = io.StringIO()
    bbox = ipostscr.write_postscript(img, buf, width_in=1.5, height_in=1.25, x_off_in=0.5, y_off_in=0.25)
    add(
        {
            "id": "ipostscr.offset",
            "op": "ipostscr",
            "dtype": "u8",
            "shape": [3, 4],
            "values": img.reshape(-1).tolist(),
            "width_in": 1.5,
            "height_in": 1.25,
            "x_off_in": 0.5,
            "y_off_in": 0.25,
            "eps": True,
            "invert": False,
            "expect_bbox": list(bbox),
            "expect": buf.getvalue(),
        }
    )
    png_buf = io.BytesIO()
    Image.fromarray(img, mode="L").save(png_buf, format="PNG")
    png = png_buf.getvalue()
    with tempfile.TemporaryDirectory() as td:
        p = Path(td) / "g.png"
        p.write_bytes(png)
        loaded = np.asarray(Image.open(p))
        b = io.StringIO()
        ipostscr.write_postscript(loaded, b, width_in=2.0)
        add(
            {
                "id": "ipostscr.png",
                "op": "ipostscr_png",
                "png_b64": base64.b64encode(png).decode(),
                "width_in": 2.0,
                "expect": b.getvalue(),
            }
        )

    src = (
        "#include <x.h>\n/* int fake(int) { */\nstatic int helper(int a) { return a; }\n"
        'char *dup_str(const char *s, size_t n)\n{ char *t = "{"; return 0; }\n'
        "int old(a, p, q)\nint a;\nchar *p, q[10];\n{ if (a) { return 1; } return 0; }\n"
        "void noargs() { }\nstruct pt { int x; };\nint table[3] = {1, 2, 3};\n"
        "extern int g(size_t);\nunsigned long count(unsigned int x, struct pt *v) { return x; }\n"
    )
    add({"id": "mkproto.sample", "op": "mkproto", "src": src, "static": False, "expect": mkproto.find_prototypes(src)})
    add(
        {
            "id": "mkproto.static",
            "op": "mkproto",
            "src": src,
            "static": True,
            "expect": mkproto.find_prototypes(src, include_static=True),
        }
    )
    extra = (
        "\nint fp(void (*cb)(int, char *), int n) { return n; }\n"
        "int knr(a, b)\nint a, *b;\n{ return a; }\n"
        "static void hidden(void) { }\n"
        "int main(int argc, char **argv) { return 0; }\n"
    )
    add(
        {
            "id": "mkproto.pointers",
            "op": "mkproto",
            "src": extra,
            "static": True,
            "expect": mkproto.find_prototypes(extra, include_static=True),
        }
    )

    rec = struct.pack(">iii", 4, 1, 2) + b"\x00\x00\x00\x08\x00\x00\x00\x09"
    date = struct.pack(">iii", 1, 1, 3) + b"abc"
    little = struct.pack("<iii", 4, 1, 2)
    pairs = [
        (b"value:size:", rec),
        (b"value::", b"\x01\x02"),
        (b":date:", date),
        (b"junk", b"short"),
    ]
    db = dict(pairs)
    add(
        {
            "id": "kgdbm.dump",
            "op": "kgdbm",
            "records": [[k.hex(), v.hex()] for k, v in pairs],
            "little": False,
            "max_bytes": 32,
            "expect": kgdbm_dump.format_dump(kgdbm_dump.entries(db)),
        }
    )
    add(
        {
            "id": "kgdbm.little",
            "op": "kgdbm",
            "records": [[little.hex(), little.hex()]],
            "little": True,
            "max_bytes": 32,
            "key_override": None,
            "expect": kgdbm_dump.format_dump(
                kgdbm_dump.entries({b"value:size:": little}), byteorder="<"
            ),
        }
    )
    # The little case above used the bytes as both key and value by mistake if I
    # pass records as (little, little). Fix by rewriting that case explicitly.
    cases[-1] = {
        "id": "kgdbm.little",
        "op": "kgdbm",
        "records": [[b"value:size:".hex(), little.hex()]],
        "little": True,
        "max_bytes": 32,
        "expect": kgdbm_dump.format_dump(kgdbm_dump.entries({b"value:size:": little}), byteorder="<"),
    }

    labels = np.array([[5, 7], [7, 9]])
    idx, cmap = kautocolor.autocolor(labels, "distinct")
    add(
        {
            "id": "kautocolor.distinct",
            "op": "kautocolor",
            "dtype": "i64",
            "shape": [2, 2],
            "values": labels.reshape(-1).tolist(),
            "method": "distinct",
            "levels": 256,
            "expect_index": idx.tolist(),
            "expect_cmap": cmap.tolist(),
        }
    )
    floats = np.linspace(0, 1, 5)
    idx, cmap = kautocolor.autocolor(floats, "grey", levels=5)
    applied = kautocolor.apply(idx, cmap)
    add(
        {
            "id": "kautocolor.grey",
            "op": "kautocolor",
            "dtype": "f64",
            "shape": [5],
            "values": floats.tolist(),
            "method": "grey",
            "levels": 5,
            "expect_index": idx.tolist(),
            "expect_cmap": cmap.tolist(),
            "expect_shape": list(applied.shape),
            "expect_hex": npy_hex(applied),
        }
    )
    add(
        {
            "id": "kautocolor.rainbow",
            "op": "kautocolor_map",
            "n": 5,
            "method": "rainbow",
            "expect": kautocolor.make_map(5, "rainbow").tolist(),
        }
    )

    add(
        {
            "id": "kcat.order",
            "op": "kcat_order",
            "files": {"frame10.viff": "10", "frame2.viff": "2", "frame1.viff": "1"},
            "reverse": False,
            "expect_names": ["frame1.viff", "frame2.viff", "frame10.viff"],
        }
    )
    add(
        {
            "id": "kcat.bounce",
            "op": "kcat_steps",
            "files": ["a", "b", "c"],
            "loops": 2,
            "bounce": True,
            "expect": ["a", "b", "c", "b", "a", "b", "c", "b"],
        }
    )

    add(
        {
            "id": "kgeneric.build",
            "op": "kgeneric_build",
            "template": "sort -o {o1} {i1}",
            "values": {"i1": "in file.txt", "o1": "out.txt"},
            "expect": ["sort", "-o", "out.txt", "in file.txt"],
        }
    )
    add(
        {
            "id": "kgeneric.quotes",
            "op": "kgeneric_build",
            "template": 'echo "a b" {i1}',
            "values": {"i1": "z"},
            "expect": ["echo", "a b", "z"],
        }
    )
    add(
        {
            "id": "kgeneric.missing",
            "op": "kgeneric_err",
            "template": "cat {i1} {i2}",
            "values": {"i1": "x"},
            "expect_error": "unfilled placeholders",
        }
    )

    meta = {
        "name": "kthresh",
        "short_description": "threshold a data object",
        "options": [
            {"flag": "i", "arg": "infile", "required": True, "help": "input"},
            {"flag": "t", "arg": "value", "help": "threshold-value"},
        ],
        "description": ".dangerous leading dot",
        "author": "Synthetic Author",
        "see_also": ["kblur"],
    }
    page = kgenman.generate(meta, date="2026-12-04")
    add({"id": "kgenman.page", "op": "kgenman", "toml": _toml(meta), "date": "2026-12-04", "expect": page})
    blur = '.TH KBLUR 1\n.SH NAME\nkblur, ksmooth \\- blur data\n.SH SYNOPSIS\nkblur\n'
    add(
        {
            "id": "kgenwhatis.scan",
            "op": "kgenwhatis",
            "files": {"man1/kthresh.1": page, "man1/kblur.1": blur, "man1/notes.txt": "ignored"},
            "expect": [
                "kblur (1)            - blur data",
                "ksmooth (1)          - blur data",
                "kthresh (1)          - threshold a data object",
            ],
        }
    )

    files = toolbox_files()
    files["mytb/objects/library/kutil/bin.dat"] = base64.b64encode(b"\x00\xff\xfe").decode()
    files_kind = {k: ("b64" if k.endswith("bin.dat") else "text") for k in files}
    add(
        {
            "id": "kfindobj.names",
            "op": "kfind",
            "files": files,
            "kinds": files_kind,
            "name": "k*",
            "type": "kroutine",
            "expect_names": ["kblur", "kthresh"],
            "expect_code": 0,
        }
    )
    add(
        {
            "id": "kfindobj.miss",
            "op": "kfind",
            "files": files,
            "kinds": files_kind,
            "name": "nope",
            "type": None,
            "expect_names": [],
            "expect_code": 1,
        }
    )
    add(
        {
            "id": "kgentbindex.lines",
            "op": "kindex",
            "files": files,
            "kinds": files_kind,
            "expect": [
                "# type\tname\trelative-path",
                "kroutine\tkblur\tobjects/kroutine/kblur",
                "kroutine\tkthresh\tobjects/kroutine/kthresh",
                "library\tkutil\tobjects/library/kutil",
            ],
        }
    )
    add(
        {
            "id": "kgrepobj.thresh",
            "op": "kgrep",
            "files": files,
            "kinds": files_kind,
            "pattern": "thresh",
            "ignore_case": True,
            "subdir": "src",
            "expect_contains": [
                "mytb/kthresh/src/kthresh.c:1:",
                "mytb/kutil/src/util.c:1:",
            ],
            "expect_absent": ["bin.dat"],
            "expect_code": 0,
        }
    )

    add(
        {
            "id": "kdiffobj.sample",
            "op": "kdiff",
            "a": {"src/x.c": "one\n", "only.txt": "a", "same": "s"},
            "b": {"src/x.c": "two\n", "same": "s"},
            "show_diff": True,
            "expect_only_a": ["only.txt"],
            "expect_only_b": [],
            "expect_changed": ["src/x.c"],
            "expect_same": ["same"],
            "expect_code": 1,
            "expect_diff": kdiffobj.unified(
                _materialise({"src/x.c": "one\n", "only.txt": "a", "same": "s"}),
                _materialise({"src/x.c": "two\n", "same": "s"}),
                "src/x.c",
            )
            if False
            else "",
        }
    )
    # unified() needs real directories. Fill expect_diff properly.
    with tempfile.TemporaryDirectory() as td:
        a = Path(td) / "a"
        b = Path(td) / "b"
        _write_tree(a, {"src/x.c": "one\n", "only.txt": "a", "same": "s"})
        _write_tree(b, {"src/x.c": "two\n", "same": "s"})
        report = kdiffobj.compare(str(a), str(b))
        diff = kdiffobj.unified(str(a), str(b), "src/x.c")
        cases[-1]["expect_only_a"] = report["only_a"]
        cases[-1]["expect_only_b"] = report["only_b"]
        cases[-1]["expect_changed"] = report["changed"]
        cases[-1]["expect_same"] = report["same"]
        cases[-1]["expect_diff"] = diff
        same = kdiffobj.compare(str(b), str(b))
        add(
            {
                "id": "kdiffobj.identical",
                "op": "kdiff",
                "a": {"src/x.c": "two\n", "same": "s"},
                "b": {"src/x.c": "two\n", "same": "s"},
                "show_diff": False,
                "expect_only_a": same["only_a"],
                "expect_only_b": same["only_b"],
                "expect_changed": same["changed"],
                "expect_same": same["same"],
                "expect_code": 0,
                "expect_diff": "",
            }
        )

    usage = capture_cli([])
    help_out = capture_cli(["--help"])
    add({"id": "cli.empty", "op": "cli", "argv0": "visroutine", "args": [], "expect_code": usage["code"], "expect_stdout": usage["stdout"]})
    add(
        {
            "id": "cli.help",
            "op": "cli",
            "argv0": "visroutine",
            "args": ["--help"],
            "expect_code": help_out["code"],
            "expect_stdout": help_out["stdout"],
        }
    )

    doc = {
        "copyright": "Copyright 2026 Roy Woods",
        "track": "Track: public (clean-room, from manuals)",
        "source_commit": source_commit(),
        "cases": cases,
    }
    return doc


def _savetxt(arr: np.ndarray) -> str:
    buf = io.StringIO()
    np.savetxt(buf, arr, delimiter=",")
    return buf.getvalue()


def _toml(meta: dict) -> str:
    lines = [
        f'name = "{meta["name"]}"',
        f'short_description = "{meta["short_description"]}"',
        f'description = "{meta["description"]}"',
        f'author = "{meta["author"]}"',
        "see_also = [" + ", ".join(f'"{s}"' for s in meta["see_also"]) + "]",
    ]
    for opt in meta["options"]:
        lines.append("[[options]]")
        lines.append(f'flag = "{opt["flag"]}"')
        if "arg" in opt:
            lines.append(f'arg = "{opt["arg"]}"')
        if opt.get("required"):
            lines.append("required = true")
        lines.append(f'help = "{opt["help"]}"')
    return "\n".join(lines) + "\n"


def _materialise(files: dict[str, str]) -> str:
    return ""


def _write_tree(root: Path, files: dict[str, str]) -> None:
    for rel, body in files.items():
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(body)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    doc = build()
    text = json.dumps(doc, indent=2) + "\n"
    if args.check:
        current = OUT.read_text() if OUT.exists() else ""
        if current != text:
            print("goldens are stale; run rust/scripts/gen_goldens.py", file=sys.stderr)
            return 1
        print(f"goldens match Python at {doc['source_commit']} ({len(doc['cases'])} cases)")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text)
    print(f"wrote {OUT} ({len(doc['cases'])} cases) from {doc['source_commit']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
