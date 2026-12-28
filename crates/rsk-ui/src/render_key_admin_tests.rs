// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn openpgp_identity_shows_the_user_id_and_clears_it_after_the_last_backspace() {
    for palette in [theme::Theme::Dark, theme::Theme::Light] {
        palette.with(|| {
            let mut panel = Rec::new();
            render_identity(&mut panel, "Alice").unwrap();
            assert!(has_color(&panel, crate::RN_FIELD_RECT, palette.color(FG)));
            render_rename_field(&mut panel, "", None).unwrap();
            let mut empty = Rec::new();
            render_identity(&mut empty, "").unwrap();
            assert_eq!(panel.px, empty.px);
            assert!(!panel.oob && !empty.oob);
        });
    }
}

#[test]
fn confirmation_keeps_both_notice_lines_above_the_hold_button() {
    let mut actual = Rec::new();
    render_key_confirm(
        &mut actual,
        "Delete?",
        &["First", "Second"],
        "Delete",
        theme::DANGER_FILL,
    )
    .unwrap();
    let mut expected = Rec::new();
    back_button(&mut expected, PK_BACK_RECT, theme::ACCENT).unwrap();
    text(
        &mut expected,
        "Delete?",
        EgPoint::new(MIDX, 78),
        Role::Strong,
        FG,
    )
    .unwrap();
    for (line, y) in [("First", 116), ("Second", 141)] {
        text(
            &mut expected,
            line,
            EgPoint::new(MIDX, y),
            Role::Body,
            theme::TEXT_2,
        )
        .unwrap();
    }
    render_hold_button(&mut expected, DEL_HOLD_RECT, "Delete", theme::DANGER_FILL).unwrap();
    assert_eq!(actual.px, expected.px);
    assert!(!actual.oob && !expected.oob);
}

#[test]
fn card_controls_draw_their_content_and_clear_the_previous_page_in_both_themes() {
    for palette in [theme::Theme::Dark, theme::Theme::Light] {
        palette.with(|| {
            let mut panel = Rec::new();
            panel.clear(theme::DANGER).unwrap();
            render_key_menu(&mut panel, "PIV", &[("Signature", "9C")]).unwrap();
            assert_eq!(panel.at(0, PANEL_H - 1), palette.color(BG));
            let row = crate::row_rect(PK_LIST_TOP, 0);
            assert!(has_color(&panel, row, palette.color(theme::ACCENT_TEXT)));

            render_key_note(&mut panel, "Signature", &["No certificate"]).unwrap();
            assert!(has_color(
                &panel,
                Rect::new(0, 104, PANEL_W, 24),
                palette.color(theme::TEXT_2),
            ));
            assert!(!has_color(&panel, row, palette.color(theme::CHIP)));

            render_key_bytes(&mut panel, "Public key", &[0xAB; 90], 1, 2).unwrap();
            for y in [86, 254] {
                assert!(has_color(
                    &panel,
                    Rect::new(14, y - 10, PANEL_W - 14, 20),
                    palette.color(theme::TEXT_2),
                ));
            }
            assert!(has_color(
                &panel,
                Rect::new(0, 280, PANEL_W, 22),
                palette.color(theme::MUTED),
            ));
            assert!(!panel.oob);
        });
    }
}
