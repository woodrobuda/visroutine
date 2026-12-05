# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D5 (Khoros 2 Envision toolbox table, "Color Map Display &
#          Manipulation": colours a data object automatically by changing its
#          colour map). Method names and maps are INFERRED (see spec).
# Spec: docs/cleanroom/kautocolor.md
"""kautocolor: attach an automatically generated colour map to data."""

from __future__ import annotations

import argparse
import colorsys
import sys

import numpy as np

METHODS = ("grey", "rainbow", "distinct")


def make_map(n: int, method: str) -> np.ndarray:
    if n < 1:
        raise ValueError("need at least one colour")
    if method == "grey":
        v = np.linspace(0, 255, n)
        return np.stack([v, v, v], axis=1).round().astype(np.uint8)
    if method == "rainbow":
        hues = np.linspace(0.0, 0.75, n)
    elif method == "distinct":
        golden = 0.618033988749895
        hues = (np.arange(n) * golden) % 1.0
    else:
        raise ValueError(f"method must be one of {METHODS}")
    rgb = [colorsys.hsv_to_rgb(h, 1.0, 1.0) for h in hues]
    return (np.asarray(rgb) * 255).round().astype(np.uint8)


def autocolor(data, method: str = "rainbow", levels: int = 256):
    """Return (index_array, colour_map). Integer data with few values is
    mapped one colour per value; other data is quantised into *levels* bins."""
    arr = np.asarray(data)
    if arr.size == 0:
        raise ValueError("data is empty")
    if np.issubdtype(arr.dtype, np.integer):
        uniq = np.unique(arr)
        if uniq.size <= levels:
            idx = np.searchsorted(uniq, arr)
            return idx.astype(np.int32), make_map(uniq.size, method)
    work = arr.astype(np.float64)
    lo, hi = float(np.nanmin(work)), float(np.nanmax(work))
    span = hi - lo if hi > lo else 1.0
    idx = np.clip(((np.nan_to_num(work, nan=lo) - lo) / span * (levels - 1)).round(), 0, levels - 1)
    return idx.astype(np.int32), make_map(levels, method)


def apply(index, cmap) -> np.ndarray:
    return np.asarray(cmap)[np.asarray(index)]


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kautocolor", description="Colour data with an automatic colour map.")
    p.add_argument("-i", dest="input", required=True, help="input .npy")
    p.add_argument("-o", dest="output", required=True, help="output RGB .npy")
    p.add_argument("-method", choices=METHODS, default="rainbow")
    p.add_argument("-levels", type=int, default=256)
    a = p.parse_args(argv)
    idx, cmap = autocolor(np.load(a.input, allow_pickle=False), a.method, a.levels)
    np.save(a.output, apply(idx, cmap), allow_pickle=False)
    return 0


if __name__ == "__main__":
    sys.exit(main())
