<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# ipostscr (clean-room spec)

Sources: D6, D9, D12 (see CLEANROOM_PROVENANCE.md). Fidelity: close match (PostScript output defined by D12); page geometry defaults INFERRED.
Spec and code were written in the same session from the documents listed only; no Khoros source code was consulted.

## What the documents say (paraphrased)
- D6 (Image toolbox table, Input/Output > Hardcopy Output) lists ipostscr as the operator that turns an image into PostScript.
- D9 lists Encapsulated PostScript as an output-only format of the 2.x data services.
- D12 (PostScript Language Reference) defines the `image` and `colorimage` operators, the image matrix, `readhexstring`, and the DSC 3.0 / EPSF 3.0 header comments (`%!PS-Adobe-3.0 EPSF-3.0`, `%%BoundingBox`).

## Behaviour implemented
- Input: gray `(h, w)` or colour `(h, w, 3)` array. Non-uint8 data is scaled linearly to 0-255; `-invert` flips it.
- Output: EPS by default (no `showpage`), or a one-page PostScript document with `-ps`.
- Size: `-w`/`-h` in inches; if only one is given the aspect ratio is kept; if neither, 1 pixel = 1 point. `-x`/`-y` offsets in inches.
- The first image row is drawn at the top of the picture.
- INFERRED: flag names, default size and the absence of margins/titles; the original layout is not documented publicly.
