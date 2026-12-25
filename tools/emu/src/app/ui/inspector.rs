// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

mod exchange;
mod monitor;
mod packet;
mod stream;
mod timeline;
use super::*;
use std::collections::VecDeque;

const HISTORY: usize = 512;
#[derive(Default)]
pub(super) struct Inspector {
    session: String,
    cursor: u64,
    lost: u64,
    rows: VecDeque<Value>,
    transport: timeline::Transport,
    applet: Option<String>,
    filter: String,
    spacing: i8,
    dense: bool,
    device: String,
    selected: Option<usize>,
    saved: Option<Value>,
    source: PathBuf,
    category: Option<&'static str>,
    follow: bool,
    indices: Vec<usize>,
    dirty: bool,
    reveal: bool,
}

impl Inspector {
    pub fn density(&mut self, compact: bool) {
        if compact != self.dense {
            self.dense = compact;
            self.reveal();
        }
    }
    pub fn from_report(path: &Path) -> Result<Self> {
        let mut data = report::load(path)?;
        let mut rows: VecDeque<Value> = serde_json::from_value(data["events"].take())?;
        for row in &mut rows {
            if let Some(fields) = row.as_object_mut() {
                for name in requests::LIVE_FIELDS {
                    fields.remove(*name);
                }
            }
        }
        Ok(Self {
            device: data["build"]["device_id"]
                .as_str()
                .unwrap_or_default()
                .into(),
            session: data["session"].as_str().unwrap_or_default().into(),
            rows,
            selected: Some(0),
            dirty: true,
            source: path.into(),
            saved: Some(data),
            ..Default::default()
        })
    }
    pub fn saved(&self) -> bool {
        self.saved.is_some()
    }
    pub fn live(status: &Value) -> Self {
        Self {
            device: status["device_id"].as_str().unwrap_or_default().into(),
            session: status["session"].as_str().unwrap_or_default().into(),
            follow: true,
            dirty: true,
            ..Default::default()
        }
    }
    pub fn reveal(&mut self) {
        self.reveal = true;
    }
    pub fn cursor(&self) -> u64 {
        self.cursor
    }
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn last_cycle(&self) -> Option<&Value> {
        self.rows
            .iter()
            .rev()
            .find(|r| r["event"].as_str().is_some_and(|s| s.starts_with("cycle-")))
    }
    pub fn append(&mut self, rows: &[Value]) -> Result<()> {
        for row in rows {
            ensure!(
                row["session"] == self.session,
                "session changed during refresh"
            );
            let seq = row["seq"].as_u64().context("missing event sequence")?;
            if seq <= self.cursor {
                continue;
            }
            let gap = seq - self.cursor - 1;
            let mut item = report::sample(
                row,
                self.rows.back().filter(|_| gap == 0),
                u128::from(row["ms"].as_u64().unwrap_or(0)),
            );
            if exchange::is_usb(row) {
                for &k in requests::LIVE_FIELDS.iter().chain(["masked"].iter()) {
                    if let Some(value) = row.get(k) {
                        item[k] = value.clone();
                    }
                }
            }
            if gap > 0 || self.cursor == 0 {
                item["before"] = Value::Null;
                if gap > 0 {
                    item["gap"] = json!(gap);
                }
            }
            if row.get("ms").is_none() {
                item["ms"] = Value::Null;
            }
            self.dirty = true;
            self.cursor = seq;
            self.rows.push_back(item);
            if self.rows.len() > HISTORY {
                self.rows.pop_front();
                self.lost += 1;
                if self.selected == Some(0) && !self.follow {
                    self.transport.evicted = true;
                    self.pause();
                }
                self.selected = self.selected.and_then(|i| i.checked_sub(1));
            }
        }
        Ok(())
    }

    fn filter(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let needle = self.filter.trim().to_ascii_lowercase();
        self.indices = self
            .rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| {
                let found = needle.is_empty()
                    || self.session == needle
                    || self.device == needle
                    || needle
                        .strip_prefix('#')
                        .and_then(|s| s.parse::<u64>().ok())
                        .is_some_and(|seq| {
                            ["seq", "request_seq", "origin_seq"]
                                .iter()
                                .any(|key| row[*key].as_u64() == Some(seq))
                        })
                    || [
                        "event",
                        "request",
                        "attempt",
                        "iteration",
                        "kind",
                        "purpose",
                        "result",
                        "status_code",
                        "decoded",
                        "rp_id",
                        "algorithms",
                        "extensions",
                        "operation",
                        "applet",
                        "aid",
                        "object",
                        "slot",
                        "header",
                        "protocol",
                    ]
                    .iter()
                    .filter_map(|key| row.get(key))
                    .any(|v| v.to_string().to_ascii_lowercase().contains(&needle));
                (found && self.applet.as_ref().is_none_or(|app| row["applet"] == *app)).then_some(i)
            })
            .collect();
        self.rebuild_timeline();
        if self.transport.evicted && !self.follow {
            return;
        }
        if self.follow {
            self.selected = self.indices.last().copied();
            self.reveal = true;
        } else if self
            .selected
            .is_none_or(|i| self.indices.binary_search(&i).is_err())
        {
            self.selected = self.indices.first().copied();
            self.reveal = true;
        }
    }
    fn select(&mut self, index: usize) {
        self.pause();
        self.transport.evicted = false;
        self.selected = Some(index);
        self.follow = false;
    }
    fn latest(&mut self) {
        self.pause();
        self.transport.evicted = false;
        self.follow = !self.saved();
        self.selected = self.indices.last().copied();
        self.reveal = true;
    }
    fn controls(&mut self, ui: &mut Ui, r: Rect) {
        self.filter();
        line(ui, r);
        let r = inset(row(r, 12., 32.), 16.);
        let w = (r.width() - 490.).clamp(150., 320.);
        if input(
            ui,
            cell(r, 0., w),
            &mut self.filter,
            "Search events or requests",
        )
        .changed()
        {
            self.dirty = true;
        }
        dropdown(
            ui,
            cell(r, w + 8., 132.),
            "type",
            self.category.unwrap_or("All events"),
            |ui| {
                self.dirty |= ui
                    .selectable_value(&mut self.category, None, "All events")
                    .changed();
                for &kind in &self.transport.categories {
                    self.dirty |= ui
                        .selectable_value(&mut self.category, Some(kind), kind)
                        .changed();
                }
            },
        );
        if self.filtering() && button(ui, cell(r, w + 148., 55.), "Clear", Icon::None).clicked() {
            self.filter.clear();
            self.category = None;
            self.applet = None;
            self.dirty = true;
        }
        if self.dirty {
            self.pause();
            self.transport.evicted = false;
        }
        self.filter();
        label(
            ui,
            cell(r, w + 211., 92.),
            format!("{} / {}", self.indices.len(), self.rows.len()),
            small(),
            SUB,
        );
        if !self.saved()
            && ui
                .place(
                    cell(r, r.width() - 166., 100.),
                    egui::Checkbox::new(&mut self.follow, "Follow live"),
                )
                .changed()
            && self.follow
        {
            self.latest();
        }
        if button(ui, tail(r, 58.), "Latest", Icon::None).clicked() {
            self.latest();
        }
    }
    fn navigate(&mut self, ui: &mut Ui, r: Rect) {
        let Some(pos) = self
            .selected
            .and_then(|i| self.indices.binary_search(&i).ok())
        else {
            return;
        };
        let end = self.indices.len() - 1;
        let mut next = pos;
        let r = inset(row(r, 8., 28.), 12.);
        let offset = if r.width() > 425. {
            for (x, label, delta) in [(0., "−", -1), (34., "+", 1)] {
                if button(ui, cell(r, x, 30.), label, Icon::None)
                    .on_hover_text("Timeline spacing")
                    .clicked()
                {
                    self.spacing = (self.spacing + delta).clamp(-1, 4);
                    self.reveal = true;
                }
            }
            72.
        } else {
            0.
        };
        if end > 0 {
            ui.place(
                cell(r, offset, (r.width() - 237. - offset).max(20.)),
                egui::Slider::new(&mut next, 0..=end).show_value(false),
            );
        }
        for (x, label, forward) in [(228., "‹ !", false), (186., "! ›", true)] {
            if button(ui, cell(r, r.width() - x, 36.), label, Icon::None)
                .on_hover_text(if forward {
                    "Next error"
                } else {
                    "Previous error"
                })
                .clicked()
            {
                let errors = self
                    .indices
                    .iter()
                    .enumerate()
                    .filter(|(_, idx)| {
                        let e = self.rows[**idx]["event"].as_str().unwrap_or_default();
                        e.ends_with("failed")
                            || matches!(e, "timeout" | "denied" | "cancelled" | "usb-lost")
                    })
                    .map(|(i, _)| i);
                next = if forward {
                    errors.into_iter().find(|i| *i > pos)
                } else {
                    errors.rev().find(|i| *i < pos)
                }
                .unwrap_or(pos);
            }
        }
        for (x, w, name, to) in [
            (138., 76., "Previous", pos.saturating_sub(1)),
            (54., 54., "Next", (pos + 1).min(end)),
        ] {
            let b = cell(r, r.width() - x, w);
            let mut action = child(ui, name, b);
            if to == pos {
                action.disable();
            }
            if button(&mut action, b, name, Icon::None).clicked() {
                next = to;
            }
        }
        if next != pos {
            self.select(self.indices[next]);
            self.reveal = true;
        }
    }
    fn rows_scroll(&mut self, ui: &Ui, id: impl std::hash::Hash, height: f32) -> egui::ScrollArea {
        let id = ui.id().with(id);
        let mut scroll = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .id_salt(id);
        let viewport = ui.available_height();
        let size = id.with("viewport");
        let resized = ui.data_mut(|d| {
            let previous = d.get_temp::<f32>(size);
            d.insert_temp(size, viewport);
            previous != Some(viewport)
        });
        if (self.reveal || resized)
            && let Some(n) = self
                .selected
                .and_then(|i| self.indices.binary_search(&i).ok())
        {
            scroll = scroll.vertical_scroll_offset(((n + 1) as f32 * height - viewport).max(0.));
            self.reveal = false;
        }
        scroll
    }
    fn table(&mut self, ui: &mut Ui, r: Rect, compact: bool) {
        let cols = row(r, 0., 32.);
        fill(ui, cols, SIDE);
        line(ui, cols);
        event_row(ui, inset(cols, 16.), None);
        if self.indices.is_empty() {
            label(
                ui,
                inset(row(r, 40., 36.), 16.),
                if self.rows.is_empty() {
                    "No events yet"
                } else {
                    "No matching events"
                },
                body(),
                SUB,
            );
            return;
        }
        let mut items = child(ui, "rows", below(r, 32.));
        let height = if compact {
            if self.dense { 27. } else { 34. }
        } else {
            (if self.dense { 30. } else { 36. }) + 6. * f32::from(self.spacing)
        };
        let scroll = self.rows_scroll(&items, ("timeline", compact), height);
        scroll.show_rows(&mut items, height, self.indices.len(), |ui, range| {
            for n in range {
                let i = self.indices[n];
                let r = band(ui, height);
                let item = &self.rows[i];
                let name = item["event"].as_str().unwrap_or("Unknown");
                let res = click(ui, r, ("event", item["seq"].as_u64(), i), name);
                selected(ui, r, &res, self.selected == Some(i));
                event_row(ui, inset(r, 16.), Some(item));
                let tip = format!("{name}    {} ms\n{}", item["ms"], context(item));
                if res.on_hover_text(tip).clicked() {
                    self.select(i);
                }
            }
        });
    }
    fn stream(&mut self, ui: &mut Ui, r: Rect, compact: bool) -> bool {
        self.filter();
        let h = row(r, 0., 40.);
        let name = if compact {
            "Session events"
        } else {
            "Event stream"
        };
        header(ui, h, &format!("{name}    {}", self.rows.len()));
        let open = compact && link(ui, tail(inset(h, 16.), 124.), "Inspect events");
        let mut body = below(r, 40.);
        let gap = self.transport.missing;
        if self.lost > 0 || gap > 0 || compact && self.filtering() {
            let status = if self.lost > 0 || gap > 0 {
                format!("{} older events evicted  ·  {gap} missing", self.lost)
            } else {
                format!("Filtered    {} / {}", self.indices.len(), self.rows.len())
            };
            warning(ui, row(body, 0., 26.), &status);
            body = below(body, 26.);
        }
        self.table(ui, body, compact);
        open
    }
    fn filtering(&self) -> bool {
        !self.filter.is_empty() || self.category.is_some() || self.applet.is_some()
    }
    pub fn show(&mut self, ui: &mut Ui) {
        self.layout(ui, self.saved());
    }
    pub fn review(&mut self, ui: &mut Ui) -> Option<Rect> {
        let r = self.timeline(ui, ui.max_rect());
        self.sequence(ui, r)
    }
    fn layout(&mut self, ui: &mut Ui, review: bool) {
        let mut r = ui.max_rect();
        if let Some(data) = &self.saved {
            let h = row(r, 0., 76.);
            let a = inset(h, 16.);
            label(
                ui,
                row(a, 6., 34.),
                data["attempt"].as_u64().map_or_else(
                    || "Recorded session    ·    Read only".to_owned(),
                    |n| format!("Recorded session    ·    Attempt {n}    ·    Read only"),
                ),
                title(),
                INK,
            );
            let sub = format!(
                "{}   ·   {}   ·   {} ms   ·   {}   ·   {}",
                backend(data),
                number(&data["transport"]),
                number(&data["duration_ms"]),
                self.session,
                self.source.display()
            );
            label(ui, row(a, 39., 28.), &sub, small(), SUB);
            ui.interact(h, ui.id().with("path"), egui::Sense::hover())
                .on_hover_text(sub);
            line(ui, h);
            r = below(r, 76.);
            if data["complete"] != true || data["truncated"] == true {
                warning(
                    ui,
                    row(r, 0., 28.),
                    &format!(
                        "{}   ·   {} omitted events   ·   Times cover retained events only",
                        if data["complete"] == true {
                            "Truncated recording"
                        } else {
                            "Incomplete recording"
                        },
                        data["omitted"].as_u64().unwrap_or_default()
                    ),
                );
                r = below(r, 28.);
            }
            let stats = &data["stats"];
            let count = |key: &str| stats[key].as_u64().unwrap_or_default();
            let open = count("open_requests").saturating_add(count("open_exchanges"));
            let unmatched = count("unmatched_ends").saturating_add(count("unmatched_responses"));
            let mut metrics = child(ui, "timing", inset(row(r, 0., 145.), 16.));
            let out = metrics.collapsing(format!("Device and timings    ·    {open} open requests    ·    {unmatched} unmatched ends"), |ui| {
                egui::ScrollArea::vertical()
                    .max_height(102.)
                    .id_salt("metrics")
                    .show(ui, |ui| {
                        ui.monospace(format!("{:#}\n{:#}", data["build"], data["stats"]));
                    });
            });
            r = below(r, if out.fully_open() { 145. } else { 30. });
        }
        if review {
            r = self.timeline(ui, r);
            if let Some(view) = self.sequence(ui, r) {
                let display = self
                    .saved
                    .as_ref()
                    .and_then(|s| s["build"]["board"].as_str())
                    .is_some_and(|b| b != "default");
                self.monitor(ui, view, display, false, None, true);
            }
            return;
        }
        self.controls(ui, row(r, 0., 56.));
        let body = below(r, 56.);
        let width = (body.width() * 0.43).max(325.);
        let left = cell(body, 0., width);
        let right = rest(body, width);
        self.stream(ui, row(left, 0., left.height() - 44.), false);
        self.navigate(ui, footer(left, 44.));
        vertical(ui, left);
        let h = row(right, 0., 58.);
        fill(ui, h, HEAD);
        line(ui, h);
        let a = inset(h, 16.);
        label(ui, row(a, 5., 24.), "Event inspector", style::body(), INK);
        if let Some(v) = self.selected.and_then(|i| self.rows.get(i)) {
            label(
                ui,
                row(a, 27., 24.),
                match v["seq"].as_u64() {
                    Some(n) => format!("Sequence #{n}  ·  {} ms", number(&v["ms"])),
                    None => format!("{} ms", number(&v["ms"])),
                },
                mono(),
                SUB,
            );
            if button(ui, tail(row(a, 15., 28.), 110.), "Copy JSON", Icon::Copy).clicked() {
                ui.ctx().copy_text(format!("{v:#}"));
            }
            details(ui, below(right, 58.), &self.rows, v, true);
        }
    }
}
fn number(v: &Value) -> String {
    metadata::value(v)
}
fn context(v: &Value) -> String {
    [
        "applet",
        "operation",
        "rp_id",
        "kind",
        "purpose",
        "request",
        "iteration",
    ]
    .iter()
    .filter_map(|k| {
        v.get(k)
            .filter(|v| !v.is_null())
            .map(|v| format!("{k} {}", number(v)))
    })
    .collect::<Vec<_>>()
    .join("   ")
}
fn details(ui: &mut Ui, r: Rect, rows: &VecDeque<Value>, v: &Value, full: bool) {
    let mut inner = child(ui, ("detail", full, v["seq"].as_u64()), inset(r, 16.));
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(&mut inner, |ui| {
            ui.add_space(10.);
            let pair = exchange::Pair::find(rows, v);
            let title =
                request_title(pair.request.unwrap_or(v)).unwrap_or_else(|| number(&v["event"]));
            let font = strong(if full { 16. } else { 14. });
            ui.add(
                egui::Label::new(egui::RichText::new(title).font(font).color(tone(ui, INK))).wrap(),
            );
            let category = category(v);
            let meta = band(ui, 26.);
            let sub = if exchange::is_usb(v) {
                pair.summary(v)
            } else if full {
                format!("{category}   ·   {}", context(v))
                    .trim_end_matches([' ', '·'])
                    .to_owned()
            } else {
                format!("{} ms   ·   {category}", number(&v["ms"]))
            };
            label(ui, meta, &sub, small(), tint(category));
            ui.interact(meta, ui.next_auto_id(), egui::Sense::hover())
                .on_hover_text(sub);
            ui.add_space(6.);
            ui.separator();
            ui.add_space(8.);
            if exchange::is_usb(v) {
                if full && packet::show(ui, v) {
                    return;
                }
                pair.show(ui, v, rows);
                ui.separator();
            }
            diff::changes(ui, v);
            if full {
                ui.add_space(14.);
                ui.separator();
                ui.add_space(12.);
                diff::split(ui, v);
            }
        });
}
fn request_title(v: &Value) -> Option<String> {
    let op = v["operation"].as_str()?;
    Some(match v["applet"].as_str() {
        Some(name) => format!("{name} · {op}"),
        None => op.to_owned(),
    })
}
fn category(v: &Value) -> &'static str {
    match v["event"].as_str().unwrap_or_default() {
        "usb-request" | "usb-response" if v["protocol"] == "OTP HID" => "OTP HID",
        "usb-request" | "usb-response" if v["protocol"] == "CCID" => "CCID",
        "usb-request" | "usb-response" if v["protocol"] == "CTAPHID" => "CTAPHID",
        "usb-request" | "usb-response" => "USB",
        s if s.starts_with("cycle-") => "Test",
        s if s.starts_with("prompt") => "Presence",
        "usb-lost" | "listening" | "connected" | "disconnected" | "usb-attached"
        | "usb-detached" | "exported" | "attached" | "detached" => "USB",
        "waiting" | "confirmed" | "cancelled" | "denied" | "timeout" | "button" | "input" => {
            "Presence"
        }
        "recording" | "recorded" | "recording-stopped" => "Recording",
        _ => "Session",
    }
}
fn tint(kind: &str) -> egui::Color32 {
    match kind {
        "Presence" => AMBER,
        "USB" => GOOD,
        "CTAPHID" => BLUE,
        "CCID" => VIOLET,
        "OTP HID" => TEAL,
        _ => MUTED,
    }
}
fn event_row(ui: &Ui, r: Rect, v: Option<&Value>) {
    let elapsed = (r.width() * 0.19).clamp(87., 130.);
    let source = (r.width() * 0.16).clamp(72., 110.);
    let a = cell(r, 0., elapsed - 6.);
    let b = cell(r, elapsed, source - 4.);
    let c = rest(r, elapsed + source);
    if let Some(v) = v {
        label(ui, a, stream::elapsed(v), egui::FontId::monospace(12.), SUB);
        label(
            ui,
            b,
            stream::source(v),
            egui::FontId::proportional(12.),
            SUB,
        );
        stream::summary(ui, c, v, small());
    } else {
        for (area, title) in [(a, "Elapsed"), (b, "Source"), (c, "Event")] {
            label(ui, area, title, small(), SUB);
        }
    }
}

pub(super) fn events(
    address: &Path,
    session: &str,
    mut cursor: u64,
    limit: u64,
) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    // The owner retains 128 events and returns at most 32 per call.
    for _ in 0..4 {
        if cursor >= limit {
            break;
        }
        let after = cursor.max(limit.saturating_sub(128));
        let page = ipc::request(
            address,
            json!({"action":"events","session":session,"after":after,"local_details":true}),
        )?;
        let items = page.as_array().context("invalid timeline")?;
        let Some(last) = items.last() else { break };
        cursor = last["seq"].as_u64().context("missing event sequence")?;
        rows.extend_from_slice(items);
    }
    Ok(rows)
}

#[cfg(test)]
#[path = "inspector_tests.rs"]
mod tests;
