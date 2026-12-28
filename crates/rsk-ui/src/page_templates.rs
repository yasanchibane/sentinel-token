// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Exact raster rows for fixed page surfaces, stored in XIP flash.

use crate::{PANEL_W, theme};

const ROW_BYTES: usize = PANEL_W as usize * 2;

const fn rgb565([r, g, b]: [u8; 3]) -> u16 {
    ((r as u16 >> 3) << 11) | ((g as u16 >> 2) << 5) | (b as u16 >> 3)
}

const fn solid_row(color: u16) -> [u8; ROW_BYTES] {
    let mut row = [0; ROW_BYTES];
    let bytes = color.to_be_bytes();
    let mut offset = 0;
    while offset < ROW_BYTES {
        row[offset] = bytes[0];
        row[offset + 1] = bytes[1];
        offset += 2;
    }
    row
}

const PANEL_BG: u16 = rgb565(theme::PANEL_RGB);
const SURFACE: u16 = rgb565(theme::SURFACE_RGB);
const KEY_BG: u16 = rgb565(theme::KEY_RGB);
const LIGHT_PANEL_BG: u16 = rgb565(theme::LIGHT_PANEL_RGB);
const LIGHT_SURFACE: u16 = rgb565(theme::LIGHT_SURFACE_RGB);
const LIGHT_KEY_BG: u16 = rgb565(theme::LIGHT_KEY_RGB);

static PANEL_BG_ROW: [u8; ROW_BYTES] = solid_row(PANEL_BG);
static SURFACE_ROW: [u8; ROW_BYTES] = solid_row(SURFACE);
static KEY_BG_ROW: [u8; ROW_BYTES] = solid_row(KEY_BG);
static LIGHT_PANEL_BG_ROW: [u8; ROW_BYTES] = solid_row(LIGHT_PANEL_BG);
static LIGHT_SURFACE_ROW: [u8; ROW_BYTES] = solid_row(LIGHT_SURFACE);
static LIGHT_KEY_BG_ROW: [u8; ROW_BYTES] = solid_row(LIGHT_KEY_BG);

/// Return the exact pre-rasterized row for a fixed page surface.
pub(crate) fn row(color: u16) -> Option<&'static [u8; ROW_BYTES]> {
    match color {
        PANEL_BG => Some(&PANEL_BG_ROW),
        SURFACE => Some(&SURFACE_ROW),
        KEY_BG => Some(&KEY_BG_ROW),
        LIGHT_PANEL_BG => Some(&LIGHT_PANEL_BG_ROW),
        LIGHT_SURFACE => Some(&LIGHT_SURFACE_ROW),
        LIGHT_KEY_BG => Some(&LIGHT_KEY_BG_ROW),
        _ => None,
    }
}

#[cfg(test)]
#[path = "page_templates_tests.rs"]
mod tests;
