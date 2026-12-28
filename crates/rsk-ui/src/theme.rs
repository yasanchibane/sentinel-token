// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! RS-Key display palettes. Resolve roles before blending glyph and shape edges.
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
pub(super) const LIGHT_PANEL_RGB: [u8; 3] = [240, 248, 255];
pub(super) const LIGHT_SURFACE_RGB: [u8; 3] = [255, 255, 255];
pub(super) const LIGHT_KEY_RGB: [u8; 3] = [232, 239, 248];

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

/// The display task is the sole painter on a board. Hosts also draw independent
/// reference frames on other threads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Theme {
    #[default]
    Dark,
    Light,
    Mocha,
    Nord,
    Gruvbox,
    TokyoNight,
    RosePine,
    Solarized,
    Tomorrow,
    Custom,
}

mod palettes;

#[cfg(any(test, all(feature = "std", not(target_os = "none"))))]
std::thread_local! {
    static CURRENT: core::cell::Cell<Theme> = const { core::cell::Cell::new(Theme::Dark) };
}
#[cfg(not(any(test, all(feature = "std", not(target_os = "none")))))]
static CURRENT: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);

impl Theme {
    // This order is persisted in EF_DISPLAY. Append new IDs only.
    pub const ALL: [Self; 10] = [
        Self::Dark,
        Self::Light,
        Self::Mocha,
        Self::Nord,
        Self::Gruvbox,
        Self::TokyoNight,
        Self::RosePine,
        Self::Solarized,
        Self::Tomorrow,
        Self::Custom,
    ];

    pub(crate) fn from_id(id: u8) -> Self {
        Self::ALL.get(usize::from(id)).copied().unwrap_or_default()
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "RS-Key Dark",
            Self::Light => "RS-Key Light",
            Self::Mocha => "Mocha",
            Self::Nord => "Nord",
            Self::Gruvbox => "Gruvbox",
            Self::TokyoNight => "Tokyo Night",
            Self::RosePine => "Rose Pine",
            Self::Solarized => "Solarized",
            Self::Tomorrow => "Tomorrow",
            Self::Custom => "Custom",
        }
    }

    fn available(self) -> bool {
        self != Self::Custom || palettes::custom().is_some()
    }

    pub fn choices() -> impl Iterator<Item = Self> + Clone {
        Self::ALL.into_iter().filter(|theme| theme.available())
    }

    /// Paint and touch dispatch must agree even when the custom slot is empty.
    pub fn on_page(page: u16) -> impl Iterator<Item = Self> + Clone {
        Self::choices()
            .skip(usize::from(page) * crate::PK_ROWS_MAX)
            .take(crate::PK_ROWS_MAX)
    }

    pub fn page(self) -> u16 {
        let index = Self::choices().position(|t| t == self).unwrap_or_default();
        (index / crate::PK_ROWS_MAX) as u16
    }

    /// Install only a validated slot. An absent or unreadable slot falls back to Dark.
    pub fn restore(self, colors: Option<[[u8; 3]; 5]>) {
        palettes::install(colors);
        if self.available() { self } else { Self::Dark }.apply();
    }

    pub fn from_light(light: bool) -> Self {
        if light { Self::Light } else { Self::Dark }
    }

    pub fn current() -> Self {
        #[cfg(any(test, all(feature = "std", not(target_os = "none"))))]
        {
            CURRENT.get()
        }
        #[cfg(not(any(test, all(feature = "std", not(target_os = "none")))))]
        {
            Self::from_id(CURRENT.load(core::sync::atomic::Ordering::Relaxed))
        }
    }

    pub fn apply(self) {
        #[cfg(any(test, all(feature = "std", not(target_os = "none"))))]
        CURRENT.set(self);
        #[cfg(not(any(test, all(feature = "std", not(target_os = "none")))))]
        CURRENT.store(self as u8, core::sync::atomic::Ordering::Relaxed);
    }

    /// Draw a host reference without changing the next frame on this thread.
    #[cfg(any(test, all(feature = "std", not(target_os = "none"))))]
    pub fn with<R>(self, draw: impl FnOnce() -> R) -> R {
        struct Restore(Theme);
        impl Drop for Restore {
            fn drop(&mut self) {
                self.0.apply();
            }
        }
        let _restore = Restore(CURRENT.replace(self));
        draw()
    }

    pub fn color(self, role: Rgb565) -> Rgb565 {
        if self != Self::Light {
            return palettes::palette(self).map_or(role, |p| p.color(role));
        }
        match role {
            BG => surface(LIGHT_PANEL_RGB),
            SURFACE | ON_ACTION => surface(LIGHT_SURFACE_RGB),
            KEY_BG => surface(LIGHT_KEY_RGB),
            CHIP => rgb(220, 232, 244),
            BORDER_CARD => rgb(200, 213, 230),
            DIVIDER => rgb(219, 228, 239),
            TEXT => rgb(15, 34, 57),
            TEXT_2 => rgb(42, 62, 85),
            MUTED | GREY => rgb(66, 87, 111),
            FAINT | CAPTION => rgb(82, 102, 126),
            ACCENT => rgb(5, 97, 197),
            ACCENT_TEXT => rgb(10, 78, 159),
            TINT_BLUE => rgb(228, 241, 255),
            BADGE_BLUE => rgb(201, 225, 251),
            BORDER_FIELD => rgb(126, 171, 224),
            HOLD_ON_BLUE => rgb(3, 59, 135),
            DANGER => rgb(182, 38, 51),
            DANGER_BG => rgb(255, 235, 236),
            DANGER_BORDER => rgb(226, 146, 156),
            HOLD_ON_RED => rgb(116, 22, 38),
            WARN => rgb(135, 77, 9),
            WARN_BG => rgb(255, 244, 218),
            WARN_BORDER => rgb(224, 185, 115),
            SUCCESS => rgb(11, 112, 78),
            SUCCESS_BG => rgb(221, 246, 235),
            _ => role,
        }
    }
}

pub fn color(role: Rgb565) -> Rgb565 {
    Theme::current().color(role)
}
