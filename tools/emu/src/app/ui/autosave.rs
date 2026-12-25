// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

struct Revision {
    id: String,
    name: String,
    text: String,
    fields: Value,
}

#[derive(Default)]
pub(super) struct Draft {
    pub name: String,
    saved: Option<Revision>,
    pending: Option<Job<Revision>>,
    change: Option<(String, String, Instant)>,
    error: String,
    closing: bool,
}

impl Draft {
    pub fn from_entry(id: &str) -> Result<(Self, Value)> {
        let entry = library::Catalog::open()?.find(library::Kind::Profile, id)?;
        let text = std::fs::read_to_string(entry.dir.join("profile.toml"))?;
        let data = profile::document(&text)?;
        let name = entry.name().to_owned();
        let mut draft = Self {
            name: name.clone(),
            ..Self::default()
        };
        if !profile::literals(&data) {
            draft.saved = Some(Revision {
                id: id.to_owned(),
                name,
                text,
                fields: data.clone(),
            });
        } else {
            draft.name.clear();
        }
        Ok((draft, data))
    }
    pub fn closing(&self) -> bool {
        self.closing
    }
    pub fn close(&mut self) {
        if self.change.is_some() && self.error.is_empty() {
            self.closing = true;
        }
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some() || self.closing
    }
    pub fn update(
        &mut self,
        ui: &mut Ui,
        valid: bool,
        data: &Value,
        selected: &mut String,
    ) -> bool {
        if let Some(result) = Job::take(&mut self.pending) {
            match result {
                Ok(rev) => self.saved = Some(rev),
                Err(e) => {
                    self.error = format!("{e:#}");
                    self.closing = false;
                }
            }
        }
        let literal = profile::literals(data);
        let allowed = valid && !literal && library::valid(&self.name);
        let text = if allowed {
            toml::to_string_pretty(data).ok()
        } else {
            None
        };
        let clean = self
            .saved
            .as_ref()
            .is_some_and(|s| s.name == self.name && data == &s.fields && allowed);
        let mut done = false;
        ui.horizontal(|ui| {
            let (label, color) = if literal {
                (
                    "Autosave off. Use references or export test values explicitly.",
                    AMBER,
                )
            } else if !valid {
                ("Invalid changes are not saved", AMBER)
            } else if !allowed {
                ("Enter a library name to autosave", SUB)
            } else if self.pending.is_some() {
                ("Saving…", SUB)
            } else if clean {
                ("Saved locally", GOOD)
            } else if self.error.is_empty() {
                ("Saving changes…", SUB)
            } else {
                ("Could not save", BAD)
            };
            ui.colored_label(tone(ui, color), label);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled(allowed, egui::Button::new("Done")).clicked() {
                    self.closing = true;
                    self.error.clear();
                }
            });
        });
        if !self.error.is_empty() {
            ui.colored_label(tone(ui, BAD), &self.error);
        }
        if self.pending.is_some() {
            return false;
        }
        if clean && let Some(s) = &self.saved {
            self.change = None;
            self.error.clear();
            if self.closing {
                *selected = format!("@{}", s.id);
                done = true;
            }
        } else if let Some(text) = text {
            if self
                .change
                .as_ref()
                .is_none_or(|(name, last, _)| name != &self.name || last != &text)
            {
                self.change = Some((
                    self.name.clone(),
                    text.clone(),
                    Instant::now() + Duration::from_millis(380),
                ));
                self.error.clear();
            }
            if self.error.is_empty()
                && let Some((_, _, due)) = &self.change
            {
                let delay = due.saturating_duration_since(Instant::now());
                if !self.closing && !delay.is_zero() {
                    wake_after(ui.ctx(), delay);
                } else {
                    let previous = self
                        .saved
                        .as_ref()
                        .map(|s| (s.id.clone(), s.name.clone(), s.text.clone()));
                    let fields = data.clone();
                    let name = self.name.clone();
                    self.pending = Some(Job::spawn(ui.ctx(), move || {
                        let prev = previous
                            .as_ref()
                            .map(|(id, name, text)| (id.as_str(), name.as_str(), text.as_str()));
                        let id = library::Catalog::open()?.save_profile(&name, &text, prev)?;
                        Ok(Revision {
                            id,
                            name,
                            text,
                            fields,
                        })
                    }));
                }
            }
        } else {
            self.change = None;
            self.error.clear();
            self.closing = false;
        }
        done
    }
}
