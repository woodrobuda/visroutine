# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Synthetic inputs written from docs/cleanroom specs only.
import sys

import pytest

from khoros_cleanroom import cli, kcat, kdiffobj, kfindobj, kgeneric, kgenman, kgentbindex, kgenwhatis, kgrepobj
from khoros_cleanroom.mkproto import find_prototypes


def test_mkproto_ansi_kr_static():
    src = (
        '#include <x.h>\n/* int fake(int) { */\nstatic int helper(int a) { return a; }\n'
        'char *dup_str(const char *s, size_t n)\n{ char *t = "{"; return 0; }\n'
        'int old(a, p, q)\nint a;\nchar *p, q[10];\n{ if (a) { return 1; } return 0; }\n'
        'void noargs() { }\nstruct pt { int x; };\nint table[3] = {1, 2, 3};\n'
        'extern int g(size_t);\nunsigned long count(unsigned int x, struct pt *v) { return x; }\n'
    )
    assert find_prototypes(src) == [
        "char *dup_str(const char *s, size_t n);",
        "int old(int a, char *p, char q[10]);",
        "void noargs(void);",
        "unsigned long count(unsigned int x, struct pt *v);",
    ]
    assert "static int helper(int a);" in find_prototypes(src, include_static=True)


def _toolbox(tmp_path):
    tb = tmp_path / "mytb"
    for otype, name, files in [
        ("kroutine", "kthresh", {"src/kthresh.c": "int main(void) { return THRESH; }\n", "uis/kthresh.pane": "-F 4.2\n"}),
        ("kroutine", "kblur", {"src/kblur.c": "int main(void) { return 0; }\n"}),
        ("library", "kutil", {"src/util.c": "/* THRESH helper */\n", "bin.dat": b"\x00\xff\xfe"}),
    ]:
        base = tb / "objects" / otype / name
        for rel, body in files.items():
            p = base / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            (p.write_bytes if isinstance(body, bytes) else p.write_text)(body)
    (tb / "repos").mkdir()
    return tb


def test_kfindobj_and_index(tmp_path, capsys):
    tb = _toolbox(tmp_path)
    assert kfindobj.main(["-tb", str(tb), "-name", "k*", "-type", "kroutine"]) == 0
    out = capsys.readouterr().out.splitlines()
    assert [ln.split("\t")[2] for ln in out] == ["kblur", "kthresh"]
    assert kfindobj.main(["-tb", str(tb), "-name", "nope"]) == 1
    lines = kgentbindex.index_lines(str(tb))
    assert lines[1:] == ["kroutine\tkblur\tobjects/kroutine/kblur", "kroutine\tkthresh\tobjects/kroutine/kthresh",
                         "library\tkutil\tobjects/library/kutil"]


def test_kgrepobj(tmp_path, capsys):
    tb = _toolbox(tmp_path)
    assert kgrepobj.main(["thresh", "-i", "-tb", str(tb), "-subdir", "src"]) == 0
    out = capsys.readouterr().out
    assert "mytb/kthresh/src/kthresh.c:1:" in out and "mytb/kutil/src/util.c:1:" in out
    assert "bin.dat" not in out


def test_kdiffobj(tmp_path, capsys):
    a, b = tmp_path / "a", tmp_path / "b"
    (a / "src").mkdir(parents=True)
    (b / "src").mkdir(parents=True)
    (a / "src/x.c").write_text("one\n")
    (b / "src/x.c").write_text("two\n")
    (a / "only.txt").write_text("a")
    (b / "same").write_text("s")
    (a / "same").write_text("s")
    r = kdiffobj.compare(str(a), str(b))
    assert r == {"only_a": ["only.txt"], "only_b": [], "changed": ["src/x.c"], "same": ["same"]}
    assert kdiffobj.main([str(a), str(b), "-diff"]) == 1
    assert "-one" in capsys.readouterr().out
    assert kdiffobj.main([str(b), str(b)]) == 0


def test_kgenman_and_kgenwhatis_roundtrip(tmp_path):
    meta = {"name": "kthresh", "short_description": "threshold a data object",
            "options": [{"flag": "i", "arg": "infile", "required": True, "help": "input"},
                        {"flag": "t", "arg": "value", "help": "threshold-value"}],
            "description": ".dangerous leading dot", "author": "Synthetic Author", "see_also": ["kblur"]}
    page = kgenman.generate(meta, date="2026-12-04")
    assert page.startswith('.TH KTHRESH 1 "2026-12-04"')
    assert "kthresh \\- threshold a data object" in page
    assert "\\&.dangerous" in page and "[\\fB\\-t\\fR \\fIvalue\\fR]" in page
    man1 = tmp_path / "man1"
    man1.mkdir()
    (man1 / "kthresh.1").write_text(page)
    (man1 / "kblur.1").write_text(".TH KBLUR 1\n.SH NAME\nkblur, ksmooth \\- blur data\n.SH SYNOPSIS\nkblur\n")
    (man1 / "notes.txt").write_text("ignored")
    assert kgenwhatis.scan([str(tmp_path)]) == [
        "kblur (1)            - blur data",
        "ksmooth (1)          - blur data",
        "kthresh (1)          - threshold a data object",
    ]


def test_kcat_sequence(tmp_path, capsys):
    for n in (10, 2, 1):
        (tmp_path / f"frame{n}.viff").write_text(str(n))
    seq = kcat.sequence([str(tmp_path / "frame*.viff")])
    assert [p.rsplit("/", 1)[1] for p in seq] == ["frame1.viff", "frame2.viff", "frame10.viff"]
    assert list(kcat.steps(["a", "b", "c"], loops=2, bounce=True)) == ["a", "b", "c", "b"] * 2
    out = tmp_path / "cur"
    assert kcat.main([str(tmp_path / "frame*.viff"), "-reverse", "-o", str(out)]) == 0
    assert out.read_text() == "1"


def test_kgeneric(tmp_path):
    cmd = kgeneric.build_command("sort -o {o1} {i1}", {"i1": "in file.txt", "o1": "out.txt"})
    assert cmd == ["sort", "-o", "out.txt", "in file.txt"]
    with pytest.raises(ValueError):
        kgeneric.build_command("cat {i1} {i2}", {"i1": "x"})
    src = tmp_path / "in.txt"
    src.write_text("b\na\n")
    dst = tmp_path / "out.txt"
    tmpl = f'"{sys.executable}" -c "import sys; open(sys.argv[2],\'w\').write(\'\'.join(sorted(open(sys.argv[1]))))" {{i1}} {{o1}}'
    assert kgeneric.run(tmpl, {"i1": str(src), "o1": str(dst)}) == 0
    assert dst.read_text() == "a\nb\n"


def test_cli_dispatch(capsys):
    assert cli.main([]) == 2
    assert cli.main(["--help"]) == 0
    assert "kmsquish" in capsys.readouterr().out
