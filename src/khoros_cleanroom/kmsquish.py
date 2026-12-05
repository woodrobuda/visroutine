# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Sources: D3 (Khoros 2 Datamanip toolbox operator table, "Map Operators"),
#          D9 (Khoros 2.0.2 general FAQ, datamanip operator list).
# Spec: docs/cleanroom/kmsquish.md
"""kmsquish: reduce a multi-column map to a single column.

D3/D9 describe the operator only as collapsing a map to one column using a
mean, a root-mean-square or a maximum. Everything else here (orientation,
option names, NaN handling) is INFERRED and documented in the spec.
"""

from __future__ import annotations

import argparse
import sys

import numpy as np

METHODS = ("ave", "rms", "max")


def squish(map_data, method: str = "ave", *, absolute: bool = False) -> np.ndarray:
    """Collapse a 2-D map (entries x columns) to an (entries x 1) array."""
    arr = np.asarray(map_data)
    if arr.ndim == 1:
        arr = arr[:, None]
    if arr.ndim != 2:
        raise ValueError("map must be 1-D or 2-D (entries x columns)")
    if arr.shape[1] == 0:
        raise ValueError("map has no columns")
    if method not in METHODS:
        raise ValueError(f"method must be one of {METHODS}")
    work = arr.astype(np.float64)
    if method == "ave":
        out = work.mean(axis=1)
    elif method == "rms":
        out = np.sqrt((work * work).mean(axis=1))
    else:
        out = (np.abs(work) if absolute else work).max(axis=1)
    return out[:, None]


def _load(path: str) -> np.ndarray:
    if path.endswith(".npy"):
        return np.load(path, allow_pickle=False)
    return np.loadtxt(path, delimiter=",", ndmin=2)


def _save(path: str, arr: np.ndarray) -> None:
    if path.endswith(".npy"):
        np.save(path, arr, allow_pickle=False)
    else:
        np.savetxt(path, arr, delimiter=",")


def main(argv=None) -> int:
    p = argparse.ArgumentParser(prog="kmsquish", description="Collapse a map to one column.")
    p.add_argument("-i", dest="input", required=True, help="input map (.npy or CSV)")
    p.add_argument("-o", dest="output", required=True, help="output map (.npy or CSV)")
    p.add_argument("-method", choices=METHODS, default="ave")
    p.add_argument("-abs", action="store_true", help="use magnitudes for the max method")
    a = p.parse_args(argv)
    _save(a.output, squish(_load(a.input), a.method, absolute=a.abs))
    return 0


if __name__ == "__main__":
    sys.exit(main())
