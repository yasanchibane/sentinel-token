// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

// The default library build uses the board's shared palette. Unit tests
// and desktop renderers instead use a thread-local palette.
use rsk_ui::theme::{self, Theme};

#[test]
fn applying_the_saved_flag_changes_the_panel_and_can_restore_dark_mode() {
    assert_eq!(Theme::current(), Theme::Dark);
    for (flag, expected) in [(true, Theme::Light), (false, Theme::Dark)] {
        Theme::from_light(flag).apply();
        assert_eq!(Theme::current(), expected);
        assert_eq!(theme::color(theme::BG), expected.color(theme::BG));
    }
    let colors = [
        [0, 0, 0],
        [24, 24, 24],
        [48, 48, 48],
        [255, 255, 255],
        [0, 160, 240],
    ];
    Theme::Custom.restore(Some(colors));
    assert_eq!(Theme::current(), Theme::Custom);
    assert_eq!(
        theme::color(theme::TEXT),
        embedded_graphics::pixelcolor::Rgb565::new(31, 63, 31)
    );
    Theme::Custom.restore(None);
    assert_eq!(Theme::current(), Theme::Dark);
    assert!(!Theme::choices().any(|t| t == Theme::Custom));
}
