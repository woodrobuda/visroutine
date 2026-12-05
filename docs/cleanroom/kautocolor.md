<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# kautocolor (clean-room spec)

Sources: D5 (see CLEANROOM_PROVENANCE.md). Fidelity: rough: purpose from D5, method INFERRED.
Spec and code were written in the same session from the documents listed only; no Khoros source code was consulted.

## What the documents say (paraphrased)
- D5 (Envision toolbox table, Colour Map Display & Manipulation) lists kautocolor as an operator that colours a data object automatically by adjusting its colour map.

## Behaviour implemented (INFERRED)
- Integer data with at most `-levels` distinct values gets one colour per value; other data is linearly quantised into `-levels` bins.
- Colour maps: `grey` ramp, `rainbow` (hue sweep red to violet), `distinct` (golden-ratio hue spacing so neighbouring labels differ).
- Output is the RGB image. The original X11 colour-cell behaviour is not reproduced.
