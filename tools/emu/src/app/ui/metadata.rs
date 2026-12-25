// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

pub(super) fn value(v: &Value) -> String {
    match v {
        Value::Null => "Not reported".into(),
        Value::String(s) => s.clone(),
        Value::Array(a) if a.is_empty() => "None".into(),
        Value::Array(a) => a.iter().map(value).collect::<Vec<_>>().join("  ·  "),
        v => v.to_string(),
    }
}
pub(super) fn transport(s: &Value) -> String {
    match s["transport"].as_str() {
        Some("usbip") if s["host"] == false => "USB/IP export".into(),
        Some("usbip") => "USB/IP".into(),
        _ => value(&s["transport"]),
    }
}
pub(super) fn board(s: &Value) -> &'static str {
    if s["bootloader"] == true {
        "BOOTSEL"
    } else if s["panel"] == true {
        "Touchscreen"
    } else if s["panel"] == false {
        "Button-only"
    } else {
        "Not reported"
    }
}
pub(super) fn raw(ui: &mut Ui, name: &str, v: &Value) {
    let id = ui.id().with(("raw", name));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or_default();
    let head = band(ui, 36.);
    let toggle = cell(head, 0., head.width() - 38.);
    let res = click(ui, toggle, id, name);
    if res.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    let color = if res.hovered() || res.has_focus() {
        BLUE
    } else {
        SUB
    };
    icon(
        ui,
        toggle.left_center() + vec2(9., 0.),
        if open { Icon::Down } else { Icon::Next },
        color,
    );
    label(ui, rest(toggle, 25.), name, small(), color);
    if tool(
        &mut child(ui, id, head),
        tail(head, 34.),
        "Copy JSON",
        Icon::Copy,
    )
    .clicked()
    {
        ui.ctx().copy_text(format!("{v:#}"));
    }
    if open {
        egui::Frame::new()
            .inner_margin(13)
            .corner_radius(8)
            .fill(tone(ui, FIELD))
            .stroke(egui::Stroke::new(1_f32, tone(ui, LINE)))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    egui::Label::new(egui::RichText::new(format!("{v:#}")).font(mono()))
                        .selectable(true)
                        .wrap(),
                );
            });
    }
}
fn pair(ui: &mut Ui, name: &str, data: &str, small_row: bool) {
    let r = inset(band(ui, if small_row { 27. } else { 36. }), 16.);
    let w = if small_row {
        (r.width() * 0.43).min(170.)
    } else {
        (r.width() * 0.4).min(184.)
    };
    label(ui, cell(r, 0., w - 6.), name, body(), SUB);
    let area = rest(r, w);
    let res = click(ui, area, ("copy", name), name);
    let a = if small_row {
        area
    } else {
        cell(area, 0., area.width() - 24.)
    };
    if !small_row {
        icon(
            ui,
            area.right_center() - vec2(8., 0.),
            Icon::Copy,
            if res.hovered() { INK } else { MUTED },
        );
    }
    label(ui, a, data, mono(), if res.hovered() { BLUE } else { INK });
    if res.has_focus() {
        outline(ui, area, BLUE);
    }
    if res
        .on_hover_text(format!("{data}\nClick to copy"))
        .clicked()
    {
        ui.ctx().copy_text(data.into());
    }
}
fn interfaces(s: &Value) -> String {
    let active = if s["bootloader"] == true {
        s
    } else {
        &s["build"]
    };
    value(&active["interfaces"])
        .replace("  ·  ", " · ")
        .to_uppercase()
}
pub(super) fn summary(ui: &mut Ui, d: &mut Device, r: Rect) {
    let head = row(r, 0., 40.);
    header(ui, head, "Device summary");
    if link(ui, tail(inset(head, 16.), 80.), "Inspect") {
        d.tab = Tab::Build;
    }
    let s = &d.status;
    let mut body = child(ui, "summary", below(r, 40.));
    egui::ScrollArea::vertical().show(&mut body, |ui| {
        ui.add_space(10.);
        for (name, data) in [
            ("Backend", backend(s).to_owned()),
            ("USB transport", transport(s)),
            ("Interfaces", interfaces(s)),
            ("Attachment", value(&s["attachment"])),
            ("Build", value(&s["build"]["source"])),
        ] {
            pair(ui, name, &data, true);
        }
    });
}
pub(super) fn show(ui: &mut Ui, s: &Value, r: Rect) {
    let b = &s["build"];
    let mid = r.width() * 0.5;
    let left = cell(r, 0., mid);
    let right = rest(r, mid);
    header(ui, row(left, 0., 40.), "Device");
    header(ui, row(right, 0., 40.), "Build");
    let mut device = child(ui, "device", below(left, 40.));
    egui::ScrollArea::vertical().show(&mut device, |ui| {
        ui.add_space(8.);
        pair(ui, "Session", &value(&s["session"]), false);
        pair(ui, "Backend", backend(s), false);
        pair(ui, "Board", &value(&b["board"]), false);
        if s["bootloader"] == true {
            pair(ui, "Mode", "BOOTSEL", false);
        } else {
            pair(ui, "Presence", &value(&b["presence"]), false);
        }
        pair(ui, "Transport", &transport(s), false);
        pair(ui, "USB interfaces", &interfaces(s), false);
        pair(ui, "Attachment", &value(&s["attachment"]), false);
        if s["bootloader"] == true {
            let (vid, pid) = profile::BOOTSEL_IDS;
            pair(ui, "VID / PID", &format!("{vid:04x} / {pid:04x}"), false);
        } else if let (Some(vid), Some(pid)) = (b["vid"].as_u64(), b["pid"].as_u64()) {
            pair(ui, "VID / PID", &format!("{vid:04x} / {pid:04x}"), false);
        }
        let (hid, otp) = if cfg!(target_os = "macos") {
            ("FIDO HID registry ID", "OTP HID registry ID")
        } else {
            ("FIDO HID", "OTP HID")
        };
        for (name, k) in [
            (hid, "hid"),
            (otp, "otp_hid"),
            ("PC/SC reader", "reader"),
            ("Export port", "export_port"),
            ("Recording", "record"),
            ("Control", "control"),
        ] {
            pair(ui, name, &value(&s[k]), false);
        }
    });
    let mut build = child(ui, "build", below(right, 40.));
    egui::ScrollArea::vertical().show(&mut build, |ui| {
        ui.add_space(8.);
        for (name, k) in [
            ("Emulator version", "version"),
            ("Emulator revision", "emulator_revision"),
            ("RS-Key revision", "revision"),
            ("Source", "source"),
            ("Target", "target"),
            ("Control API", "control_api"),
            ("Build ID", "build_id"),
            ("Requested revision", "requested_revision"),
            ("Requested features", "features"),
            ("Active features", "enabled"),
            ("SHA-256", "sha256"),
        ] {
            pair(ui, name, &value(&b[k]), false);
        }
        ui.add_space(12.);
        egui::Frame::NONE
            .inner_margin(16)
            .show(ui, |ui| raw(ui, "Raw build metadata", b));
    });
    vertical(ui, left);
}

impl Desktop {
    pub(super) fn key_settings(&mut self, ctx: &egui::Context) {
        let Some(d) = self
            .last
            .as_ref()
            .and_then(|path| self.devices.get_mut(path))
        else {
            return;
        };
        if !d.settings {
            return;
        }
        let mut library = None;
        let mut build = false;
        let modal = dialog(ctx, ("key-settings", &d.path)).show(ctx, |ui| {
            ui.set_width(562.);
            if modal_title(ui, &format!("Key settings · {}", d.name())) {
                d.settings = false;
            }
            let connection = band(ui, 38.);
            workspace::connection(ui, d, connection);
            ui.spacing_mut().item_spacing.y = 0.;
            egui::ScrollArea::vertical()
                .max_height((ctx.screen_rect().height() - 260.).min(380.))
                .show(ui, |ui| {
                    let s = &d.status;
                    for (field, val) in [
                        ("Board", board(s).to_owned()),
                        ("USB", interfaces(s)),
                        ("Transport", transport(s)),
                        ("Firmware", value(&s["build"]["revision"])),
                        ("Source", value(&s["build"]["source"])),
                        (
                            "Input",
                            if s["bootloader"] == true {
                                "Disabled in BOOTSEL".into()
                            } else if s["panel"] == true {
                                "Touchscreen".into()
                            } else if s["build"]["presence"] == "auto" {
                                "Auto-confirm (test only)".into()
                            } else {
                                "Manual BOOT".into()
                            },
                        ),
                    ] {
                        pair(ui, field, &val, true);
                    }
                    ui.add_space(12.);
                    let edge = band(ui, 1.);
                    line(ui, edge);
                    if s["panel"] == false && !super::board::display_model(s) {
                        let a = band(ui, 56.);
                        label(ui, a, "Button board", body(), INK);
                        let mut pico = d.board.pico.unwrap_or(self.prefs.pico);
                        let old = pico;
                        dropdown(
                            ui,
                            field_rect(a, 208.),
                            "button-board",
                            if pico { "Token2 Pico" } else { "RP2350-One" },
                            |ui| {
                                ui.selectable_value(&mut pico, false, "RP2350-One");
                                ui.selectable_value(&mut pico, true, "Token2 Pico");
                            },
                        );
                        if old != pico {
                            d.board.lock();
                            d.board.pico = Some(pico);
                        }
                        line(ui, a);
                        if d.status["bootloader"] != true {
                            let a = band(ui, 56.);
                            label(ui, a, "Board LED", body(), INK);
                            if button(
                                ui,
                                tail(a, 128.).shrink2(vec2(0., 11.)),
                                "Configure",
                                Icon::Light,
                            )
                            .clicked()
                            {
                                d.settings = false;
                                d.board.edit_led();
                            }
                            line(ui, a);
                        }
                    }
                    if d.active() && session::enabled(&d.status, "bootsel") {
                        let a = band(ui, 56.);
                        label(ui, a, "USB bootloader", body(), INK);
                        let mut button_ui = child(ui, "bootsel", a);
                        if !d.can("bootsel") {
                            button_ui.disable();
                        }
                        if button(
                            &mut button_ui,
                            tail(a, 154.).shrink2(vec2(0., 11.)),
                            "Enter BOOTSEL",
                            Icon::Usb,
                        )
                        .clicked()
                        {
                            d.settings = false;
                            d.confirm = Some(workspace::Destructive::Bootsel);
                        }
                        line(ui, a);
                    }
                    if let Some(id) = d.status["device_id"].as_str() {
                        let a = band(ui, 56.);
                        label(ui, a, "Saved device", body(), INK);
                        if link(ui, tail(a, 146.), "Manage in library") {
                            library = Some(id.to_owned());
                        }
                    }
                });
            ui.add_space(12.);
            let a = band(ui, 35.);
            if link(ui, cell(a, 0., 114.), "Device & build") {
                build = true;
            }
            if control(ui, tail(a, 74.), "Done", Icon::None, PRIMARY).clicked() {
                d.settings = false;
            }
        });
        if modal.should_close() {
            d.settings = false;
        }
        if let Some(id) = library {
            d.settings = false;
            self.library.focus(id);
            self.page = Page::Library;
        } else if build {
            d.settings = false;
            self.switch_view(View::Workbench);
            if let Some(key) = self.last.as_ref().and_then(|p| self.devices.get_mut(p)) {
                key.tab = Tab::Build;
            }
        }
    }
}
