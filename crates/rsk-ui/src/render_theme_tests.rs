// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use crate::theme::Theme;

#[test]
fn splash_edges_blend_into_the_panel_outside_and_the_logo_inside() {
    let blue = theme::LOGO_BLUE;
    let white = Rgb565::new(31, 63, 31);
    for palette in [Theme::Dark, Theme::Light] {
        let mut panel = Rec::new();
        palette
            .with(|| render(&mut panel, &Screen::Splash))
            .unwrap();
        assert_eq!(
            panel.at(117, 86),
            crate::aa::blend_coverage(blue, palette.color(BG), 8)
        );
        assert_eq!(panel.at(116, 96), crate::aa::blend_coverage(white, blue, 6));
    }
}

#[test]
fn display_theme_badge_centers_the_active_icon_and_label_in_its_row() {
    let row = settings_row_rect(crate::DISPLAY_ROWS - 1);
    let right = row.x + row.w - 6;
    let cy = row.y + row.h / 2;
    for (palette, icon, name) in [
        (Theme::Dark, Glyph::Moon, "Dark"),
        (Theme::Light, Glyph::Sun, "Light"),
    ] {
        palette.with(|| {
            let mut panel = Rec::new();
            render(&mut panel, &Screen::Settings(view(SettingsPage::Display))).unwrap();
            assert!(!panel.oob);
            let mut expected = Rec::new();
            expected.clear(palette.color(theme::TINT_BLUE)).unwrap();
            glyph::draw(
                &mut expected,
                icon,
                Point::new(right - 59, cy - 7),
                14,
                theme::ACCENT,
                theme::TINT_BLUE,
            )
            .unwrap();
            font::centered(
                &mut expected,
                name,
                EgPoint::new(i32::from(right - 25), i32::from(cy)),
                Role::Body,
                theme::ACCENT_TEXT,
                theme::TINT_BLUE,
            )
            .unwrap();
            for y in cy - 8..cy + 8 {
                for x in right - 60..right - 5 {
                    assert_eq!(panel.at(x, y), expected.at(x, y), "{name} at {x},{y}");
                }
            }
        });
    }
}

#[test]
fn only_the_pin_removal_prompt_has_a_destructive_hold_button() {
    use crate::PinRemoval;
    for palette in [Theme::Dark, Theme::Light] {
        for (state, ink) in [
            (PinRemoval::Confirm, theme::WARN),
            (PinRemoval::Removed, theme::OK),
            (PinRemoval::Failed, theme::DANGER),
        ] {
            let mut panel = Rec::new();
            palette
                .with(|| render_remove_pin(&mut panel, state))
                .unwrap();
            assert!(!panel.oob);
            let lock = Rect::new(PANEL_W / 2 - 16, 51, 32, 32);
            assert!(has_color(&panel, lock, palette.color(ink)));
            assert_eq!(
                has_color(&panel, DEL_HOLD_RECT, palette.color(theme::DANGER_FILL)),
                state == PinRemoval::Confirm
            );
        }
    }
}
