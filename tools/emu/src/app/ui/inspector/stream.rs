// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

pub(super) fn elapsed(v: &Value) -> String {
    v["ms"].as_u64().map_or_else(
        || "—".into(),
        |ms| format!("{:02}:{:02}.{:03}", ms / 60000, ms / 1000 % 60, ms % 1000),
    )
}
pub(super) fn source(v: &Value) -> &'static str {
    match category(v) {
        "Presence" => "Input",
        name => name,
    }
}
pub(super) fn glyph(name: &str) -> Icon {
    match name {
        "Presence" | "Input" => Icon::Touch,
        "CTAPHID" => Icon::Key,
        "CCID" => Icon::Card,
        "OTP HID" => Icon::Hash,
        "USB" | "USB/IP" => Icon::Usb,
        "Test" => Icon::Test,
        "Recording" => Icon::Record,
        _ => Icon::Window,
    }
}
pub(super) fn title(v: &Value) -> String {
    if exchange::is_usb(v) {
        let name = request_title(v).unwrap_or_else(|| number(&v["protocol"]));
        if v["event"] == "usb-response" {
            return match v["status_code"].as_str() {
                Some(code) => format!("{name}  ·  {code}"),
                None => format!("{name}  ·  Reply"),
            };
        }
        return name;
    }
    let event = v["event"].as_str().unwrap_or("Unknown");
    match event {
        "display" => panel::Tab::from_event(v)
            .map_or_else(|| "Display".into(), |tab| format!("Display · {tab:?}")),
        "prompt" if v["purpose"] == "button" => "Button requested".into(),
        "prompt" => "Touch requested".into(),
        "waiting" => "Waiting for input".into(),
        "prompt-closed" => "Request closed".into(),
        _ => {
            let mut s = event.replace('-', " ");
            if let Some(first) = s.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            s
        }
    }
}
pub(super) fn summary(ui: &Ui, r: Rect, v: &Value, font: egui::FontId) {
    let kind = category(v);
    icon(ui, r.left_center() + vec2(8., 0.), glyph(kind), tint(kind));
    label(ui, rest(r, 25.), title(v), font, INK);
}

impl Inspector {
    pub fn open_request(&mut self, request: &Value) {
        self.filter.clear();
        self.applet = None;
        self.category = None;
        self.dirty = true;
        self.filter();
        if let Some(index) = self
            .rows
            .iter()
            .rposition(|v| request.is_string() && v["request"] == *request)
        {
            self.select(index);
            self.reveal = true;
        } else {
            self.latest();
        }
    }

    pub fn recent(&mut self, ui: &mut Ui, r: Rect) -> bool {
        let head = row(r, 0., 30.);
        label(ui, head, "Recent events", strong(16.), INK);
        if link(ui, tail(head, 83.), "View all") {
            self.open_request(&Value::Null);
            return true;
        }
        if self.rows.is_empty() {
            label(ui, row(r, 40., 28.), "No events yet", small(), SUB);
        }
        let height = ((r.height() - 37.) / 4.).clamp(29., 42.);
        let count = (((r.height() - 37.) / height) as usize)
            .min(4)
            .min(self.rows.len());
        for n in 0..count {
            let index = self.rows.len() - 1 - n;
            let v = &self.rows[index];
            let line = row(r, 37. + n as f32 * height, height);
            let name = title(v);
            let res = click(ui, line, ("recent", index), &name);
            if res.hovered() {
                ui.painter()
                    .rect_filled(line.expand2(vec2(7., 0.)), 6, tone(ui, RAISED));
            }
            if res.has_focus() {
                outline(ui, line, BLUE);
            }
            if n + 1 < count {
                fill(
                    ui,
                    cell(row(line, height / 2. + 12., height - 24.), 7.5, 1.),
                    BORDER,
                );
            }
            summary(ui, cell(line, 0., line.width() - 92.), v, body());
            ui.painter().text(
                line.right_center(),
                egui::Align2::RIGHT_CENTER,
                elapsed(v),
                egui::FontId::monospace(12.),
                tone(ui, SUB),
            );
            if res.on_hover_text(name).clicked() {
                self.open_request(&Value::Null);
                self.select(index);
                return true;
            }
        }
        false
    }

    fn tools(&mut self, ui: &mut Ui, r: Rect) {
        let w = if r.width() > 260. { 158. } else { 104. };
        let edit = cell(r, 0., w);
        if input(ui, edit, &mut self.filter, "Find event").changed() {
            self.dirty = true;
        }
        let sources = cell(r, w + 9., 117.);
        dropdown(
            ui,
            sources,
            "source",
            self.category.unwrap_or("All sources"),
            |ui| {
                self.dirty |= ui
                    .selectable_value(&mut self.category, None, "All sources")
                    .changed();
                for &kind in &self.transport.categories {
                    self.dirty |= ui
                        .selectable_value(&mut self.category, Some(kind), kind)
                        .changed();
                }
            },
        );
        if self.dirty {
            self.pause();
            self.transport.evicted = false;
            self.filter();
        }
    }

    fn gap(&self, ui: &mut Ui, r: Rect) -> Rect {
        let gap = self.transport.missing;
        if self.lost > 0 || gap > 0 {
            warning(
                ui,
                row(r, 0., 26.),
                &format!("{} older events evicted  ·  {gap} missing", self.lost),
            );
            below(r, 26.)
        } else {
            r
        }
    }

    pub fn compact(&mut self, ui: &mut Ui, r: Rect) -> bool {
        self.filter();
        let top = row(r, 0., (r.height() * 0.54).round());
        let bar = inset(row(top, 0., 56.), 16.);
        label(ui, bar, "Events", strong(16.), INK);
        if bar.width() > 395. {
            counter(ui, cell(bar, 62., 38.), &self.indices.len().to_string());
        }
        let width = if bar.width() > 550. { 284. } else { 230. };
        self.tools(ui, tail(bar.shrink2(vec2(0., 12.)), width));
        if !self.follow && bar.width() > 450. && link(ui, cell(bar, 104., 78.), "Latest") {
            self.latest();
        }
        let mut a = self.gap(ui, below(top, 56.));
        if self.applet.is_some() {
            if link(
                ui,
                inset(row(a, 0., 26.), 16.),
                &format!(
                    "{} · Clear applet filter",
                    self.applet.as_deref().unwrap_or_default()
                ),
            ) {
                self.applet = None;
                self.dirty = true;
            }
            a = below(a, 26.);
        }
        self.table(ui, a, true);
        line(ui, top);
        self.inspector(ui, below(r, top.height()), false)
    }
    fn inspector(&mut self, ui: &mut Ui, r: Rect, review: bool) -> bool {
        let head = inset(row(r, 0., 52.), 16.);
        let packet = review && matches!(self.category, Some("CTAPHID" | "CCID" | "OTP HID"));
        let name = if packet {
            "Packet details"
        } else if review {
            "Event details"
        } else {
            "Inspector"
        };
        let w = label(ui, head, name, strong(16.), INK);
        let id = ui.id().with(("event-json", review));
        let mut json = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or_default();
        let open = tool(
            ui,
            tail(head.shrink2(vec2(0., 11.)), 30.),
            if review {
                "Expand details"
            } else {
                "Open inspector"
            },
            Icon::Expand,
        )
        .clicked();
        let Some(v) = self.selected.and_then(|i| self.rows.get(i)) else {
            label(
                ui,
                inset(row(r, 54., 30.), 16.),
                if self.transport.evicted {
                    "Selected event evicted"
                } else {
                    "Select an event"
                },
                body(),
                SUB,
            );
            return open;
        };
        if let Some(n) = v["seq"].as_u64() {
            let seq = format!("#{n}");
            if head.width() > w + 266. || packet {
                counter(
                    ui,
                    cell(head, w + 10., (seq.len() as f32 * 7.5 + 14.).min(66.)),
                    &seq,
                );
            }
        }
        let copy = cell(head.shrink2(vec2(0., 11.)), head.width() - 63., 30.);
        if tool(ui, copy, "Copy JSON", Icon::Copy).clicked() {
            ui.ctx().copy_text(format!("{v:#}"));
        }
        if !packet {
            let area = cell(head.shrink2(vec2(0., 12.)), head.width() - 188., 119.);
            ui.painter().rect_filled(area, 8, tone(ui, SIDE));
            outline(ui, area, LINE);
            for (i, key) in ["Fields", "JSON"].iter().enumerate() {
                let a = cell(area.shrink(2.), i as f32 * 58., 57.);
                if click(ui, a, *key, key).clicked() {
                    json = i == 1;
                    ui.data_mut(|d| d.insert_temp(id, json));
                }
                if json == (i == 1) {
                    ui.painter().rect_filled(a, 5, tone(ui, RAISED));
                    outline(ui, a, BORDER);
                }
                ui.painter().text(
                    a.center(),
                    egui::Align2::CENTER_CENTER,
                    *key,
                    egui::FontId::proportional(12.),
                    tone(ui, if json == (i == 1) { INK } else { SUB }),
                );
            }
        }
        let body = below(r, 52.);
        if packet || (exchange::is_usb(v) && !json) {
            details(ui, body, &self.rows, v, true);
        } else {
            let mut inner = child(ui, ("inspect", self.selected, json), inset(body, 19.));
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(&mut inner, |ui| {
                    if json {
                        ui.add(
                            egui::Label::new(egui::RichText::new(format!("{v:#}")).monospace())
                                .selectable(true)
                                .wrap(),
                        );
                        return;
                    }
                    let line = band(ui, 30.);
                    summary(ui, cell(line, 0., line.width() - 93.), v, strong(15.));
                    right(ui, line, source(v), SUB);
                    ui.add_space(8.);
                    for (key, value) in [
                        ("elapsed", Some(elapsed(v))),
                        ("source", Some(source(v).into())),
                        ("kind", v.get("kind").map(number)),
                        ("purpose", v.get("purpose").map(number)),
                        (
                            "request",
                            v["request"]
                                .as_str()
                                .map(|s| s.rsplit('/').next().unwrap_or(s).into()),
                        ),
                        ("result", v.get("result").map(number)),
                        ("attachment", v.get("attachment").map(number)),
                    ] {
                        if let Some(value) = value {
                            let a = band(ui, 26.);
                            label(ui, a, key, egui::FontId::monospace(12.), SUB);
                            label(
                                ui,
                                rest(a, (a.width() * 0.26).max(102.)),
                                value,
                                egui::FontId::monospace(12.),
                                INK,
                            );
                        }
                    }
                    ui.add_space(8.);
                    diff::changes(ui, v);
                    ui.collapsing("Before and after", |ui| diff::split(ui, v));
                });
        }
        open
    }
}

impl Inspector {
    pub(super) fn sequence(&mut self, ui: &mut Ui, r: Rect) -> Option<Rect> {
        let id = ui.id().with("expand-details");
        let expanded = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or_default();
        let packet = matches!(self.category, Some("CTAPHID" | "CCID" | "OTP HID"));
        let width = (r.width() * if packet { 0.25 } else { 0.28 }).max(302.);
        let left = cell(r, 0., width);
        let full = rest(r, width);
        let can_preview = full.width() >= 590. && r.height() >= 165.;
        if expanded && !can_preview {
            if self.inspector(ui, r, true) {
                ui.data_mut(|d| d.insert_temp(id, false));
            }
            return None;
        }
        let monitor = can_preview && !expanded;
        let right = if monitor {
            cell(
                full,
                0.,
                (r.width() * if packet { 0.43 } else { 0.33 })
                    .max(352.)
                    .min(full.width() - 222.),
            )
        } else {
            full
        };
        let bar = inset(row(left, 0., 48.), 12.);
        let mut current = self.category;
        let options = [
            (None, "Events"),
            (
                Some("CTAPHID"),
                if width >= 350. {
                    "CTAPHID log"
                } else {
                    "CTAPHID"
                },
            ),
            (Some("CCID"), "CCID"),
            (Some("OTP HID"), "OTP HID"),
        ];
        tabs(ui, bar, &mut current, &options);
        if current != self.category {
            self.category = current;
            self.applet = None;
            self.pause();
            self.dirty = true;
            self.transport.evicted = false;
            self.filter();
        }
        if width > 345. {
            counter(ui, tail(bar, 40.), &self.indices.len().to_string());
        }
        let a = self.gap(ui, row(left, 48., left.height() - 48.));
        if self.indices.is_empty() {
            label(
                ui,
                inset(row(a, 10., 35.), 16.),
                "No matching events",
                body(),
                SUB,
            );
        }
        let mut items = child(ui, "steps", a);
        let h = if packet {
            if self.dense { 55. } else { 62. }
        } else if self.dense {
            31.
        } else {
            38.
        } + 5. * f32::from(self.spacing);
        let scroll = self.rows_scroll(&items, ("sequence", self.category), h);
        scroll.show_rows(&mut items, h, self.indices.len(), |ui, range| {
            for n in range {
                let index = self.indices[n];
                let v = &self.rows[index];
                let r = band(ui, h);
                let name = title(v);
                let res = click(ui, r, ("step", index, v["seq"].as_u64()), &name);
                selected(ui, r, &res, self.selected == Some(index));
                let a = inset(r, 17.);
                let head = if packet { row(a, 6., 24.) } else { a };
                let title_rect = cell(head, 0., a.width() - 84.);
                if packet {
                    let reply = v["event"] == "usb-response";
                    let color = if reply { GOOD } else { BLUE };
                    let pos = a.left_center() + vec2(6., 0.);
                    if reply {
                        ui.painter().text(
                            pos,
                            egui::Align2::CENTER_CENTER,
                            "←",
                            egui::FontId::proportional(18.),
                            tone(ui, color),
                        );
                    } else {
                        icon(ui, pos, Icon::Arrow, color);
                    }
                    label(
                        ui,
                        rest(title_rect, 25.),
                        if self.category == Some("CCID") {
                            request_title(v).unwrap_or_else(|| name.clone())
                        } else {
                            v["operation"].as_str().unwrap_or(&name).to_owned()
                        },
                        strong(14.),
                        INK,
                    );
                    let dir = if reply { "IN" } else { "OUT" };
                    let len = v["length"]
                        .as_u64()
                        .map(|n| format!("  ·  {n} B"))
                        .unwrap_or_default();
                    let code = v["status_code"]
                        .as_str()
                        .map(|s| format!("  ·  {s}"))
                        .unwrap_or_default();
                    label(
                        ui,
                        rest(row(a, 30., 22.), 25.),
                        format!("{dir}{len}{code}"),
                        egui::FontId::monospace(11.5),
                        SUB,
                    );
                } else {
                    summary(ui, title_rect, v, small());
                }
                ui.painter().text(
                    head.right_center(),
                    egui::Align2::RIGHT_CENTER,
                    elapsed(v),
                    egui::FontId::monospace(11.5),
                    tone(ui, SUB),
                );
                if res
                    .on_hover_text(format!("#{}  {name}", number(&v["seq"])))
                    .clicked()
                {
                    self.select(index);
                }
            }
        });
        vertical(ui, left);
        if self.inspector(ui, right, true) {
            ui.data_mut(|d| d.insert_temp(id, !expanded));
        }
        if monitor {
            vertical(ui, right);
            Some(rest(full, right.width()))
        } else {
            None
        }
    }
}
