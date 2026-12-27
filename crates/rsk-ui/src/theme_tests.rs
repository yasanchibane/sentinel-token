// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn reference_frames_restore_the_callers_palette() {
    assert_eq!(Theme::current(), Theme::Dark);
    Theme::Light.with(|| {
        assert_eq!(color(BG), rgb(240, 248, 255));
        assert_eq!(color(SURFACE), rgb(255, 255, 255));
        assert_eq!(Theme::Dark.with(|| color(TEXT)), TEXT);
        assert_eq!(color(TEXT), rgb(15, 34, 57));
    });
    assert_eq!(color(BG), BG);
}

#[test]
fn light_mode_lightens_surfaces_and_darkens_ink_in_every_channel() {
    use embedded_graphics::prelude::RgbColor;
    let assert_lighter = |light: Rgb565, dark: Rgb565| {
        assert!(
            light.r() > dark.r() && light.g() > dark.g() && light.b() > dark.b(),
            "expected {light:?} to be lighter than {dark:?}"
        );
    };
    for role in [
        BG,
        SURFACE,
        KEY_BG,
        CHIP,
        BORDER_CARD,
        DIVIDER,
        TINT_BLUE,
        BADGE_BLUE,
        BORDER_FIELD,
        ON_ACTION,
        DANGER_BG,
        DANGER_BORDER,
        WARN_BG,
        WARN_BORDER,
        SUCCESS_BG,
    ] {
        assert_lighter(Theme::Light.color(role), Theme::Dark.color(role));
    }
    for role in [
        TEXT,
        TEXT_2,
        MUTED,
        GREY,
        FAINT,
        CAPTION,
        ACCENT,
        ACCENT_TEXT,
        HOLD_ON_BLUE,
        DANGER,
        HOLD_ON_RED,
        WARN,
        SUCCESS,
    ] {
        assert_lighter(Theme::Dark.color(role), Theme::Light.color(role));
    }
}

#[test]
fn palette_quantization_keeps_the_native_panel_high_bits() {
    let convert = std::hint::black_box(rgb as fn(u8, u8, u8) -> Rgb565);
    for ((red, green, blue), expected) in [
        ((0, 0, 0), Rgb565::new(0, 0, 0)),
        ((7, 3, 7), Rgb565::new(0, 0, 0)),
        ((8, 4, 8), Rgb565::new(1, 1, 1)),
        ((127, 127, 127), Rgb565::new(15, 31, 15)),
        ((128, 128, 128), Rgb565::new(16, 32, 16)),
        ((247, 251, 247), Rgb565::new(30, 62, 30)),
        ((248, 252, 248), Rgb565::new(31, 63, 31)),
        ((255, 255, 255), Rgb565::new(31, 63, 31)),
    ] {
        assert_eq!(convert(red, green, blue), expected);
    }
}

#[test]
fn action_text_stays_dark_against_both_the_button_and_its_progress_fill() {
    use embedded_graphics::prelude::RgbColor;
    for fill in [ACCENT_FILL, DANGER_FILL, HOLD_ON_BLUE, HOLD_ON_RED] {
        assert!(fill.r() >= ON_ACTION.r() + 15);
        assert!(fill.g() >= ON_ACTION.g() + 30);
        assert!(fill.b() >= ON_ACTION.b() + 15);
    }
}

#[test]
fn every_panel_label_fits_and_security_colors_remain_distinct() {
    for theme in Theme::ALL {
        let width = crate::font::width(theme.label(), crate::font::Role::Body).unwrap();
        assert!(width <= 90, "{theme:?} needs {width}px");
        assert_ne!(theme.color(APPROVE), theme.color(DENY));
        assert_ne!(theme.color(ON_ACTION), theme.color(APPROVE));
        assert_ne!(theme.color(TEXT), theme.color(BG));
    }
}
