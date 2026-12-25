// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

impl Draft {
    pub(super) fn device(&mut self, ui: &mut Ui, default_pico: bool) {
        let small_window = ui.ctx().screen_rect().height() < 790.;
        let key = band(ui, if small_window { 22. } else { 26. });
        label(ui, key, "Key name", small(), INK);
        let r = band(ui, 35.);
        if let Some(p) = &self.key.target.control {
            label(ui, r, p.display().to_string(), mono(), INK);
        } else if input(ui, r, &mut self.name, "e.g. passkey-lab").changed() {
            self.error.clear();
        }
        ui.add_space(8.);
        let profile = band(ui, 30.);
        label(ui, profile, "Device profile", small(), INK);
        let browse = tail(profile, 142.);
        icon(
            ui,
            browse.left_center() + vec2(8., 0.),
            Icon::Profiles,
            BLUE,
        );
        if link(ui, rest(browse, 19.), "Browse profiles") {
            self.browse = Some(library::Kind::Profile);
        }
        let field = band(ui, 35.);
        if input(
            ui,
            cell(field, 0., field.width() - 43.),
            &mut self.profile,
            "Default firmware, profile path or @name",
        )
        .changed()
        {
            self.changed(File::Profile);
        }
        if button(ui, tail(field, 35.), "", Icon::Folder)
            .on_hover_text("Choose profile file")
            .clicked()
        {
            self.submit(
                "Choosing path…",
                Job::spawn(ui.ctx(), || {
                    Ok(Completion::Chosen(
                        File::Profile,
                        dialogs::pick(Kind::File)?,
                    ))
                }),
            );
        }
        let r = band(ui, 36.);
        for (op, x, w, name) in [
            (ProfileAction::Preview, 0., 66., "Preview"),
            (ProfileAction::Copy, 78., 85., "Edit a copy"),
            (ProfileAction::Create, 170., 117., "Create profile"),
        ] {
            let source = if op == ProfileAction::Create {
                None
            } else {
                path(&self.profile)
            };
            let a = cell(r, x, w);
            let res = click(ui, a, name, name);
            label(ui, a, name, small(), if res.hovered() { INK } else { BLUE });
            if res.has_focus() {
                outline(ui, a, BLUE);
            }
            if res.clicked() {
                let display = self.display();
                self.submit(
                    "Opening profile…",
                    Job::spawn(ui.ctx(), move || {
                        let form = editor::Editor::for_board(source.as_deref(), display)?;
                        Ok(if op == ProfileAction::Preview {
                            Completion::Preview(form.preview())
                        } else {
                            Completion::Edit(Box::new(form))
                        })
                    }),
                );
            }
        }
        if let Some(p) = &self.preview {
            let info = band(ui, 26.);
            label(ui, info, &p.summary, small(), SUB);
            ui.interact(info, ui.id().with("preview"), egui::Sense::hover())
                .on_hover_text(&p.summary);
        }
        if !self.profile.is_empty() {
            ui.weak("Use a new name to apply an updated profile. Saved keys keep their state.");
        }
        let board = band(ui, if small_window { 24. } else { 37. });
        label(ui, board, "Board", body(), INK);
        let fixed = !self.profile.is_empty() || !self.restore.is_empty();
        let unknown = fixed && self.preview.is_none();
        let lcd = self.display();
        let selected = self.pico.unwrap_or(default_pico);
        let cards = band(ui, if small_window { 84. } else { 134. });
        let w = (cards.width() - 16.) / 3.;
        for (i, (kind, name, hint)) in board::CHOICES.into_iter().enumerate() {
            let display = kind == board::Kind::Display;
            let pico = kind == board::Kind::Pico;
            let a = cell(cards, i as f32 * (w + 8.), w);
            let active = !unknown && display == lcd && (display || pico == selected);
            let allowed = !fixed || (!unknown && !lcd && !display);
            let mut action = child(ui, name, a);
            if !allowed {
                action.disable();
            }
            let res = click(&mut action, a, name, name);
            ui.painter().rect_filled(
                a,
                8,
                tone(
                    ui,
                    if active {
                        PICK
                    } else if res.hovered() {
                        HEAD
                    } else {
                        BG
                    },
                ),
            );
            outline(
                ui,
                a,
                if active || res.has_focus() {
                    BLUE
                } else {
                    LINE
                },
            );
            let dot = a.min + vec2(15., 15.);
            ui.painter().circle_stroke(
                dot,
                5.,
                egui::Stroke::new(1_f32, tone(ui, if active { BLUE } else { MUTED })),
            );
            if active {
                ui.painter().circle_filled(dot, 3., tone(ui, BLUE));
            }
            if small_window {
                board::miniature(
                    ui,
                    cell(a, 23., 32.).shrink2(vec2(0., 10.)),
                    display,
                    pico,
                    None,
                );
                label(
                    ui,
                    rest(row(a, 18., 24.), 60.),
                    name,
                    egui::FontId::proportional(11.5),
                    INK,
                );
                label(
                    ui,
                    rest(row(a, 43., 21.), 60.),
                    hint,
                    egui::FontId::proportional(11.),
                    SUB,
                );
            } else {
                board::miniature(ui, inset(row(a, 10., 68.), 22.), display, pico, None);
                for (text, y, color) in [(name, 94., INK), (hint, 116., SUB)] {
                    ui.painter().text(
                        a.center_top() + vec2(0., y),
                        egui::Align2::CENTER_CENTER,
                        text,
                        egui::FontId::proportional(if y < 100. { 13. } else { 12. }),
                        tone(ui, color),
                    );
                }
            }
            if res.clicked() {
                if display != lcd {
                    self.key.board = display.then(|| "display".into());
                    self.preview = None;
                    self.reset_build();
                }
                self.pico = Some(pico);
            }
        }
        ui.add_space(9.);
        if fixed {
            ui.weak("The profile or snapshot determines the board.");
        } else if selected && !lcd {
            ui.weak("Token2 Pico changes the model only. It uses the button firmware.");
        }
        let title = band(ui, 30.);
        label(ui, title, "Backend", small(), INK);
        let old = self.key.backend;
        let a = band(ui, 35.);
        dropdown(
            ui,
            a,
            "backend",
            backend(&json!({"backend":self.key.backend.name()})),
            |ui| {
                ui.selectable_value(&mut self.key.backend, Backend::Native, "Native");
                ui.selectable_value(&mut self.key.backend, Backend::Picoem, "Picoem");
            },
        );
        if old != self.key.backend {
            self.reset_build();
        }
        let hint = band(ui, 32.);
        label(
            ui,
            hint,
            if self.key.backend == Backend::Native {
                "Run the applets on the host."
            } else {
                "Run the firmware on an emulated RP2350."
            },
            small(),
            SUB,
        );
    }
}
