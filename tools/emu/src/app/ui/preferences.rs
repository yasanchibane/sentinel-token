// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum View {
    #[default]
    Focus,
    Workbench,
    Timeline,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Preferences {
    pub view: View,
    pub start: Option<View>,
    pub compact: bool,
    pub hold_ms: u16,
    pub light: bool,
    pub grid: bool,
    pub animations: bool,
    pub flat: bool,
    pub shortcuts: bool,
    pub zoom: u16,
    pub pico: bool,
    pub keep: bool,
    pub picoem: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            view: View::Focus,
            start: None,
            compact: false,
            hold_ms: 1000,
            light: false,
            grid: true,
            animations: true,
            flat: false,
            shortcuts: true,
            zoom: 100,
            pico: false,
            keep: false,
            picoem: false,
        }
    }
}
const FILE: &str = "desktop.toml";

impl Preferences {
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join(FILE);
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        let meta = path.symlink_metadata()?;
        ensure!(
            meta.is_file() && meta.len() <= 4096,
            "Invalid desktop settings file"
        );
        let p: Self = toml::from_str(&std::fs::read_to_string(path)?)?;
        ensure!((60..=160).contains(&p.zoom), "Invalid board zoom");
        ensure!((20..=10000).contains(&p.hold_ms), "Invalid hold duration");
        Ok(p)
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        use std::io::Write;
        store::private(root)?;
        let mut file = tempfile::NamedTempFile::new_in(root)?;
        file.write_all(toml::to_string(self)?.as_bytes())?;
        file.persist(root.join(FILE))?;
        Ok(())
    }
    pub fn apply(&self, ctx: &egui::Context) {
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            ctx.style_mut_of(theme, |s| {
                s.animation_time = if self.animations { 0.16 } else { 0. };
                s.visuals.text_cursor.blink = self.animations;
                s.scroll_animation = if self.animations {
                    Default::default()
                } else {
                    egui::style::ScrollAnimation::none()
                };
            });
        }
        if !self.animations {
            ctx.clear_animations();
        }
        ctx.set_theme(if self.light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        });
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Pane {
    #[default]
    Appearance,
    Controls,
    Defaults,
    Usb,
    Licenses,
}
const ROW: f32 = 50.;
const FIELD_WIDTH: f32 = 240.;

fn choice<T: Copy + PartialEq>(ui: &mut Ui, name: &str, current: &mut T, choices: &[(T, &str)]) {
    let r = band(ui, ROW);
    label(
        ui,
        cell(r, 0., r.width() - FIELD_WIDTH - 12.),
        name,
        body(),
        INK,
    );
    let text = choices
        .iter()
        .find(|(t, _)| t == current)
        .map_or("Custom", |(_, s)| *s);
    dropdown(ui, field_rect(r, FIELD_WIDTH), name, text, |ui| {
        for &(value, label) in choices {
            ui.selectable_value(current, value, label);
        }
    });
    line(ui, r);
}
impl Desktop {
    pub(super) fn save_settings(&mut self) {
        if let Err(e) = library::root().and_then(|root| self.prefs.save(&root)) {
            self.notice = format!("Could not save desktop settings: {e}");
        }
    }
    pub(super) fn check_usb(&mut self, ctx: &egui::Context) {
        if self.checking.is_none() {
            self.checking = Some(Job::spawn(ctx, || Ok(host::doctor())));
        }
        let pico = self
            .last
            .as_ref()
            .and_then(|p| self.devices.get(p))
            .is_some_and(|d| d.status["backend"] == "picoem");
        self.connection.start(if pico {
            Backend::Picoem
        } else {
            Backend::Native
        });
    }
    fn options(&mut self, ui: &mut Ui, pane: Pane, prefs: &mut Preferences) {
        ui.spacing_mut().item_spacing.y = 0.;
        match pane {
            Pane::Appearance => {
                choice(
                    ui,
                    "Window theme",
                    &mut prefs.light,
                    &[(false, "Dark"), (true, "Light")],
                );
                choice(
                    ui,
                    "Event rows",
                    &mut prefs.compact,
                    &[(false, "Comfortable"), (true, "Compact")],
                );
                let zoom = band(ui, ROW);
                label(ui, zoom, "Board zoom", body(), INK);
                ui.spacing_mut().slider_width = FIELD_WIDTH - 64.;
                ui.place(
                    field_rect(zoom, FIELD_WIDTH),
                    egui::Slider::new(&mut prefs.zoom, 60..=160)
                        .step_by(10.)
                        .suffix("%"),
                );

                for (name, on) in [
                    (
                        "Interface animations and rotation inertia",
                        &mut prefs.animations,
                    ),
                    ("Show dot grid", &mut prefs.grid),
                    ("Screen only on display boards", &mut prefs.flat),
                ] {
                    let a = band(ui, ROW);
                    line(ui, row(a, 0., 1.));
                    switch(ui, a, name, on);
                }
            }
            Pane::Licenses => {
                ui.spacing_mut().item_spacing.y = 8.;
                ui.label(include_str!("assets/geist-LICENSE.txt"));
                ui.separator();
                ui.label(include_str!("assets/geist-mono-LICENSE.txt"));
            }
            Pane::Controls => {
                let a = band(ui, ROW);
                switch(ui, a, "Keyboard shortcuts", &mut prefs.shortcuts);
                line(ui, a);
                choice(
                    ui,
                    "Hold duration",
                    &mut prefs.hold_ms,
                    &[
                        (500, "500 ms"),
                        (1000, "1000 ms"),
                        (1500, "1500 ms"),
                        (2000, "2000 ms"),
                        (3000, "3000 ms"),
                    ],
                );
                ui.add_space(12.);
                ui.weak(
                    "Hold applies to idle button gestures. On the display, hold the pointer down.",
                );
                ui.add_space(12.);
                ui.label("1 Focus    2 Workbench    3 Timeline    R Rotate    T Theme");
                ui.label("Space confirms the selected button key when it is waiting.");
            }
            Pane::Defaults => {
                choice(
                    ui,
                    "Open new keys in",
                    &mut prefs.start,
                    &[
                        (None, "Last view"),
                        (Some(View::Focus), "Focus"),
                        (Some(View::Workbench), "Workbench"),
                        (Some(View::Timeline), "Timeline"),
                    ],
                );
                choice(
                    ui,
                    "Backend",
                    &mut prefs.picoem,
                    &[(false, "Native"), (true, "Picoem")],
                );
                choice(
                    ui,
                    "Button board",
                    &mut prefs.pico,
                    &[(false, "RP2350-One"), (true, "Token2 Pico")],
                );
                let a = band(ui, ROW);
                switch(ui, a, "Keep in library", &mut prefs.keep);
                line(ui, a);
                ui.add_space(12.);
                ui.weak("The button board choice changes the model only.");
            }
            Pane::Usb => {
                let a = band(ui, 48.);
                label(ui, a, "USB/IP diagnostics", body(), INK);
                if button(ui, tail(a, 90.).shrink2(vec2(0., 7.)), "Open", Icon::Usb).clicked() {
                    self.settings = None;
                    self.check_usb(ui.ctx());
                }
                line(ui, a);
                ui.add_space(12.);
                ui.label(
                    "Check the local USB client and test FIDO, OTP and PC/SC on a temporary key.",
                );
                if let Some(text) = self.doctor["diagnosis"].as_str() {
                    ui.weak(text);
                }
            }
        }
    }
    pub(super) fn settings(&mut self, ctx: &egui::Context) {
        let Some(mut prefs) = self.settings else {
            return;
        };
        let modal = dialog(ctx, "desktop-settings").show(ctx, |ui| {
            ui.set_width(570.);
            ui.spacing_mut().interact_size.y = 32.;
            if modal_title(ui, "Emulator settings") {
                self.settings = None;
            }
            let id = ui.id().with("settings-pane");
            let mut pane = ui.data(|d| d.get_temp::<Pane>(id)).unwrap_or_default();
            let strip = band(ui, 42.);
            tabs(
                ui,
                strip,
                &mut pane,
                &[
                    (Pane::Appearance, "Appearance"),
                    (Pane::Controls, "Controls"),
                    (Pane::Defaults, "New key defaults"),
                    (Pane::Usb, "USB/IP"),
                    (Pane::Licenses, "Font licenses"),
                ],
            );
            ui.data_mut(|d| d.insert_temp(id, pane));
            egui::ScrollArea::vertical()
                .id_salt(("settings", pane as u8))
                .max_height((ctx.screen_rect().height() - 224.).clamp(160., ROW * 6.))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.options(ui, pane, &mut prefs);
                });
            ui.separator();
            let footer = band(ui, 36.);
            if link(ui, cell(footer, 0., 125.), "Restore defaults") {
                prefs = Preferences {
                    view: self.prefs.view,
                    ..Default::default()
                };
            }
            if button(
                ui,
                cell(footer, footer.width() - 222., 78.),
                "Cancel",
                Icon::None,
            )
            .clicked()
            {
                self.settings = None;
            }
            if control(
                ui,
                tail(footer, 134.),
                "Apply settings",
                Icon::None,
                PRIMARY,
            )
            .clicked()
            {
                prefs.view = self.prefs.view;
                self.draft.apply_defaults(self.prefs, prefs);
                self.prefs = prefs;
                prefs.apply(ctx);
                self.save_settings();
                self.settings = None;
            }
        });
        if modal.should_close() {
            self.settings = None;
        } else if self.settings.is_some() {
            self.settings = Some(prefs);
        }
    }
}
