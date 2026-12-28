// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Trusted display controls shared by the card applets.

use super::*;

pub const KEY_ACTION: Rect = Rect::new(13, 270, PANEL_W - 26, 40);

pub fn render_key_menu<D: DrawTarget<Color = Rgb565>>(
    t: &mut D,
    title: &str,
    rows: &[(&str, &str)],
) -> Result<(), D::Error> {
    t.clear(crate::theme::color(BG))?;
    status_bar(t)?;
    title_bar_wide(t, title, theme::ACCENT, true)?;
    components::list::group_card(t, PK_LIST_TOP, rows.len() as u16)?;
    for (i, (label, value)) in rows.iter().enumerate() {
        components::list::row(
            t,
            PK_LIST_TOP,
            i as u16,
            Glyph::Key,
            label,
            (!value.is_empty()).then_some((value, theme::ACCENT_TEXT)),
            true,
            true,
            false,
            false,
        )?;
    }
    Ok(())
}

pub fn render_key_note<D: DrawTarget<Color = Rgb565>>(
    t: &mut D,
    title: &str,
    lines: &[&str],
) -> Result<(), D::Error> {
    t.clear(crate::theme::color(BG))?;
    back_button(t, PK_BACK_RECT, theme::ACCENT)?;
    text(t, title, EgPoint::new(MIDX, 78), Role::Strong, FG)?;
    for (i, line) in lines.iter().enumerate() {
        text(
            t,
            line,
            EgPoint::new(MIDX, 116 + 25 * i as i32),
            Role::Body,
            theme::TEXT_2,
        )?;
    }
    Ok(())
}

pub fn render_key_confirm<D: DrawTarget<Color = Rgb565>>(
    t: &mut D,
    title: &str,
    lines: &[&str],
    action: &str,
    fill: Rgb565,
) -> Result<(), D::Error> {
    render_key_note(t, title, lines)?;
    render_hold_button(t, DEL_HOLD_RECT, action, fill)
}

pub fn render_key_bytes<D: DrawTarget<Color = Rgb565>>(
    t: &mut D,
    title: &str,
    data: &[u8],
    page: u16,
    pages: u16,
) -> Result<(), D::Error> {
    t.clear(crate::theme::color(BG))?;
    status_bar(t)?;
    title_bar_wide(t, title, theme::ACCENT, true)?;
    for (i, chunk) in data.chunks(10).take(9).enumerate() {
        let mut line = [0; 32];
        text_left(
            t,
            applets::fmt_hex_grouped(chunk, &mut line),
            EgPoint::new(14, 86 + i as i32 * 21),
            Role::Mono,
            theme::TEXT_2,
        )?;
    }
    let mut a = [0; 5];
    let mut b = [0; 5];
    text_left(
        t,
        fmt_u16(page, &mut a),
        EgPoint::new(20, 290),
        Role::Mono,
        theme::ACCENT,
    )?;
    text(
        t,
        "Tap to advance",
        EgPoint::new(MIDX, 290),
        Role::Body,
        MUTED,
    )?;
    text_right(
        t,
        fmt_u16(pages, &mut b),
        EgPoint::new(220, 290),
        Role::Mono,
        theme::ACCENT,
    )
}
