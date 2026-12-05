# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
# Track: public (clean-room, from manuals)
# Synthetic inputs written from docs/cleanroom specs only.
import io
import struct

import numpy as np
import pytest

from khoros_cleanroom import ipostscr, kautocolor, kgdbm_dump, kmsquish


def test_kmsquish_methods():
    m = np.array([[1.0, 3.0], [-4.0, 2.0], [0.0, 0.0]])
    assert kmsquish.squish(m, "ave").ravel().tolist() == [2.0, -1.0, 0.0]
    assert np.allclose(kmsquish.squish(m, "rms").ravel(), [np.sqrt(5), np.sqrt(10), 0])
    assert kmsquish.squish(m, "max").ravel().tolist() == [3.0, 2.0, 0.0]
    assert kmsquish.squish(m, "max", absolute=True).ravel().tolist() == [3.0, 4.0, 0.0]
    assert kmsquish.squish(m).shape == (3, 1)


def test_kmsquish_errors_and_cli(tmp_path):
    with pytest.raises(ValueError):
        kmsquish.squish(np.zeros((2, 2)), "median")
    src = tmp_path / "m.npy"
    np.save(src, np.array([[1.0, 2.0, 3.0]]))
    out = tmp_path / "o.npy"
    assert kmsquish.main(["-i", str(src), "-o", str(out), "-method", "max"]) == 0
    assert np.load(out).tolist() == [[3.0]]


def test_ipostscr_gray_eps():
    img = np.arange(12, dtype=np.uint8).reshape(3, 4)
    buf = io.StringIO()
    bbox = ipostscr.write_postscript(img, buf, width_in=2.0)
    text = buf.getvalue()
    assert text.startswith("%!PS-Adobe-3.0 EPSF-3.0\n")
    assert bbox == (0, 0, 144, 108)
    assert "%%BoundingBox: 0 0 144 108" in text
    assert "\nimage\n" in text and "showpage" not in text
    assert "000102030405060708090a0b" in text.replace("\n", "")
    assert text.rstrip().endswith("%%EOF")


def test_ipostscr_colour_page_and_scaling():
    img = np.zeros((2, 2, 3))
    img[0, 0] = [1.0, 0.5, 0.0]
    buf = io.StringIO()
    ipostscr.write_postscript(img, buf, eps=False, invert=True)
    t = buf.getvalue()
    assert t.startswith("%!PS-Adobe-3.0\n") and "colorimage" in t and "showpage" in t
    data = ipostscr.to_bytes(img)
    assert data.dtype == np.uint8 and data.max() == 255
    with pytest.raises(ValueError):
        ipostscr.to_bytes(np.zeros((2, 2, 2)))


def test_kautocolor_integer_labels_and_float():
    idx, cmap = kautocolor.autocolor(np.array([[5, 7], [7, 9]]), "distinct")
    assert idx.tolist() == [[0, 1], [1, 2]] and cmap.shape == (3, 3)
    assert len({tuple(c) for c in cmap}) == 3
    idx2, cmap2 = kautocolor.autocolor(np.linspace(0, 1, 5), "grey", levels=5)
    assert idx2.tolist() == [0, 1, 2, 3, 4] and cmap2[0].tolist() == [0, 0, 0] and cmap2[-1].tolist() == [255] * 3
    assert kautocolor.apply(idx2, cmap2).shape == (5, 3)


def test_kgdbm_key_and_attribute_decoding():
    assert kgdbm_dump.parse_key(b"value::") == ("value", "", "segment-data")
    assert kgdbm_dump.parse_key(b"value:size:") == ("value", "size", "attribute")
    assert kgdbm_dump.parse_key(b":date:") == ("", "date", "global-attribute")
    assert kgdbm_dump.parse_key(b"junk")[2] == "other"
    rec = struct.pack(">iii", 4, 1, 2) + b"\x00\x00\x00\x08\x00\x00\x00\x09"
    db = {b"value:size:": rec, b"value::": b"\x01\x02", b":date:": struct.pack(">iii", 1, 1, 3) + b"abc"}
    out = kgdbm_dump.format_dump(kgdbm_dump.entries(db))
    assert "value:size:\tattribute type=4 args=1 per_arg=2 bytes=8" in out
    assert "value::\tsegment-data bytes=2 data=0102" in out
    assert out.splitlines()[0].startswith(":date:")
    little = kgdbm_dump.decode_attribute(struct.pack("<iii", 4, 1, 2), "<")
    assert (little.data_type, little.num_args, little.values_per_arg) == (4, 1, 2)
    assert kgdbm_dump.decode_attribute(b"short") is None
