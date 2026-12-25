// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use std::io::Write;

const SELECTION: &str = "selected-device";

pub(super) struct Discovery {
    pub paths: Vec<PathBuf>,
    pub saved: Result<Value>,
}

pub(super) fn discover() -> Result<Discovery> {
    Ok(Discovery {
        paths: endpoints()?,
        saved: library::commands::list(library::Kind::Device),
    })
}

pub(super) fn remember(root: &Path, id: &str) -> Result<()> {
    ensure!(library::object_id(id), "invalid device ID");
    store::private(root)?;
    let mut file = tempfile::NamedTempFile::new_in(root)?;
    file.write_all(id.as_bytes())?;
    file.persist(root.join(SELECTION))?;
    Ok(())
}

pub(super) fn previous(root: &Path) -> Option<String> {
    let path = root.join(SELECTION);
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() != 32 {
        return None;
    }
    std::fs::read_to_string(path)
        .ok()
        .filter(|s| library::object_id(s))
}

pub(super) fn idle(row: &Value) -> (&'static str, egui::Color32) {
    if row["reserved"] == true {
        ("In use", SUB)
    } else if row["unavailable"] == true {
        State::Unavailable.caption()
    } else if row["interrupted"] == true {
        ("Interrupted", AMBER)
    } else {
        State::Stopped.caption()
    }
}

enum Selection {
    Live(PathBuf),
    Saved(String),
}

fn heading(ui: &mut Ui, title: &str, count: usize) {
    let r = inset(band(ui, 36.), 16.);
    label(ui, r, title, small(), SUB);
    right(ui, r, &count.to_string(), MUTED);
}

fn item(
    ui: &mut Ui,
    name: &str,
    details: &Value,
    pico: bool,
    state: (&str, egui::Color32),
    active: bool,
    id: &str,
) -> bool {
    let r = inset(band(ui, 65.), 10.).shrink2(vec2(0., 1.));
    let res = click(ui, r, id, name);
    if active || res.hovered() {
        ui.painter()
            .rect_filled(r, 8, tone(ui, if active { PICK } else { RAISED }));
    }
    if res.has_focus() {
        outline(ui, r, BLUE);
    }
    let sym = if board::display_model(details)
        || details["board"].as_str().is_some_and(|b| b != "default")
    {
        Icon::Display
    } else if pico {
        Icon::Usb
    } else {
        Icon::Board
    };
    icon(
        ui,
        r.left_center() + vec2(20., 0.),
        sym,
        if active { BLUE } else { SUB },
    );
    let info = cell(r, 41., r.width() - 63.);
    label(
        ui,
        row(info, 11., 21.),
        name,
        strong(14.),
        if active { BLUE } else { INK },
    );
    let (caption_text, color) = state;
    ui.painter()
        .circle_filled(r.right_center() - vec2(15., 0.), 3.5, tone(ui, color));
    let caption = if details["backend"].is_string() {
        format!("{caption_text}  ·  {}", backend(details))
    } else {
        caption_text.to_owned()
    };
    let status = row(info, 33., 20.);
    if details["backend"].is_string() {
        icon(
            ui,
            status.left_center() + vec2(7., 0.),
            shell::engine(details),
            SUB,
        );
        label(
            ui,
            rest(status, 19.),
            if status.width() < 138. {
                caption_text.to_owned()
            } else {
                format!("{} · {caption_text}", backend(details))
            },
            egui::FontId::proportional(12.),
            SUB,
        );
    } else {
        badge(ui, status, color, caption_text);
    }
    res.on_hover_text(format!("{name}\n{id}\n{caption}"))
        .clicked()
}

impl Desktop {
    pub(super) fn selected_id(&self) -> Option<&str> {
        match &self.page {
            Page::Key(p) => self.devices.get(p)?.status["device_id"].as_str(),
            Page::Library | Page::Focus => self.library.selected_device(),
            _ => None,
        }
    }

    pub(super) fn update_saved(&mut self, rows: Value) {
        if let Some(id) = self.resume.take()
            && matches!(self.page, Page::Focus)
            && rows
                .as_array()
                .is_some_and(|items| items.iter().any(|r| r["id"] == id))
        {
            self.library.focus(id);
        }
        self.saved = rows;
    }

    pub(super) fn running(&self) -> Option<&Device> {
        self.last
            .as_ref()
            .and_then(|path| self.devices.get(path))
            .filter(|d| d.active())
            .or_else(|| self.library.selected_device().and_then(|id| self.live(id)))
            .or_else(|| self.devices.values().find(|d| d.active()))
    }

    // Discovery and the first status replies arrive on separate frames. Give
    // the remembered key a chance to answer before picking another key.
    pub(super) fn sync_running(&mut self) -> bool {
        let focus = matches!(self.page, Page::Focus);
        match &self.page {
            Page::Focus => {
                if self.startup.is_some_and(|until| Instant::now() < until) {
                    let pending = self.devices.values().any(|d| d.present && d.connecting());
                    let preferred = self.library.selected_device();
                    if self.saved.is_null() && self.scan_error.is_empty()
                        || pending && self.running().is_none()
                        || pending && preferred.is_some_and(|id| self.live(id).is_none())
                    {
                        return false;
                    }
                }
                self.startup = None;
            }
            Page::Key(p) => {
                if self
                    .devices
                    .get(p)
                    .is_some_and(|d| d.active() || d.connecting())
                {
                    return false;
                }
            }
            Page::Library | Page::New | Page::Report => return false,
        }
        if let Some(key) = self.running() {
            self.select(key.path.clone());
            if focus {
                self.prefs.view = View::Focus;
            }
            true
        } else {
            self.last = None;
            self.page = Page::Focus;
            !focus
        }
    }

    fn live(&self, id: &str) -> Option<&Device> {
        self.devices
            .values()
            .find(|d| d.active() && d.status["device_id"] == id)
    }

    pub(super) fn key_list(&mut self, ui: &mut Ui) {
        let saved = self.saved.as_array().map(Vec::as_slice).unwrap_or_default();
        let mut chosen = None;
        if !saved.is_empty() {
            heading(ui, "Saved keys", saved.len());
        }
        for v in saved {
            let Some(id) = v["id"].as_str() else { continue };
            let live = self.live(id);
            let name = v["name"].as_str().unwrap_or_default();
            let state = live.map_or_else(|| idle(v), |d| d.state().caption());
            if item(
                ui,
                name,
                live.map_or(v, |d| &d.status),
                live.and_then(|d| d.board.pico).unwrap_or(self.prefs.pico),
                state,
                self.selected_id() == Some(id),
                id,
            ) {
                chosen = Some(match live {
                    Some(d) => Selection::Live(d.path.clone()),
                    None => Selection::Saved(id.to_owned()),
                });
            }
        }
        let other = self.devices.values().filter(|d| {
            (d.present || self.current(&d.path))
                && !saved.iter().any(|v| v["id"] == d.status["device_id"])
        });
        if !saved.is_empty() && other.clone().next().is_some() {
            heading(ui, "Temporary keys", other.clone().count());
        }
        for d in other {
            if item(
                ui,
                d.name(),
                &d.status,
                d.board.pico.unwrap_or(self.prefs.pico),
                d.state().caption(),
                self.current(&d.path),
                &d.path.to_string_lossy(),
            ) {
                chosen = Some(Selection::Live(d.path.clone()));
            }
        }
        match chosen {
            Some(Selection::Live(path)) => self.select(path),
            Some(Selection::Saved(id)) => {
                self.library.focus(id);
                self.page = Page::Library;
            }
            None => {}
        }
    }
}

#[cfg(test)]
#[path = "sidebar_tests.rs"]
mod tests;
