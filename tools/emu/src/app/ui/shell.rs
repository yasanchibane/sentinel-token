// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use egui::{Color32, Key, Pos2};

const NAV: f32 = 68.;
const FOOT: f32 = 36.;
pub(super) fn tapped(ctx: &egui::Context, key: Key) -> bool {
    ctx.input(|i|i.events.iter().any(|e|matches!(e,egui::Event::Key{key:k,pressed:true,repeat:false,modifiers,..} if *k==key && modifiers.is_none())))
}

pub(super) fn engine(data: &Value) -> Icon {
    match data["backend"].as_str() {
        Some("picoem") => Icon::Chip,
        Some("native") => Icon::Window,
        _ => Icon::None,
    }
}

fn action(ui: &mut Ui, r: Rect, name: &str, glyph: Icon, active: bool) -> bool {
    let res = click(ui, r, name, name).on_disabled_hover_text("Start a key to use this view");
    let t = motion(ui, res.id, active || res.hovered());
    if t > 0. {
        ui.painter().rect_filled(
            r,
            7,
            tone(ui, if active { RAISED } else { HEAD }).gamma_multiply(t),
        );
    }
    if active || res.has_focus() {
        outline(ui, r, if res.has_focus() { BLUE } else { BORDER });
    }
    let width = ui
        .painter()
        .layout_no_wrap(name.into(), small(), INK)
        .size()
        .x;
    let x = ((r.width() - width - 22.) / 2.).max(1.);
    icon(
        ui,
        r.left_center() + vec2(x + 7., 0.),
        glyph,
        if active { BLUE } else { SUB },
    );
    label(
        ui,
        rest(r, x + 22.),
        name,
        small(),
        if active || res.hovered() { INK } else { SUB },
    );
    res.clicked()
}

impl Desktop {
    pub(super) fn switch_view(&mut self, view: View) {
        let Some(path) = self.running().map(|d| d.path.clone()) else {
            if view == View::Focus {
                self.page = Page::Focus;
                self.last = None;
            }
            return;
        };
        self.last = Some(path.clone());
        let Some(d) = self.devices.get_mut(&path) else {
            return;
        };
        if view == View::Timeline {
            d.clear_frame();
        }
        if !matches!(self.page, Page::Key(_))
            || self.prefs.view == View::Timeline && view != View::Timeline
        {
            d.reobserve();
        }
        d.inspector.pause();
        d.board.lock();
        d.confirm = None;
        d.settings = false;
        d.contact = None;
        d.tab = Tab::Workspace;
        self.page = Page::Key(path);
        if view != self.prefs.view {
            self.prefs.view = view;
        }
    }

    fn header(&mut self, ui: &mut Ui, r: Rect) {
        fill(ui, r, BG);
        line(ui, r);
        let y = r.center().y;
        let logo = self.logo.get_or_insert_with(|| {
            ui.ctx().load_texture(
                "RS-Key",
                egui::ColorImage::from_rgba_unmultiplied(
                    [128, 128],
                    include_bytes!("assets/mark.rgba"),
                ),
                egui::TextureOptions::LINEAR,
            )
        });
        ui.painter().image(
            logo.id(),
            Rect::from_center_size(egui::pos2(r.left() + 44., y), vec2(42., 42.)),
            Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
            Color32::WHITE,
        );
        label(ui, cell(r, 67., 88.), "RS-Key", strong(22.), INK);
        if r.width() > 1090. {
            label(
                ui,
                cell(r, 156., 120.),
                "/   Emulator",
                egui::FontId::proportional(16.),
                SUB,
            );
        }
        let live = matches!(self.page, Page::Key(_));
        let running = self.running().is_some();
        let report = matches!(self.page, Page::Report);
        let shortcuts = self.shortcuts(ui.ctx());
        let ctx = ui.ctx().clone();
        let keys = |key| shortcuts && tapped(&ctx, key);
        let strip = cell(
            row(r, 14., 40.),
            (r.width() / 2. - 170.).min(r.width() - 696.),
            340.,
        );
        ui.painter().rect_filled(strip, 10, tone(ui, SIDE));
        outline(ui, strip, LINE);
        let mut x = 4.;
        for (view, name, glyph, hotkey, width) in [
            (View::Focus, "Focus", Icon::Focus, Key::Num1, 94.),
            (
                View::Workbench,
                "Workbench",
                Icon::Workbench,
                Key::Num2,
                126.,
            ),
            (View::Timeline, "Timeline", Icon::Timeline, Key::Num3, 112.),
        ] {
            let rect = cell(strip.shrink2(vec2(0., 4.)), x, width);
            let mut item = child(ui, name, rect);
            let enabled = view == View::Focus || running;
            if !enabled {
                item.disable();
            }
            let active = enabled
                && (matches!(self.page, Page::Focus) && view == View::Focus
                    || live && self.prefs.view == view
                    || report && view == View::Timeline);
            if (action(&mut item, rect, name, glyph, active) || keys(hotkey)) && enabled {
                self.switch_view(view);
            }
            x += width;
        }
        let tools = tail(
            inset(row(r, 16., 35.), if r.width() > 1100. { 30. } else { 16. }),
            310.,
        );
        if (action(ui, cell(tools, 0., 94.), "Profiles", Icon::Profiles, false) || keys(Key::P))
            && !self.draft.busy()
        {
            self.profiles = Some(profiles::Picker::list(ui.ctx()));
        }
        if action(
            ui,
            cell(tools, 96., 96.),
            "Settings",
            Icon::Gear,
            self.settings.is_some(),
        ) || keys(Key::Comma)
        {
            self.settings = Some(self.prefs);
        }
        vertical(ui, cell(tools.shrink2(vec2(0., 8.)), 188., 1.));
        if button(ui, tail(tools, 102.), "New key", Icon::Add).clicked() || keys(Key::N) {
            if matches!(self.page, Page::Focus)
                && let Some(kind) = self.preview
            {
                self.draft = form::Draft::for_board(self.prefs, kind);
            }
            self.page = Page::New;
        }
        if keys(Key::T) {
            self.toggle_theme(ui.ctx());
        }
    }
    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.prefs.light = !self.prefs.light;
        self.prefs.apply(ctx);
        self.save_settings();
    }
    pub(super) fn shortcuts(&self, ctx: &egui::Context) -> bool {
        self.prefs.shortcuts
            && self.settings.is_none()
            && self.profiles.is_none()
            && !self.connection.open
            && self.opening.is_none()
            && !ctx.wants_keyboard_input()
            && !ctx.is_popup_open()
            && ctx.input(|i| i.focused)
            && !self.draft.busy()
            && !self
                .devices
                .values()
                .any(|d| d.settings || d.confirm.is_some() || d.board.modal())
    }
    fn footer(&mut self, ui: &mut Ui, r: Rect) {
        fill(ui, r, BG);
        line(ui, row(r, 0., 1.));
        let bar = inset(r, 15.);
        let connected = self
            .devices
            .values()
            .filter(|d| d.active() && d.status["usb"] == true)
            .count();
        let waiting = self
            .devices
            .values()
            .filter(|d| d.state() == State::Waiting)
            .map(|d| d.path.clone())
            .collect::<Vec<_>>();
        let count = format!("{connected} connected");
        let res = click(ui, cell(bar, 0., 118.), "key-picker", &count);
        icon(ui, bar.left_center() + vec2(8., 0.), Icon::Key, SUB);
        label(
            ui,
            cell(bar, 24., 94.),
            count,
            small(),
            if res.hovered() { INK } else { SUB },
        );
        if res.has_focus() {
            outline(ui, res.rect, BLUE);
        }
        egui::Popup::menu(&res).show(|ui| {
            ui.set_width(245.);
            egui::ScrollArea::vertical()
                .max_height(280.)
                .show(ui, |ui| {
                    ui.set_width(245.);
                    self.key_list(ui);
                });
            if ui.button("Library").clicked() {
                self.page = Page::Library;
                ui.close();
            }
            if ui.button("Open recording…").clicked() {
                self.opening = Some(Default::default());
                ui.close();
            }
        });
        if !waiting.is_empty() {
            let name = format!("{} awaiting input", waiting.len());
            let a = cell(bar, 123., 148.);
            let res = click(ui, a, "waiting", &name);
            badge(ui, a, AMBER, &name);
            if res.has_focus() {
                outline(ui, a, BLUE);
            }
            if res.clicked() {
                let next = waiting
                    .iter()
                    .position(|p| self.current(p))
                    .map_or(0, |n| (n + 1) % waiting.len());
                self.select(waiting[next].clone());
            }
        }
        let usb = cell(bar, 278., 180.);
        let name = if self.checking.is_some() {
            "Checking USB client…"
        } else if self.doctor["host"] == true {
            "USB client available"
        } else {
            "USB client unavailable"
        };
        let res = click(ui, usb, "diagnostics", "USB/IP diagnostics");
        icon(ui, usb.left_center() + vec2(7., 0.), Icon::Usb, SUB);
        label(
            ui,
            rest(usb, 22.),
            name,
            small(),
            if res.hovered() { BLUE } else { SUB },
        );
        if res.has_focus() {
            outline(ui, usb, BLUE);
        }
        if res.on_hover_text("Check USB client").clicked() {
            self.check_usb(ui.ctx());
        }
        let right = tail(bar, 396.);
        let theme = cell(right, 262., 32.);
        let res = click(ui, theme, "theme", "Switch theme");
        icon(
            ui,
            theme.center(),
            if self.prefs.light {
                Icon::Dark
            } else {
                Icon::Light
            },
            if res.hovered() { BLUE } else { SUB },
        );
        if res.has_focus() {
            outline(ui, theme, BLUE);
        }
        if res.clicked() {
            self.toggle_theme(ui.ctx());
        }
        let about = cell(right, 0., 248.);
        style::right(
            ui,
            about,
            concat!("RS-Key  ·  ", env!("RSK_RELEASE_VERSION")),
            MUTED,
        );
        let short = tail(right, 90.);
        let res = click(ui, short, "shortcuts", "Shortcuts");
        icon(ui, short.left_center() + vec2(8., 0.), Icon::Keyboard, SUB);
        label(
            ui,
            rest(short, 23.),
            "Shortcuts",
            small(),
            if res.hovered() { BLUE } else { SUB },
        );
        if res.has_focus() {
            outline(ui, short, BLUE);
        }
        egui::Popup::menu(&res).show(|ui| {
            ui.set_width(230.);
            ui.label(egui::RichText::new("Keyboard shortcuts").font(strong(16.)));
            for (key, name) in [
                ("1 / 2 / 3", "Switch views"),
                ("Space", "Confirm waiting button"),
                ("R", "Rotate or lock"),
                ("N", "New key"),
                ("P", "Profiles"),
                (",", "Settings"),
                ("T", "Switch theme"),
            ] {
                ui.horizontal(|ui| {
                    ui.monospace(key);
                    ui.label(name);
                });
            }
            ui.weak("Closing the window leaves keys running.");
        });
    }

    pub(super) fn shell(&mut self, ui: &mut Ui) -> Rect {
        let r = ui.max_rect();
        self.header(ui, row(r, 0., NAV));
        self.footer(ui, footer(r, FOOT));
        let mut main = row(r, NAV, r.height() - NAV - FOOT);
        if !self.notice.is_empty() {
            warning(ui, row(main, 0., 30.), &self.notice);
            if button(ui, tail(row(main, 0., 30.), 80.), "Dismiss", Icon::Close).clicked() {
                self.notice.clear();
            }
            main = below(main, 30.);
        }
        if matches!(self.page, Page::Library)
            || matches!(self.page, Page::Key(_)) && self.prefs.view == View::Workbench
        {
            let width = (r.width() * 0.17).clamp(204., 276.).round();
            self.sidebar(ui, cell(main, 0., width));
            rest(main, width)
        } else {
            main
        }
    }
}

#[cfg(test)]
#[path = "shell_tests.rs"]
mod tests;
