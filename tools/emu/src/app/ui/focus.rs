// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

mod empty;

fn layout(r: Rect) -> (Rect, Rect) {
    let width = (r.width() * 0.405).clamp(440., 720.).round();
    let side = tail(r, width);
    let margin = (width - (width * 0.77).min(440.)) * 0.5;
    let top = ((r.height() - 600.) * 0.5).clamp(18., 180.);
    (
        cell(r, 0., r.width() - width),
        below(inset(side, margin), top),
    )
}
impl Desktop {
    pub(super) fn focus_keys(&mut self, ui: &mut Ui, r: Rect) {
        let (_, right) = layout(r);
        let mut picker = child(ui, "focus-keys", row(right, 0., 42.));
        let mut next = None;
        let ui = &mut picker;
        let mut keys: Vec<_> = self
            .devices
            .iter()
            .filter(|(p, d)| self.current(p) || d.active())
            .map(|(p, d)| {
                let width = ui
                    .painter()
                    .layout_no_wrap(d.name().into(), small(), INK)
                    .size()
                    .x
                    .min(126.)
                    + 56.;
                (p, d, width)
            })
            .collect();
        let hidden = if keys.iter().map(|(_, _, w)| w + 8.).sum::<f32>() > right.width() + 8. {
            keys.sort_by_key(|(path, _, _)| !self.current(path));
            let mut space = right.width() - 58.;
            let mut visible = 0;
            for (_, _, width) in &keys {
                if *width > space {
                    break;
                }
                visible += 1;
                space -= width + 8.;
            }
            keys.len() - visible
        } else {
            0
        };
        let mut x = 0.;
        let strip = row(right, 0., 34.);
        for (p, d, width) in keys.iter().take(keys.len() - hidden).copied() {
            let text = d.name();
            let a = cell(strip, x, width);
            x += width + 8.;
            let res = click(ui, a, p, text);
            let active = self.current(p);
            ui.painter()
                .rect_filled(a, 7, tone(ui, if active { PICK } else { BG }));
            outline(
                ui,
                a,
                if active || res.has_focus() {
                    BLUE
                } else {
                    BORDER
                },
            );
            let color = if active || res.hovered() { BLUE } else { INK };
            icon(
                ui,
                a.left_center() + vec2(16., 0.),
                if board::display_model(&d.status) {
                    Icon::Display
                } else if d.board.pico.unwrap_or(self.prefs.pico) {
                    Icon::Usb
                } else {
                    Icon::Board
                },
                color,
            );
            label(ui, cell(a, 29., a.width() - 50.), text, small(), color);
            ui.painter().circle_filled(
                a.right_center() - vec2(12., 0.),
                3.,
                tone(ui, d.state().caption().1),
            );
            if res
                .on_hover_text(format!("{} · {}", text, backend(&d.status)))
                .clicked()
                && !active
            {
                next = Some(p.clone());
            }
        }
        if hidden > 0 {
            let res = button(ui, cell(strip, x, 50.), &format!("+{hidden}"), Icon::None)
                .on_hover_text("All virtual keys");
            egui::Popup::menu(&res).show(|ui| {
                ui.set_width(245.);
                egui::ScrollArea::vertical()
                    .max_height(380.)
                    .show(ui, |ui| self.key_list(ui));
            });
        }
        if let Some(p) = next {
            self.select(p);
        }
    }
}

pub(super) fn show(ui: &mut Ui, d: &mut Device, r: Rect, prefs: Preferences, keys: bool) -> Rect {
    let (left, right) = layout(r);
    let short = right.height() < 595.;
    let panel = d.status["panel"] == true;
    let waiting = d.state() == State::Waiting;
    let rom = d.active() && d.status["bootloader"] == true;
    if !rom && d.status["panel"].is_null() {
        workspace::gestures(ui, d, row(left, 0., 180.));
        metadata::summary(ui, d, below(left, 180.));
    } else {
        board::show(ui, d, left, prefs, keys);
    }
    vertical(ui, left);
    let title = row(right, if short { 45. } else { 58. }, 54.);
    let head = workspace::heading(
        ui,
        d,
        cell(title, 0., title.width() - 138.),
        strong((r.width() * 0.029).clamp(32., 46.)),
    );
    if button(
        ui,
        tail(title.shrink2(vec2(0., 9.5)), 126.),
        "Key settings",
        Icon::Settings,
    )
    .clicked()
    {
        d.board.lock();
        d.contact = None;
        d.settings = true;
    }
    let y = if short { 104. } else { 121. };
    workspace::connection(ui, d, row(right, y, 24.));
    let build = row(right, y + 31., 24.);
    let source = match d.status["build"]["source"].as_str() {
        Some("builtin") => "Bundled firmware",
        Some(s) => s,
        None => "Device & build",
    };
    let a = cell(build, 0., build.width() - 165.);
    icon(ui, a.left_center() + vec2(7., 0.), Icon::Mark, BLUE);
    let w = label(ui, cell(a, 23., a.width() - 44.), source, small(), BLUE);
    icon(ui, a.left_center() + vec2(w + 35., 0.), Icon::Next, BLUE);
    if click(ui, a, "profile", "Device & build")
        .on_hover_text("Device & build")
        .clicked()
    {
        d.tab = Tab::Build;
    }
    if d.can("bootsel") {
        if link(ui, tail(build, 124.), "Enter BOOTSEL") {
            d.confirm = Some(workspace::Destructive::Bootsel);
        }
    } else if d.status["record"].is_string()
        && d.active()
        && link(ui, tail(build, 106.), "Recording")
    {
        d.tab = Tab::Tests;
    }
    let gap = if short { 14. } else { 29. };
    let section = workspace::notices(ui, d, below(right, y + 55. + gap));
    line(ui, row(section, 0., 1.));
    let (title, context, symbol) = if !d.active() {
        (
            "Key unavailable",
            "Check the key settings or select another key.",
            Icon::Alert,
        )
    } else if rom {
        ("BOOTSEL", "PICOBOOT and USB mass storage", Icon::Usb)
    } else if waiting && !d.board.accepts_input() {
        (
            "Input locked",
            "Lock the front view to respond.",
            Icon::Lock,
        )
    } else if waiting && panel {
        (
            "Touch required",
            "Check the request on the display before you respond.",
            Icon::Touch,
        )
    } else if waiting {
        (
            "Confirm request",
            "Press BOOT only if you started this request.",
            Icon::Pointer,
        )
    } else if d.status["build"]["presence"] == "auto" {
        (
            "Auto-confirm enabled",
            "This key confirms requests automatically for tests.",
            Icon::Alert,
        )
    } else if d.status["usb"] == true {
        (
            "Ready for requests",
            if panel {
                "Use the display to manage this key."
            } else {
                "The button lights up when a request needs you."
            },
            Icon::Check,
        )
    } else {
        (
            "Waiting for USB",
            "Connect a USB client to use this key.",
            Icon::Usb,
        )
    };
    let msg = row(section, gap, 30.);
    icon(
        ui,
        msg.left_center() + vec2(10., 0.),
        symbol,
        if rom || waiting || symbol == Icon::Alert {
            AMBER
        } else {
            GOOD
        },
    );
    label(ui, rest(msg, 30.), title, strong(21.), INK);
    let mut note = child(ui, "note", row(section, gap + 39., 45.));
    note.add(
        egui::Label::new(
            egui::RichText::new(context)
                .font(egui::FontId::proportional(15.))
                .color(tone(&note, SUB)),
        )
        .wrap(),
    );
    let extra = if rom { 79. } else { 0. };
    let tools = row(section, extra + if short { 93. } else { 105. }, 34.);
    if rom {
        let a = row(section, gap + 72., 68.);
        ui.painter().rect_filled(a, 7, tone(ui, SIDE));
        outline(ui, a, LINE);
        let head = inset(row(a, 6., 26.), 14.);
        let (vid, pid) = profile::BOOTSEL_IDS;
        label(ui, head, "RP2350", body(), INK);
        style::right(ui, head, &format!("{vid:04x}:{pid:04x}"), SUB);
        let info = inset(row(a, 34., 26.), 14.);
        icon(ui, info.left_center() + vec2(8., 0.), Icon::Usb, SUB);
        label(
            ui,
            rest(info, 24.),
            workspace::boot_info(&d.status),
            mono(),
            INK,
        );
        if d.can("power-cycle") {
            if control(
                ui,
                cell(tools, 0., 172.),
                "Restart firmware",
                Icon::Refresh,
                PRIMARY,
            )
            .clicked()
            {
                d.send(ui.ctx(), "Restarting…", json!({"action":"power-cycle"}));
            }
        } else if d.status["host"] == false && d.status["usb"] == true {
            label(
                ui,
                cell(tools, 0., tools.width() - 40.),
                "Detach USB/IP to restart firmware.",
                small(),
                AMBER,
            );
        }
    } else {
        let inspect = cell(tools, 0., 162.);
        icon(ui, inspect.left_center() + vec2(8., 0.), Icon::List, BLUE);
        let inspect_name = if waiting {
            "Inspect request"
        } else {
            "Inspect events"
        };
        label(ui, rest(inspect, 24.), inspect_name, small(), BLUE);
        if click(ui, inspect, "inspect", inspect_name).clicked() {
            d.inspector.open_request(&d.status["request"]);
            d.tab = Tab::Events;
        }
    }
    workspace::actions(ui, d, tail(tools, 34.));
    if waiting && panel {
        workspace::response(
            ui,
            d,
            tail(row(section, tools.bottom() - section.top() + 6., 34.), 202.),
            false,
        );
    }
    let end = tools.bottom() - section.top() + gap + if panel && waiting { 40. } else { 0. };
    line(ui, row(section, 0., end));
    if d.inspector.recent(ui, below(section, end + gap - 5.)) {
        d.inspector.reveal();
        d.tab = Tab::Events;
    }
    head
}
