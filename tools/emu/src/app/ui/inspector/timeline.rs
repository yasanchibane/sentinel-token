// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use std::collections::BTreeMap;

const LANES: [(&str, egui::Color32); 6] = [
    ("USB/IP", GOOD),
    ("CTAPHID", BLUE),
    ("CCID", VIOLET),
    ("OTP HID", TEAL),
    ("Input", AMBER),
    ("Session", SUB),
];

#[derive(Default)]
pub(super) struct Transport {
    pub clock: Option<f64>,
    pub evicted: bool,
    speed: usize,
    marks: Vec<Mark>,
    playback: Vec<usize>,
    lanes: Vec<usize>,
    range: Option<(u64, u64)>,
    pub missing: u64,
    pub categories: std::collections::BTreeSet<&'static str>,
    pub apps: std::collections::BTreeSet<String>,
}

struct Mark {
    time: Option<u64>,
    index: usize,
    lane: usize,
    end: Option<u64>,
    segment: usize,
}

fn lane(v: &Value) -> usize {
    match category(v) {
        "USB" => 0,
        "CTAPHID" => 1,
        "CCID" => 2,
        "OTP HID" => 3,
        "Presence" => 4,
        _ => 5,
    }
}
const SPEED: [f64; 3] = [1., 2., 0.5];

impl Transport {
    fn rebuild(&mut self, rows: &VecDeque<Value>, indices: &[usize]) {
        self.marks.clear();
        self.lanes.clear();
        self.range = None;
        self.missing = 0;
        self.categories.clear();
        self.apps.clear();
        let mut segment = 0;
        let mut connected: Option<(usize, u64)> = None;
        let mut requests = BTreeMap::new();
        let mut prompts = BTreeMap::new();
        let mut visible = indices.iter().copied().peekable();
        for (index, v) in rows.iter().enumerate() {
            let time = v["ms"].as_u64();
            let gap = v["gap"].as_u64().unwrap_or_default();
            self.missing = self.missing.saturating_add(gap);
            if gap > 0 || time.is_none() {
                segment += 1;
                requests.clear();
                prompts.clear();
                connected = None;
            }
            let attachment = v["attachment"]
                .as_u64()
                .or_else(|| v["after"]["attachment"].as_u64());
            if let Some((start, id)) = connected {
                let attached = attachment == Some(id);
                if attached
                    && (v["usb"] == true || v["event"] == "disconnected")
                    && self.marks[start].time < time
                {
                    self.marks[start].end = time;
                }
                if !attached || v["usb"] != true {
                    connected = None;
                }
            }
            self.categories.insert(category(v));
            if let Some(app) = v["applet"].as_str() {
                self.apps.insert(app.to_owned());
            }
            if visible.peek() != Some(&index) {
                continue;
            }
            visible.next();
            let lane = lane(v);
            if let Some(ms) = time {
                let (lo, hi) = self.range.get_or_insert((ms, ms));
                *lo = (*lo).min(ms);
                *hi = (*hi).max(ms);
                if !self.lanes.contains(&lane) {
                    self.lanes.push(lane);
                }
            }
            let at = self.marks.len();
            if v["event"] == "connected" && v["usb"] == true && time.is_some() {
                connected = attachment.map(|id| (at, id));
            }
            let pair = match v["event"].as_str() {
                Some("usb-request") => {
                    if let Some(seq) = v["seq"].as_u64() {
                        requests.insert((lane, attachment, seq), at);
                    }
                    None
                }
                Some("usb-response") => v["request_seq"]
                    .as_u64()
                    .and_then(|seq| requests.remove(&(lane, attachment, seq))),
                Some("waiting" | "prompt") => {
                    if let Some(req) = v["request"].as_str() {
                        prompts.entry((attachment, req)).or_insert(at);
                    }
                    None
                }
                Some("confirmed" | "cancelled" | "denied" | "timeout" | "prompt-closed") => {
                    v["request"]
                        .as_str()
                        .and_then(|req| prompts.remove(&(attachment, req)))
                }
                _ => None,
            };
            if let Some(start) = pair
                && self.marks[start].time < time
            {
                self.marks[start].end = time;
            }
            self.marks.push(Mark {
                index,
                lane,
                time,
                segment,
                end: None,
            });
        }
        self.lanes.sort_unstable();
    }
}

impl Inspector {
    pub(super) fn rebuild_timeline(&mut self) {
        // Protocol tabs narrow the log and stepping, keeping the other lanes in view.
        self.transport.rebuild(&self.rows, &self.indices);
        self.transport.playback.clear();
        self.indices.clear();
        for (at, mark) in self.transport.marks.iter().enumerate() {
            if self
                .category
                .is_none_or(|k| category(&self.rows[mark.index]) == k)
            {
                self.indices.push(mark.index);
                self.transport.playback.push(at);
            }
        }
    }
    pub fn pause(&mut self) {
        self.transport.clock = None;
    }
    fn position(&self) -> Option<usize> {
        self.indices.binary_search(&self.selected?).ok()
    }
    fn play(&mut self, now: f64) {
        if self.indices.is_empty() {
            return;
        }
        let start = match self.position() {
            Some(p) if p + 1 < self.indices.len() => p,
            _ => 0,
        };
        self.select(self.indices[start]);
        self.reveal = true;
        self.transport.clock = Some(now);
    }
    fn advance(&mut self, now: f64) {
        let Some(mut clock) = self.transport.clock else {
            return;
        };
        let Some(mut pos) = self.position() else {
            self.pause();
            return;
        };
        let step = |n: usize| {
            self.transport
                .playback
                .get(n)
                .map(|&i| &self.transport.marks[i])
        };
        loop {
            let (Some(a), Some(b)) = (step(pos), step(pos + 1)) else {
                self.pause();
                return;
            };
            let (Some(t0), Some(t1)) = (a.time, b.time) else {
                self.pause();
                return;
            };
            if a.segment != b.segment || t1 < t0 {
                self.pause();
                return;
            }
            let due = clock + (t1 - t0) as f64 / (1000. * SPEED[self.transport.speed]);
            if now < due {
                return;
            }
            self.selected = Some(b.index);
            self.reveal = true;
            clock = due;
            self.transport.clock = Some(due);
            pos += 1;
        }
    }

    fn toolbar(&mut self, ui: &mut Ui, r: Rect) {
        fill(ui, r, SIDE);
        line(ui, r);
        let a = inset(row(r, (r.height() - 32.) / 2., 32.), 24.);
        let now = ui.input(|i| i.time);
        self.advance(now);
        let pos = self.position().unwrap_or_default();
        let playing = self.transport.clock.is_some();
        let title = if playing { "Pause" } else { "Play" };
        let step = |ui: &mut Ui, x, name, icon| tool(ui, cell(a, x, 30.), name, icon).clicked();
        let back = step(ui, 0., "Previous", Icon::Back);
        if (back || step(ui, 74., "Next", Icon::Forward)) && !self.indices.is_empty() {
            self.select(
                self.indices[if back {
                    pos.saturating_sub(1)
                } else {
                    (pos + 1).min(self.indices.len() - 1)
                }],
            );
            self.reveal = true;
        }
        let play = cell(a, 36., 32.);
        ui.painter()
            .circle_filled(play.center(), 16., tone(ui, PRIMARY));
        icon(
            ui,
            play.center(),
            if playing { Icon::Pause } else { Icon::Run },
            ON_ACTION,
        );
        let res = click(ui, play, "play", title);
        if res.has_focus() {
            outline(ui, play, INK);
        }
        if res.on_hover_text(title).clicked() {
            if playing {
                self.pause();
            } else {
                self.play(now);
            }
        }
        if button(
            ui,
            cell(a, 114., 52.),
            &format!("{}×", SPEED[self.transport.speed]),
            Icon::None,
        )
        .clicked()
        {
            self.transport.speed = (self.transport.speed + 1) % SPEED.len();
            if playing {
                self.transport.clock = Some(now);
            }
        }
        if self.transport.clock.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(32));
        }
        let current = self.selected.and_then(|i| self.rows[i]["ms"].as_u64());
        let to_time = |ms: Option<u64>| {
            ms.map_or_else(
                || "unknown".into(),
                |n| format!("{:02}:{:02}.{:03}", n / 60000, n / 1000 % 60, n % 1000),
            )
        };
        let end = self.transport.range.map(|(_, hi)| hi);
        let caption = if self.transport.evicted {
            "Selected event evicted".into()
        } else {
            format!("{}  /  {}", to_time(current), to_time(end))
        };
        label(
            ui,
            cell(a, 185., 211.),
            caption,
            mono(),
            if self.transport.evicted { AMBER } else { INK },
        );
        let mut tools = child(
            ui,
            "protocols",
            tail(a, if a.width() > 1100. { 584. } else { 490. }),
        );
        tools.spacing_mut().interact_size.y = a.height();
        tools.horizontal_centered(|ui| {
            let width = if a.width() > 1100. { 166. } else { 96. };
            self.dirty |= ui
                .add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text("Find event")
                        .margin(egui::Margin::symmetric(8, 7))
                        .vertical_align(egui::Align::Center)
                        .desired_width(width),
                )
                .changed();
            combo(
                "applet",
                112.,
                self.applet.as_deref().unwrap_or("All applets"),
            )
            .show_ui(ui, |ui| {
                self.dirty |= ui
                    .selectable_value(&mut self.applet, None, "All applets")
                    .changed();
                for app in &self.transport.apps {
                    self.dirty |= ui
                        .selectable_value(&mut self.applet, Some(app.clone()), app)
                        .changed();
                }
            });
            if self.filtering() && ui.button("Clear").clicked() {
                self.applet = None;
                self.filter.clear();
                self.category = None;
                self.dirty = true;
            }
            if !self.saved() && ui.selectable_label(self.follow, "Follow live").clicked() {
                if self.follow {
                    self.follow = false;
                } else {
                    self.latest();
                }
            }
            ui.menu_button("Navigate", |ui| {
                ui.set_width(460.);
                let source = band(ui, 42.);
                label(ui, inset(source, 10.), "Event source", small(), INK);
                dropdown(
                    ui,
                    field_rect(source, 188.),
                    "source-filter",
                    self.category.unwrap_or("All sources"),
                    |ui| {
                        self.dirty |= ui
                            .selectable_value(&mut self.category, None, "All sources")
                            .changed();
                        for &name in &self.transport.categories {
                            self.dirty |= ui
                                .selectable_value(&mut self.category, Some(name), name)
                                .changed();
                        }
                    },
                );
                let r = band(ui, 44.);
                self.navigate(ui, r);
                if ui.button("Latest").clicked() {
                    self.latest();
                    ui.close();
                }
            });
        });
        if self.dirty {
            self.pause();
            self.transport.evicted = false;
            self.filter();
        }
    }

    pub(super) fn timeline(&mut self, ui: &mut Ui, r: Rect) -> Rect {
        self.filter();
        let bar = if r.height() > 590. { 58. } else { 44. };
        self.toolbar(ui, row(r, 0., bar));
        let area = below(r, bar);
        let Some((lo, hi)) = self.transport.range else {
            return area;
        };
        let lanes = &self.transport.lanes;
        let h = ((area.height() - 238.) / (lanes.len() + 1) as f32).clamp(
            16.,
            (ui.ctx().screen_rect().height() * 0.038).clamp(26., 40.),
        );
        let height = h * (lanes.len() + 1) as f32 + 12.;
        if area.height() < 288. {
            return area;
        }
        let plot = row(area, 0., height);
        fill(ui, plot, SIDE);
        let graph = cell(plot, 128., plot.width() - 160.);
        icon(ui, plot.min + vec2(32., h / 2.), Icon::Clock, SUB);
        label(ui, rest(row(plot, 0., h), 56.), "Time", small(), SUB);
        let x = |ms: u64| graph.left() + graph.width() * (ms - lo) as f32 / (hi - lo).max(1) as f32;
        let p = ui.painter();
        for (i, &n) in lanes.iter().enumerate() {
            let strip = row(plot, h + i as f32 * h, h);
            icon(
                ui,
                strip.left_center() + vec2(32., 0.),
                stream::glyph(LANES[n].0),
                SUB,
            );
            label(ui, rest(strip, 56.), LANES[n].0, small(), SUB);
            p.rect_filled(
                cell(strip, 128., graph.width()).shrink2(vec2(0., 2.)),
                5,
                tone(ui, HEAD),
            );
        }
        for tick in 0..8 {
            let ms = lo + (hi - lo) / 8 * tick;
            if tick > 0 && ms == lo {
                break;
            }
            let xpos = x(ms);
            p.vline(
                xpos,
                plot.y_range(),
                egui::Stroke::new(1_f32, tone(ui, LINE)),
            );
            label(
                ui,
                Rect::from_min_size(egui::pos2(xpos + 5., plot.top()), vec2(98., h)),
                format!("{:.2}s", ms as f64 / 1000.),
                egui::FontId::monospace(11.5),
                MUTED,
            );
        }
        let res = ui
            .interact(graph, ui.id().with("seek"), egui::Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let mut near = None;
        let mut best = f32::INFINITY;
        let pointer = res.hover_pos().or_else(|| res.interact_pointer_pos());
        let mut cursor = None;
        let mut last = [f32::NEG_INFINITY; LANES.len()];
        for mark in &self.transport.marks {
            let Some(time) = mark.time else {
                continue;
            };
            let Some(n) = lanes.iter().position(|k| *k == mark.lane) else {
                continue;
            };
            let left = x(time);
            let strip = row(graph, h + h * n as f32, h);
            let color = LANES[mark.lane].1;
            let right = mark.end.map_or(left, |t| x(t.min(hi)));
            if self.selected == Some(mark.index) {
                cursor = Some(left);
            }
            if let Some(pt) = pointer {
                let distance = (pt.x - left).abs()
                    + if pt.y < graph.top() + h {
                        0.
                    } else {
                        (pt.y - strip.center().y).abs() * 3.
                    };
                if distance < best {
                    best = distance;
                    near = Some(mark.index);
                }
            }
            if right > left + 2. {
                let bar =
                    Rect::from_x_y_ranges(left..=right, strip.y_range()).shrink2(vec2(0., 3.));
                p.rect_filled(bar, 3, tone(ui, color).gamma_multiply(0.16));
                if bar.width() > 65. && h >= 22. {
                    let v = &self.rows[mark.index];
                    label(
                        ui,
                        inset(bar, 8.),
                        v["operation"]
                            .as_str()
                            .unwrap_or(if v["event"] == "connected" {
                                "Connected"
                            } else if mark.lane == 4 {
                                "Waiting for input"
                            } else {
                                "USB"
                            }),
                        egui::FontId::monospace(12.),
                        color,
                    );
                }
            }
            if (left - last[mark.lane]).abs() > 2. {
                last[mark.lane] = left;
                fill(
                    ui,
                    Rect::from_center_size(egui::pos2(left, strip.center().y), vec2(3., h - 8.)),
                    color,
                );
            }
        }
        if let Some(xpos) = cursor {
            p.rect_filled(
                Rect::from_center_size(egui::pos2(xpos, plot.top() + 11.), vec2(12., 12.)),
                3,
                tone(ui, BLUE),
            );
            p.vline(
                xpos,
                plot.y_range(),
                egui::Stroke::new(1.5_f32, tone(ui, BLUE)),
            );
        }
        if let Some(index) = near {
            let v = &self.rows[index];
            let tip = format!(
                "#{}  {} ms  {}",
                number(&v["seq"]),
                number(&v["ms"]),
                number(&v["event"])
            );
            if res.clicked() || res.dragged() {
                if self.category.is_some_and(|k| k != category(v)) {
                    self.category = None;
                    self.dirty = true;
                    self.filter();
                }
                self.select(index);
                self.reveal = true;
            }
            res.on_hover_text(tip);
        }
        line(ui, plot);
        below(area, height)
    }
}

#[cfg(test)]
#[path = "timeline_tests.rs"]
mod tests;
