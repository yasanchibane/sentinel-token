// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn desktop_preserves_every_panel_colour() {
    let bytes: Vec<_> = (0..=u16::MAX)
        .cycle()
        .take(panel::WIDTH * panel::HEIGHT)
        .flat_map(u16::to_be_bytes)
        .collect();
    let frame = image(&bytes);
    for (color, word) in frame.pixels.iter().zip((0..=u16::MAX).cycle()) {
        let r = u16::from(color.r() >> 3);
        let g = u16::from(color.g() >> 2);
        let b = u16::from(color.b() >> 3);
        assert_eq!((r << 11) | (g << 5) | b, word);
    }
}
