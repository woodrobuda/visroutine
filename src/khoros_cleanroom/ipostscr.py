# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D6 (Khoros 2 Image toolbox table, "Input/Output > Hardcopy Output"),
#          D9 (Khoros 2.0.2 general FAQ: EPS listed as an output-only format),
#          D12 (Adobe PostScript Language Reference, 3rd ed.: image, colorimage,
#               DSC 3.0 and EPSF 3.0 conventions).
# Spec: docs/cleanroom/ipostscr.md
"""ipostscr: write an image array as PostScript / Encapsulated PostScript."""

from __future__ import annotations

import argparse
import sys
from typing import TextIO

import numpy as np

POINTS_PER_INCH = 72.0


def to_bytes(image, *, invert: bool = False) -> np.ndarray:
    """Scale an image to uint8. Gray: (h, w). Colour: (h, w, 3)."""
    arr = np.asarray(image)
    if arr.ndim == 3 and arr.shape[2] == 1:
        arr = arr[:, :, 0]
    if not (arr.ndim == 2 or (arr.ndim == 3 and arr.shape[2] == 3)):
        raise ValueError("image must be (h, w) gray or (h, w, 3) colour")
    if arr.size == 0:
        raise ValueError("image is empty")
    if arr.dtype == np.uint8:
        out = arr.copy()
    else:
        work = arr.astype(np.float64)
        lo, hi = float(np.nanmin(work)), float(np.nanmax(work))
        span = hi - lo if hi > lo else 1.0
        out = np.clip(np.round((np.nan_to_num(work, nan=lo) - lo) / span * 255.0), 0, 255).astype(np.uint8)
    if invert:
        out = 255 - out
    return out


def write_postscript(
    image,
    fp: TextIO,
    *,
    width_in: float | None = None,
    height_in: float | None = None,
    x_off_in: float = 0.0,
    y_off_in: float = 0.0,
    eps: bool = True,
    invert: bool = False,
    title: str = "ipostscr output",
) -> tuple[int, int, int, int]:
    """Write the image; returns the bounding box in points."""
    data = to_bytes(image, invert=invert)
    rows, cols = data.shape[0], data.shape[1]
    colour = data.ndim == 3
    if width_in is None and height_in is None:
        width_in = cols / POINTS_PER_INCH
        height_in = rows / POINTS_PER_INCH
    elif width_in is None:
        width_in = height_in * cols / rows
    elif height_in is None:
        height_in = width_in * rows / cols
    if width_in <= 0 or height_in <= 0:
        raise ValueError("width and height must be positive")
    wpt, hpt = width_in * POINTS_PER_INCH, height_in * POINTS_PER_INCH
    xpt, ypt = x_off_in * POINTS_PER_INCH, y_off_in * POINTS_PER_INCH
    bbox = (int(np.floor(xpt)), int(np.floor(ypt)), int(np.ceil(xpt + wpt)), int(np.ceil(ypt + hpt)))
    header = "%!PS-Adobe-3.0 EPSF-3.0" if eps else "%!PS-Adobe-3.0"
    w = fp.write
    w(header + "\n")
    w("%%Creator: khoros-cleanroom ipostscr\n")
    w(f"%%Title: {title.replace(chr(10), ' ')}\n")
    w("%%BoundingBox: {} {} {} {}\n".format(*bbox))
    w("%%Pages: 1\n%%EndComments\n%%Page: 1 1\n")
    w("gsave\n")
    w(f"{xpt:.3f} {ypt:.3f} translate\n{wpt:.3f} {hpt:.3f} scale\n")
    rowbytes = cols * (3 if colour else 1)
    w(f"/rowstr {rowbytes} string def\n")
    # Image space: first data row is the top of the picture.
    matrix = f"[{cols} 0 0 -{rows} 0 {rows}]"
    if colour:
        w(f"{cols} {rows} 8 {matrix}\n{{currentfile rowstr readhexstring pop}}\nfalse 3 colorimage\n")
    else:
        w(f"{cols} {rows} 8 {matrix}\n{{currentfile rowstr readhexstring pop}}\nimage\n")
    flat = data.reshape(rows, -1)
    for r in range(rows):
        hexrow = flat[r].tobytes().hex()
        for k in range(0, len(hexrow), 72):
            w(hexrow[k : k + 72] + "\n")
    w("grestore\n")
    if not eps:
        w("showpage\n")
    w("%%Trailer\n%%EOF\n")
    return bbox


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="ipostscr", description="Image to PostScript.", add_help=False)
    p.add_argument("-i", dest="input", required=True, help="input image (.npy, or PNG/PGM if Pillow is installed)")
    p.add_argument("-o", dest="output", required=True)
    p.add_argument("-w", dest="width", type=float, help="width in inches")
    p.add_argument("-h", dest="height", type=float, help="height in inches")
    p.add_argument("-x", dest="xoff", type=float, default=0.0, help="x offset in inches")
    p.add_argument("-y", dest="yoff", type=float, default=0.0, help="y offset in inches")
    p.add_argument("-ps", action="store_true", help="plain PostScript page instead of EPS")
    p.add_argument("-invert", action="store_true")
    p.add_argument("--help", action="help")
    a = p.parse_args(argv)
    if a.input.endswith(".npy"):
        img = np.load(a.input, allow_pickle=False)
    else:
        try:
            from PIL import Image  # optional dependency
        except ImportError as exc:  # pragma: no cover
            raise SystemExit("non-.npy input needs Pillow installed") from exc
        img = np.asarray(Image.open(a.input))
    with open(a.output, "w", encoding="ascii") as fp:
        write_postscript(img, fp, width_in=a.width, height_in=a.height, x_off_in=a.xoff,
                         y_off_in=a.yoff, eps=not a.ps, invert=a.invert)
    return 0


if __name__ == "__main__":
    sys.exit(main())
