# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: none; this is the repository's clean-room policy check.
"""Fail if any repo file lacks the public-track tag or points at the
private source-derived track."""

import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[1]
TAG = "Track: " + "public (clean-room, from manuals)"
# Built by concatenation so this file does not itself contain the strings.
FORBIDDEN = ["_scratch" + "/khoros-src", "khoros_geom" + "/ktools", "khoros-src" + "/"]
EXEMPT = {"LICENSE"}  # verbatim Apache-2.0 text; must not be edited


def repo_files():
    try:
        out = subprocess.run(["git", "ls-files", "-co", "--exclude-standard"], cwd=ROOT,
                             capture_output=True, text=True, check=True).stdout.split()
        return [ROOT / p for p in out]
    except (OSError, subprocess.CalledProcessError):
        return [p for p in ROOT.rglob("*") if p.is_file() and ".git" not in p.parts]


def test_every_file_is_tagged_public_track():
    missing = [str(p.relative_to(ROOT)) for p in repo_files()
               if p.name not in EXEMPT and p.is_file() and TAG not in p.read_text(errors="replace")]
    assert not missing, f"files missing the '{TAG}' header: {missing}"


def test_no_reference_to_private_track():
    bad = [str(p.relative_to(ROOT)) for p in repo_files() if p.is_file()
           and any(f in p.read_text(errors="replace") for f in FORBIDDEN)]
    assert not bad, f"files referencing the private source-derived track: {bad}"


def test_every_module_cites_sources():
    for p in (ROOT / "src" / "khoros_cleanroom").glob("*.py"):
        head = "".join(p.read_text().splitlines(True)[:12])
        assert "# Sources:" in head, p.name
