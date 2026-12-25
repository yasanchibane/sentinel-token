// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Dark RS-Key palette shared with the landing page, demo and desktop emulator.
//! Solid tints keep antialiased edges matched to the RGB565 panel.

use embedded_graphics::pixelcolor::Rgb565;

/// 8-bit `#rrggbb` → `Rgb565`, evaluated at compile time so every token stays a
/// `const` the renderer reads directly.
const fn rgb(r: u8, g: u8, b: u8) -> Rgb565 {
    Rgb565::new(r >> 3, g >> 2, b >> 3)
}

// The flash row templates and drawing primitives share these surface colors.
// Match channel steps at low brightness to avoid a green cast in RGB565.
pub(super) const PANEL_RGB: [u8; 3] = [0x18, 0x18, 0x18];
pub(super) const SURFACE_RGB: [u8; 3] = [0x20, 0x21, 0x21];
pub(super) const KEY_RGB: [u8; 3] = [0x28, 0x29, 0x29];

const fn surface([r, g, b]: [u8; 3]) -> Rgb565 {
    rgb(r, g, b)
}

pub const BG: Rgb565 = surface(PANEL_RGB);
pub const SURFACE: Rgb565 = surface(SURFACE_RGB);
pub const KEY_BG: Rgb565 = surface(KEY_RGB);
pub const KEY_DARK: Rgb565 = rgb(0x10, 0x10, 0x10);
pub const CHIP: Rgb565 = rgb(0x38, 0x38, 0x38);
pub const BORDER_CARD: Rgb565 = rgb(0x42, 0x42, 0x42);
pub const DIVIDER: Rgb565 = rgb(0x34, 0x35, 0x35);
pub const BORDER_KEY: Rgb565 = BORDER_CARD;

// Text
pub const TEXT: Rgb565 = rgb(0xE7, 0xE8, 0xE5);
pub const TEXT_2: Rgb565 = rgb(0xC5, 0xC9, 0xC6);
pub const MUTED: Rgb565 = rgb(0xA9, 0xAD, 0xAA);
pub const GREY: Rgb565 = rgb(0x9E, 0xA6, 0xA3);
pub const FAINT: Rgb565 = rgb(0x90, 0x95, 0x90);
pub const CAPTION: Rgb565 = rgb(0x83, 0x8B, 0x89);

pub(super) const LOGO_BLUE: Rgb565 = rgb(0x00, 0x76, 0xFB);

// Actions
pub const ACCENT: Rgb565 = rgb(0x8D, 0xB9, 0xDC);
pub const ACCENT_FILL: Rgb565 = ACCENT;
pub const ACCENT_TEXT: Rgb565 = rgb(0xB4, 0xDB, 0xFA);
pub const ON_ACTION: Rgb565 = KEY_DARK;
pub const TINT_BLUE: Rgb565 = rgb(0x25, 0x33, 0x3E);
pub const BADGE_BLUE: Rgb565 = rgb(0x35, 0x52, 0x6A);
pub const BORDER_FIELD: Rgb565 = rgb(0x55, 0x78, 0x91);
pub const BORDER_UPDATE: Rgb565 = BORDER_FIELD;
pub const HOLD_ON_BLUE: Rgb565 = rgb(0xC1, 0xE1, 0xFA);

// Status and destructive actions
pub const DANGER: Rgb565 = rgb(0xE2, 0x9B, 0x99);
pub const DANGER_FILL: Rgb565 = DANGER;
pub const DANGER_BG: Rgb565 = rgb(0x38, 0x2A, 0x29);
pub const DANGER_BORDER: Rgb565 = rgb(0x8D, 0x56, 0x54);
pub const HOLD_ON_RED: Rgb565 = rgb(0xFF, 0xCE, 0xCA);
pub const WARN: Rgb565 = rgb(0xDF, 0xB4, 0x6B);
pub const WARN_BG: Rgb565 = rgb(0x33, 0x2D, 0x23);
pub const WARN_BORDER: Rgb565 = rgb(0x66, 0x51, 0x31);
pub const SUCCESS: Rgb565 = rgb(0x8B, 0xC2, 0x9E);
pub const OK: Rgb565 = SUCCESS;
pub const SUCCESS_BG: Rgb565 = rgb(0x23, 0x33, 0x2A);

pub const PANEL_BG: Rgb565 = BG;
pub const ROW_BG: Rgb565 = SURFACE;
pub const NAV_BG: Rgb565 = SURFACE;
pub const KEY_BORDER: Rgb565 = BORDER_KEY;
pub const APPROVE: Rgb565 = ACCENT_FILL;
pub const DENY: Rgb565 = DANGER;
pub const NAV_INACTIVE: Rgb565 = MUTED;
pub const HAIRLINE: Rgb565 = DIVIDER;

#[cfg(test)]
#[path = "theme_tests.rs"]
mod tests;
