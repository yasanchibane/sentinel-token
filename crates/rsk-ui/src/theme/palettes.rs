// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

// Adapted from Tinted Theming by @cofob. See third_party/base16/LICENSE.
// Preserve the firmware's action labels, warning and destructive colors.
#[derive(Clone, Copy)]
pub(super) struct Palette([Rgb565; 5]);

impl Palette {
    pub(super) fn color(self, role: Rgb565) -> Rgb565 {
        let [bg, surface, key, text, accent] = self.0;
        match role {
            BG => bg,
            SURFACE => surface,
            KEY_BG | CHIP => key,
            TEXT | TEXT_2 => text,
            ACCENT | ACCENT_TEXT | BORDER_FIELD => accent,
            _ => role,
        }
    }
}

pub(super) fn palette(theme: Theme) -> Option<Palette> {
    Some(Palette(match theme {
        Theme::Dark | Theme::Light => return None,
        Theme::Custom => return custom(),
        Theme::Mocha => [
            rgb(30, 30, 46),
            rgb(24, 24, 37),
            rgb(49, 50, 68),
            rgb(205, 214, 244),
            rgb(137, 180, 250),
        ],
        Theme::Nord => [
            rgb(46, 52, 64),
            rgb(59, 66, 82),
            rgb(67, 76, 94),
            rgb(229, 233, 240),
            rgb(168, 190, 212),
        ],
        Theme::Gruvbox => [
            rgb(29, 32, 33),
            rgb(60, 56, 54),
            rgb(80, 73, 69),
            rgb(213, 196, 161),
            rgb(168, 192, 183),
        ],
        Theme::TokyoNight => [
            rgb(26, 27, 38),
            rgb(22, 22, 30),
            rgb(47, 53, 73),
            rgb(169, 177, 214),
            rgb(42, 195, 222),
        ],
        Theme::RosePine => [
            rgb(25, 23, 36),
            rgb(31, 29, 46),
            rgb(38, 35, 58),
            rgb(224, 222, 244),
            rgb(196, 167, 231),
        ],
        Theme::Solarized => [
            rgb(0, 43, 54),
            rgb(7, 54, 66),
            rgb(27, 68, 79),
            rgb(160, 172, 172),
            rgb(107, 176, 224),
        ],
        Theme::Tomorrow => [
            rgb(29, 31, 33),
            rgb(40, 42, 46),
            rgb(55, 59, 65),
            rgb(197, 200, 198),
            rgb(132, 164, 191),
        ],
    }))
}

#[cfg(any(test, all(feature = "std", not(target_os = "none"))))]
std::thread_local! {
    static CUSTOM: core::cell::Cell<Option<Palette>> = const { core::cell::Cell::new(None) };
}

#[cfg(not(any(test, all(feature = "std", not(target_os = "none")))))]
mod panel {
    use super::*;
    use core::sync::atomic::{AtomicU16, Ordering::Relaxed};
    use embedded_graphics::pixelcolor::{IntoStorage, raw::RawU16};

    // Only the display task installs these, before the first paint at boot.
    static COLORS: [AtomicU16; 5] = [const { AtomicU16::new(0) }; 5];

    pub(super) fn install(palette: Option<Palette>) {
        let colors = palette.map_or([Rgb565::new(0, 0, 0); 5], |p| p.0);
        for (slot, color) in COLORS.iter().zip(colors) {
            slot.store(color.into_storage(), Relaxed);
        }
    }

    pub(super) fn custom() -> Option<Palette> {
        let colors = COLORS
            .each_ref()
            .map(|x| Rgb565::from(RawU16::new(x.load(Relaxed))));
        // A validated palette always has a bright foreground.
        (colors[3].into_storage() != 0).then_some(Palette(colors))
    }
}

#[cfg(not(any(test, all(feature = "std", not(target_os = "none")))))]
pub(super) fn custom() -> Option<Palette> {
    panel::custom()
}

#[cfg(any(test, all(feature = "std", not(target_os = "none"))))]
pub(super) fn custom() -> Option<Palette> {
    CUSTOM.get()
}

pub(super) fn install(colors: Option<[[u8; 3]; 5]>) {
    let palette = colors.map(|data| Palette(data.map(surface)));
    #[cfg(any(test, all(feature = "std", not(target_os = "none"))))]
    CUSTOM.set(palette);
    #[cfg(not(any(test, all(feature = "std", not(target_os = "none")))))]
    panel::install(palette);
}
