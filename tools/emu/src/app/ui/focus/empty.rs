// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use board::Kind;

impl Desktop {
    pub(in super::super) fn empty_focus(&mut self, ui: &mut Ui, r: Rect) {
        let (stage, side) = layout(r);
        let selected = self.preview.unwrap_or(if self.prefs.pico {
            Kind::Pico
        } else {
            Kind::One
        });
        board::dots(ui, stage, self.prefs.grid);
        vertical(ui, stage);
        let display = selected == Kind::Display;
        let pico = selected == Kind::Pico;
        let height = (stage.height() * 0.68).min(580.);
        let area = Rect::from_center_size(stage.center(), vec2(stage.width() - 96., height));
        board::miniature(ui, area, display, pico, None);
        let caption = |y, text: &str| {
            ui.painter().text(
                egui::pos2(stage.center().x, y),
                egui::Align2::CENTER_CENTER,
                text,
                mono(),
                tone(ui, SUB),
            );
        };
        caption(stage.top() + 38., "Board preview");
        caption(stage.bottom() - 38., board::face(display, pico).1);
        let panel = row(
            side,
            (r.height() - 484.) * 0.5 - (side.top() - r.top()),
            484.,
        );
        label(ui, row(panel, 0., 48.), "No active key", strong(32.), INK);
        label(
            ui,
            row(panel, 50., 26.),
            "Choose a board for a new virtual key.",
            body(),
            SUB,
        );
        for (i, (kind, name, hint)) in board::CHOICES.into_iter().enumerate() {
            let item = row(panel, 98. + i as f32 * 67., 59.);
            let pick = click(ui, item, ("board choice", i), name);
            let active = kind == selected;
            let bg = if active {
                PICK
            } else if pick.hovered() {
                RAISED
            } else {
                SIDE
            };
            ui.painter().rect_filled(item, 7, tone(ui, bg));
            outline(
                ui,
                item,
                if active || pick.has_focus() {
                    BLUE
                } else {
                    LINE
                },
            );
            let art = cell(item, 12., 36.).shrink2(vec2(0., 8.));
            board::miniature(ui, art, kind == Kind::Display, kind == Kind::Pico, None);
            label(ui, rest(row(item, 7., 23.), 62.), name, strong(15.), INK);
            label(ui, rest(row(item, 29., 22.), 62.), hint, small(), SUB);
            if active {
                icon(ui, item.right_center() - vec2(23., 0.), Icon::Check, BLUE);
            }
            if pick.clicked() {
                self.preview = Some(kind);
            }
        }
        if control(
            ui,
            row(panel, 312., 42.),
            "New virtual key",
            Icon::Add,
            PRIMARY,
        )
        .clicked()
        {
            self.draft = form::Draft::for_board(self.prefs, selected);
            self.page = Page::New;
        }
        line(ui, row(panel, 375., 1.));
        let link = |ui: &mut Ui, y, glyph, title: &str| {
            let a = row(panel, y, 42.);
            let res = click(ui, a, ("empty", y as u32), title);
            if res.hovered() || res.has_focus() {
                ui.painter().rect_filled(a, 7, tone(ui, RAISED));
            }
            icon(ui, a.left_center() + vec2(15., 0.), glyph, SUB);
            label(ui, inset(a, 36.), title, body(), INK);
            icon(ui, a.right_center() - vec2(15., 0.), Icon::Next, SUB);
            res.clicked()
        };
        if link(ui, 391., Icon::Folder, "Key library") {
            self.page = Page::Library;
        }
        if link(ui, 435., Icon::Timeline, "Open recording") {
            self.opening = Some(Default::default());
        }
    }
}
