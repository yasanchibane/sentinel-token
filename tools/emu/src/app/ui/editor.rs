// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use std::io::Write;

mod review;

const CREDENTIALS: [(&str, &str, &str); 9] = [
    ("device", "pin", "Screen PIN"),
    ("fido", "pin", "FIDO Client PIN"),
    ("piv", "pin", "PIV PIN"),
    ("piv", "puk", "PIV PUK"),
    ("openpgp", "user_pin", "OpenPGP user PIN"),
    ("openpgp", "admin_pin", "OpenPGP admin PIN"),
    ("oath", "password", "OATH password"),
    ("otp", "slot1", "HOTP 1 · 40 hex digits"),
    ("otp", "slot2", "HOTP 2 · 40 hex digits"),
];

fn app_label(app: &str) -> String {
    if app == "openpgp" {
        "OpenPGP".into()
    } else {
        app.to_uppercase()
    }
}

pub(super) struct Preview {
    pub display: bool,
    pub card: bool,
    pub label: String,
    pub summary: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Section {
    Hardware,
    Firmware,
    Applications,
    Credentials,
    Review,
}

pub(super) struct Editor {
    local: autosave::Draft,
    section: Section,
    data: Value,
    destination: String,
    error: String,
    saving: Option<Job<String>>,
    available: Option<profile::cache::Features>,
    checking: Option<Job<profile::cache::Features>>,
}

pub(super) fn column(ui: &mut Ui, width: f32, widget: impl egui::Widget) -> egui::Response {
    ui.allocate_ui(vec2(width, ui.spacing().interact_size.y), |ui| {
        ui.set_min_width(width);
        ui.add(widget)
    })
    .inner
}

pub(super) fn input(text: &mut String, width: f32) -> egui::TextEdit<'_> {
    let width = width.max(120.);
    egui::TextEdit::singleline(text)
        .min_size(vec2(120., 32.))
        .desired_width(width - 16.)
        .margin(egui::Margin::symmetric(8, 7))
        .vertical_align(egui::Align::Center)
}

impl Editor {
    pub fn load(file: Option<&Path>) -> Result<Self> {
        let data = if let Some(path) = file {
            profile::document(&profile::read_profile(path)?)?
        } else {
            json!({"version":1})
        };
        Ok(Self {
            local: Default::default(),
            section: Section::Hardware,
            data,
            destination: String::new(),
            error: String::new(),
            saving: None,
            available: None,
            checking: None,
        })
    }
    pub fn for_board(file: Option<&Path>, display: bool) -> Result<Self> {
        let mut editor = Self::load(file)?;
        if file.is_none() && display {
            editor.data["build"]["board"] = json!(profile::DISPLAY);
        }
        Ok(editor)
    }
    pub fn library(id: &str) -> Result<Self> {
        let (local, data) = autosave::Draft::from_entry(id)?;
        Ok(Self {
            local,
            data,
            ..Self::load(None)?
        })
    }
    pub fn start_review(&mut self) {
        self.section = Section::Review;
    }
    pub fn export(mut self, destination: String) -> Result<()> {
        self.destination = destination;
        self.save()
    }
    pub fn preview(&self) -> Preview {
        let board = self.data["build"]["board"].as_str().unwrap_or("default");
        let apps = [
            "device",
            "fido",
            "piv",
            "openpgp",
            "oath",
            "otp",
            "led",
            "management",
        ]
        .into_iter()
        .filter(|k| self.data[*k].is_object())
        .collect::<Vec<_>>();
        let channels = self.data["usb"]["interfaces"].as_array();
        let interfaces = channels.map_or_else(
            || "fido, ccid, otp".into(),
            |items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            },
        );
        let functions = if apps.is_empty() {
            "factory".into()
        } else {
            apps.join(", ")
        };
        Preview {
            display: board != "default",
            card: channels.is_none_or(|a| a.iter().any(|v| v == "ccid")),
            label: format!(
                "{} · {}",
                hardware::BOARDS
                    .iter()
                    .find(|(_, id)| *id == board)
                    .map_or(board, |(name, _)| name),
                interfaces.replace(", ", " / ").to_ascii_uppercase()
            ),
            summary: format!("{board} · USB {interfaces} · Setup {functions}"),
        }
    }
    fn save(&self) -> Result<()> {
        let dest = std::path::absolute(&self.destination)?;
        ensure!(
            self.data["device"]["pin"].is_null()
                || self.data["build"]["board"]
                    .as_str()
                    .is_some_and(|s| s != "default"),
            "Choose a touchscreen board for the screen PIN"
        );
        let text = toml::to_string_pretty(&self.data).context("invalid profile fields")?;
        profile::document(&text)?;
        let mut file =
            tempfile::NamedTempFile::new_in(dest.parent().context("missing directory")?)?;
        file.write_all(text.as_bytes())?;
        file.persist_noclobber(dest)
            .context("choose a new filename in an existing directory")?;
        Ok(())
    }
    fn secret(&mut self, ui: &mut egui::Ui, app: &str, field: &str, label: &str) {
        let value = &self.data[app][field];
        let mut enabled = !value.is_null();
        let mut reference = value.is_object();
        let mut text = if reference { &value["secret"] } else { value }
            .as_str()
            .unwrap_or_default()
            .to_owned();
        if column(ui, 180., egui::Checkbox::new(&mut enabled, label)).changed()
            && !enabled
            && let Some(table) = self.data[app].as_object_mut()
        {
            table.remove(field);
            if app == "fido" && field == "pin" {
                table.clear();
            }
            if table.is_empty()
                && let Some(doc) = self.data.as_object_mut()
            {
                doc.remove(app);
            }
        }
        if enabled {
            if ui.checkbox(&mut reference, "From file").changed() {
                text.clear();
            }
            ui.add(
                input(&mut text, ui.available_width())
                    .password(!reference)
                    .hint_text(if reference {
                        "Reference name"
                    } else {
                        "Test value"
                    }),
            );
            self.data[app][field] = if reference {
                json!({"secret":text})
            } else {
                json!(text)
            };
        }
    }
    fn firmware(&mut self, ui: &mut egui::Ui) {
        let mut revision = self.data["build"]["revision"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let mut features = self.data["build"]["features"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(",");
        let r = band(ui, 42.);
        label(ui, r, "RS-Key revision", body(), INK);
        let field = tail(r, 326.).shrink2(vec2(0., 5.));
        if ui
            .place(
                field,
                input(&mut revision, field.width()).hint_text("Bundled, tag, branch or commit"),
            )
            .changed()
        {
            self.available = None;
            self.checking = None;
            if let Some(value) = super::field(&revision) {
                self.data["build"]["revision"] = json!(value);
            } else if let Some(table) = self.data["build"].as_object_mut() {
                table.remove("revision");
            }
        }
        line(ui, r);
        let available = if let Some(rev) = super::field(&revision) {
            if let Some(result) = Job::take(&mut self.checking) {
                match result {
                    Ok(map) => {
                        self.available = Some(map);
                        self.error.clear();
                    }
                    Err(e) => {
                        self.error = format!(
                            "Cannot read cached features. Check the revision and build it first. {e}"
                        )
                    }
                }
            }
            if ui
                .add_enabled(
                    self.checking.is_none(),
                    egui::Button::new("Load features from cache"),
                )
                .clicked()
            {
                self.checking = Some(Job::spawn(ui.ctx(), move || {
                    profile::doctor::feature_map(&defaults(), None, Some(&rev))
                }));
            }
            self.available.as_ref()
        } else {
            profile::cache::bundled().ok()
        };
        if super::features::picker(ui, &mut features, true, available) {
            if features.is_empty() {
                if let Some(build) = self.data["build"].as_object_mut() {
                    build.remove("features");
                }
            } else {
                self.data["build"]["features"] = json!(features.split(',').collect::<Vec<_>>())
            }
        }
    }
    fn applications(&mut self, ui: &mut egui::Ui) {
        if !self.preview().card {
            ui.weak("Enable CCID in Board & USB to provision the LED and application list.");
            if self.data.get("led").is_none() && self.data.get("management").is_none() {
                return;
            }
        }
        let mut custom = self.data.get("management").is_some();
        let apps = band(ui, 44.);
        switch(ui, apps, "Choose enabled applications", &mut custom);
        line(ui, apps);
        if custom != self.data.get("management").is_some() {
            if custom {
                self.data["management"]["enabled"] =
                    json!(profile::APPLICATIONS.map(|(app, _)| app));
            } else if let Some(doc) = self.data.as_object_mut() {
                doc.remove("management");
            }
        }
        if let Some(enabled) = self.data["management"]["enabled"].as_array().cloned() {
            let mut selected = enabled;
            ui.columns(3, |columns| {
                for (i, (app, _)) in profile::APPLICATIONS.into_iter().enumerate() {
                    let mut active = selected.iter().any(|v| v == app);
                    if columns[i % 3]
                        .checkbox(&mut active, app_label(app))
                        .changed()
                    {
                        if active {
                            selected.push(json!(app));
                        } else {
                            selected.retain(|v| v != app);
                        }
                    }
                }
            });
            self.data["management"]["enabled"] = json!(selected);
        } else {
            ui.weak("Use the applications enabled by the firmware.");
        }
        let mut set = self.data.get("led").is_some();
        let led = band(ui, 44.);
        switch(ui, led, "Set idle LED brightness", &mut set);
        line(ui, led);
        if set {
            let mut brightness = self.data["led"]["brightness"].as_u64().unwrap_or(50);
            ui.horizontal(|ui| {
                ui.label("Brightness");
                ui.spacing_mut().slider_width = 220.;
                ui.add(egui::Slider::new(&mut brightness, 0..=255));
            });
            self.data["led"]["brightness"] = json!(brightness);
        } else if let Some(doc) = self.data.as_object_mut() {
            doc.remove("led");
        }
        ui.add_space(12.);
        ui.weak("USB interfaces control how the host connects. The application list controls which services the key offers.");
        ui.weak(
            "Idle brightness applies to new keys. Preview the other LED states in Key settings.",
        );
    }
    fn credentials(&mut self, ui: &mut egui::Ui) {
        ui.strong("Initial credentials");
        ui.weak("Use test values only. Select From file to store a reference instead of a PIN or password.");
        ui.add_space(6.);

        for (app, field, label) in CREDENTIALS {
            let has = |name| {
                self.data["usb"]["interfaces"]
                    .as_array()
                    .is_none_or(|a| a.iter().any(|v| v == name))
            };
            let enabled = match app {
                "device" => self.preview().display,
                "fido" => has("fido"),
                "otp" => has("ccid") && has("otp"),
                _ => self.preview().card,
            };
            ui.horizontal(|ui| {
                if enabled || !self.data[app][field].is_null() {
                    self.secret(ui, app, field, label);
                } else {
                    column(
                        ui,
                        180.,
                        egui::Label::new(egui::RichText::new(label).weak()),
                    );
                    ui.weak(match app {
                        "device" => "Choose a touchscreen",
                        "fido" => "Enable FIDO HID",
                        "otp" => "Enable CCID and OTP HID",
                        _ => "Enable CCID",
                    });
                }
            });
            ui.separator();
        }
        if self.data["fido"].get("pin").is_some() {
            let mut min = self.data["fido"]["min_pin_length"].as_u64().unwrap_or(4);
            let mut set = self.data["fido"]["min_pin_length"].is_number();
            ui.horizontal(|ui| {
                if ui.checkbox(&mut set, "Minimum PIN length").changed()
                    && !set
                    && let Some(table) = self.data["fido"].as_object_mut()
                {
                    table.remove("min_pin_length");
                }
                if set {
                    ui.add(egui::DragValue::new(&mut min).range(4..=63));
                    self.data["fido"]["min_pin_length"] = json!(min);
                }
            });
            let mut uv = self.data["fido"]["always_uv"] == true;
            if ui
                .checkbox(&mut uv, "Always require user verification")
                .changed()
            {
                self.data["fido"]["always_uv"] = json!(uv);
            }
        }
    }
    pub fn show(&mut self, ctx: &egui::Context, selected: &mut String) -> bool {
        let mut open = true;
        let mut done = false;
        if let Some(result) = Job::take(&mut self.saving) {
            match result {
                Ok(file) => {
                    *selected = file;
                    return false;
                }
                Err(e) => self.error = format!("{e:#}"),
            }
        }
        let modal = dialog(ctx, "profile-editor").show(ctx, |ui| {
            ui.set_width(672.);
            ui.spacing_mut().interact_size.y = 32.;
            if ctx.screen_rect().height() < 740. {
                ui.spacing_mut().item_spacing.y = 5.;
            }
            ui.visuals_mut().extreme_bg_color = tone(ui, EDIT);
            if modal_title(ui, "Device profile") {
                open = false;
            }
            ui.add_space(6.);
            if self.saving.is_some() || self.local.closing() {
                ui.disable();
            }
            ui.horizontal(|ui| {
                column(ui, 176., egui::Label::new("Profile name"));
                ui.add(
                    input(&mut self.local.name, ui.available_width())
                        .hint_text("e.g. display-lab")
                        .char_limit(32),
                );
            });
            let a = band(ui, 46.);
            tabs(
                ui,
                a,
                &mut self.section,
                &[
                    (Section::Hardware, "Board & USB"),
                    (Section::Firmware, "Firmware"),
                    (Section::Applications, "Apps & LED"),
                    (Section::Credentials, "PINs & secrets"),
                    (Section::Review, "Review"),
                ],
            );
            ui.add_space(4.);
            egui::ScrollArea::vertical()
                .id_salt(("editor", self.section))
                .max_height((ctx.screen_rect().height() - 324.).clamp(180., 500.))
                .auto_shrink([false, false])
                .show(ui, |ui| match self.section {
                    Section::Hardware => hardware::show(ui, &mut self.data),
                    Section::Firmware => self.firmware(ui),
                    Section::Applications => self.applications(ui),
                    Section::Credentials => self.credentials(ui),
                    Section::Review => self.review(ui),
                });
            ui.separator();
            let check = toml::to_string(&self.data)
                .map_err(anyhow::Error::from)
                .and_then(|t| profile::document(&t));
            if let Err(e) = &check {
                ui.colored_label(tone(ui, AMBER), e.to_string());
            }
            ui.horizontal(|ui| {
                ui.label("Export to");
                ui.add(
                    input(&mut self.destination, ui.available_width() - 146.)
                        .hint_text("New .toml file"),
                );
                if ui
                    .add_enabled(
                        check.is_ok() && !self.destination.is_empty(),
                        egui::Button::new("Export .toml"),
                    )
                    .clicked()
                {
                    let copy = Self {
                        local: Default::default(),
                        section: self.section,
                        data: self.data.clone(),
                        destination: self.destination.clone(),
                        error: String::new(),
                        saving: None,
                        available: None,
                        checking: None,
                    };
                    self.saving = Some(Job::spawn(ctx, move || {
                        copy.save()?;
                        Ok(copy.destination)
                    }));
                }
            });
            done = self.local.update(ui, check.is_ok(), &self.data, selected);
            if !self.error.is_empty() {
                ui.colored_label(tone(ui, BAD), &self.error);
            }
        });
        if modal.should_close() {
            open = false;
        }
        if !open {
            self.local.close();
        }
        !done && (open || self.saving.is_some() || self.local.busy())
    }
}

#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
