<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Desktop assets

The desktop loads these files from the executable. It needs no web
server, system font installation or network connection.

- Geist (450 and 600) and Geist Mono (450) are static TrueType
  instances of the RS-Key landing page's variable WOFF2 fonts. Use
  FontTools to instantiate the `wght` axis and clear the web font
  flavor. Keep both upstream SIL OFL 1.1 notices with the fonts.
- `mark.rgba` is the 128 × 128 RGBA rendering of the RS-Key SVG mark.
- `boards.zip` contains the three local RS-Key desktop models and
  their two orthographic views. Each model (`lcd`, `one`, `pico`)
  starts with little-endian 32-bit vertex and triangle counts.
  Vertices are signed 16-bit XYZ coordinates in units of 1/500 mm.
  Each face stores three 16-bit vertex indices and four color bytes.
  The adjacent `.rgba` and `Back.rgba` entries are straight-alpha
  textures. See [the renderer](../board/model.rs) for sizes and units.

The live RGB565 frame and LED preview are drawn separately. The
artwork contains no recorded session or device data.
