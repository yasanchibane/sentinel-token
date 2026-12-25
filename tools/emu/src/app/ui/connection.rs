// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Default)]
pub(super) struct Connection {
    pub open: bool,
    pub(super) platform: Option<&'static str>,
    pcsc: bool,
    backend: Backend,
    pending: Option<Job<Value>>,
    cancel: Arc<AtomicBool>,
    result: Value,
    #[cfg(target_os = "macos")]
    chooser: Option<Job<Option<String>>>,
    #[cfg(target_os = "macos")]
    message: String,
}

impl Connection {
    pub fn start(&mut self, backend: Backend) {
        if self.pending.is_none() {
            self.backend = backend;
            self.result = Value::Null;
        }
        self.platform = None;
        self.open = true;
    }
    pub fn shutdown(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(job) = self.pending.take() {
            job.wait();
        }
    }

    fn guide(ui: &mut Ui, platform: &str) {
        ui.add_space(12.);
        ui.strong("Setup guide");
        ui.label(match platform{
            "windows"=>"Install usbip-win2 and its virtual host controller. Check that USBip is available in Program Files.",
            "macos"=>"Choose USBIP Client.app in Applications. Check macOS for pending approvals when importing the key.",
            _=>"Check that usbip is installed and vhci_hcd is loaded. Verify hidraw access and the PC/SC service for CCID."
        });
        ui.weak("Run the check on that operating system to inspect its local driver.");
    }

    pub fn show(&mut self, ctx: &egui::Context, doctor: &mut Value) {
        if let Some(reply) = Job::take(&mut self.pending) {
            self.result = reply.unwrap_or_else(|e| json!({"connection":{"detail":e.to_string()}}));
        }
        if !self.open {
            return;
        }
        let modal = dialog(ctx, "connection").show(ctx, |ui| {
            ui.set_width(632.);
            let compact = ctx.screen_rect().height() < 780.;
            if compact {
                ui.spacing_mut().item_spacing.y = 5.;
            }
            if modal_title(ui, "USB/IP diagnostics") {
                self.open = false;
            }
            let mut platform = self.platform.unwrap_or(std::env::consts::OS);
            let strip = band(ui, 42.);
            tabs(
                ui,
                strip,
                &mut platform,
                &[
                    ("macos", "macOS"),
                    ("linux", "Linux"),
                    ("windows", "Windows"),
                ],
            );
            self.platform = Some(platform);
            let local = platform == std::env::consts::OS;
            egui::ScrollArea::vertical()
                .max_height((ctx.screen_rect().height() - 286.).clamp(220., 495.))
                .id_salt(platform)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    if compact {
                        ui.spacing_mut().item_spacing.y = 3.;
                    }
                    if local {
                        self.host_options(ui, doctor);
                        self.outcomes(ui);
                    } else {
                        Self::guide(ui, platform);
                    }
                });
            self.command(ui);
            ui.add_space(6.);
            ui.separator();
            let a = band(ui, 36.);
            if button(
                ui,
                cell(
                    a,
                    a.width()
                        - if self.pending.is_some() || local {
                            277.
                        } else {
                            80.
                        },
                    80.,
                ),
                "Close",
                Icon::None,
            )
            .clicked()
            {
                self.open = false;
            }
            let action = tail(a, 187.);
            if self.pending.is_some() {
                if button(ui, action, "Cancel check", Icon::Close).clicked() {
                    self.cancel.store(true, Ordering::Release);
                }
            } else if local && control(ui, action, "Check connection", Icon::Usb, PRIMARY).clicked()
            {
                self.run(ctx);
            }
        });
        if modal.should_close() {
            self.open = false;
        }
        if !self.open {
            self.cancel.store(true, Ordering::Release);
        }
    }

    fn host_options(&mut self, ui: &mut Ui, doctor: &mut Value) {
        let status = band(ui, 38.);
        if doctor["host"] == true {
            badge(ui, status, GOOD, "USB client detected");
        } else {
            badge(ui, status, AMBER, "USB client unavailable");
        }
        right(
            ui,
            status,
            match std::env::consts::OS {
                "macos" => "MacUSBIP",
                "windows" => "usbip-win2 · virtual host controller",
                "linux" => "usbip · vhci_hcd",
                os => os,
            },
            SUB,
        );
        if let Some(why) = doctor["diagnosis"].as_str() {
            ui.colored_label(tone(ui, AMBER), why);
        }
        #[cfg(target_os = "linux")]
        if doctor["usb_helper"] == true {
            ui.label("The USB helper needs local administrator approval. Check group membership and /usr/share/rsk-emu/rsk-emu.sudoers.");
        }
        #[cfg(target_os = "macos")]
        ui.add_enabled_ui(self.pending.is_none(), |ui| self.mac(ui, doctor));
        ui.separator();
        ui.label("Connect a temporary key, check its interfaces and disconnect it. Saved keys stay untouched.");
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            let previous = (self.backend, self.pcsc);
            let options = band(ui, 38.);
            for (i, (backend, name, glyph)) in [
                (Backend::Native, "Native", Icon::Window),
                (Backend::Picoem, "Picoem", Icon::Chip),
            ]
            .into_iter()
            .enumerate()
            {
                let r = cell(options, i as f32 * 116., 110.).shrink2(vec2(0., 2.));
                let bg = if backend == self.backend {
                    PICK
                } else {
                    RAISED
                };
                if control(ui, r, name, glyph, bg).clicked() {
                    self.backend = backend;
                }
            }
            switch(ui, tail(options, 142.), "Check PC/SC", &mut self.pcsc);
            if previous != (self.backend, self.pcsc) {
                self.result = Value::Null;
            }
        });
    }
    fn outcomes(&self, ui: &mut Ui) {
        let data = &self.result["connection"];
        let imported = data["imported"] == true;
        let phase = data["phase"].as_str();
        for (name, description, ok) in [
            Some((
                "Attach",
                "Temporary key",
                imported
                    .then_some(true)
                    .or((phase == Some("import")).then_some(false)),
            )),
            Some((
                "FIDO HID",
                "Authenticator",
                data["fido"].as_bool().filter(|_| imported),
            )),
            Some((
                "OTP HID",
                "Feature reports",
                data["otp"].as_bool().filter(|_| imported),
            )),
            self.pcsc
                .then_some(("CCID", "PC/SC reader", data["pcsc"].as_bool())),
            Some((
                "Disconnect",
                "Release temporary key",
                data["ok"].as_bool().filter(|_| imported),
            )),
        ]
        .into_iter()
        .flatten()
        {
            let row = band(ui, 26.);
            label(ui, row, name, small(), INK);
            label(ui, rest(row, 160.), description, small(), SUB);
            let (text, color) = match ok {
                Some(true) => ("Passed", GOOD),
                Some(false) => ("Failed", AMBER),
                None => ("Not checked", MUTED),
            };
            right(ui, row, text, color);
        }
        if self.pending.is_some() {
            ui.horizontal(|ui| {
                if ui.style().animation_time > 0. {
                    ui.spinner();
                }
                ui.label("Checking connection…");
            });
        } else if let Some(text) = data["detail"].as_str() {
            let color = if self.result["ok"] == true {
                INK
            } else {
                AMBER
            };
            ui.colored_label(tone(ui, color), text);
        }
    }
    fn command(&self, ui: &mut Ui) {
        let pcsc = if self.pcsc { " --wait-pcsc" } else { "" };
        let cmd = format!(
            "rsk-emu doctor --usb --backend {}{pcsc} --timeout 30 --json",
            self.backend.name()
        );
        ui.add_space(8.);
        let r = band(ui, 58.);
        ui.painter().rect_filled(r, 8, tone(ui, SIDE));
        outline(ui, r, LINE);
        let a = inset(r, 14.);
        label(ui, row(a, 4., 23.), "Desktop command", small(), SUB);
        label(ui, row(a, 27., 26.), &cmd, mono(), INK);
        if tool(ui, tail(a, 30.), "Copy command", Icon::Copy).clicked() {
            ui.ctx().copy_text(cmd);
        }
    }
    fn run(&mut self, ctx: &egui::Context) {
        let mut key = defaults();
        key.wait_pcsc = self.pcsc;
        key.backend = self.backend;
        key.timeout = Some(30);
        self.result = Value::Null;
        self.cancel = Arc::default();
        let flag = self.cancel.clone();
        self.pending = Some(Job::spawn(ctx, move || Ok(host::probe::check(&key, &flag))));
    }

    #[cfg(target_os = "macos")]
    fn mac(&mut self, ui: &mut Ui, doctor: &mut Value) {
        use host::preferences as prefs;
        if let Some(choice) = Job::take(&mut self.chooser) {
            match choice.and_then(|selected| {
                selected
                    .map(|path| prefs::select(Path::new(&path)))
                    .transpose()
            }) {
                Ok(Some(())) => {
                    self.message.clear();
                    self.result = Value::Null;
                    *doctor = host::doctor();
                }
                Ok(None) => (),
                Err(e) => self.message = format!("{e:#}"),
            }
        }
        if let Some(path) = doctor["client_path"].as_str().filter(|s| !s.is_empty()) {
            egui::Frame::new()
                .inner_margin(10)
                .corner_radius(6)
                .fill(tone(ui, FIELD))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(egui::RichText::new(path).font(mono()))
                            .wrap()
                            .selectable(true),
                    );
                });
        }
        ui.horizontal_wrapped(|ui| {
            if let Some(v) = doctor["client_version"].as_str() {
                ui.label(format!("MacUSBIP {v}"));
            }
            if doctor["client_override"] == true {
                ui.weak("·  RSK_EMU_MACUSBIP");
            }
            ui.hyperlink_to(
                "Download MacUSBIP",
                "https://github.com/tarekwasfy01/MacUSBIP/releases/latest",
            );
            if doctor["client_override"] != true
                && ui
                    .add_enabled(
                        self.chooser.is_none(),
                        egui::Button::new("Choose application…"),
                    )
                    .clicked()
            {
                self.chooser = Some(dialogs::browse(ui.ctx(), dialogs::Kind::File));
            }
        });
        ui.collapsing("Command-line tool", |ui| self.command_line(ui));
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
    }
    #[cfg(target_os = "macos")]
    fn command_line(&mut self, ui: &mut Ui) {
        use host::preferences as prefs;
        if let Ok(dest) = prefs::cli_path() {
            let installed = prefs::installed(&dest);
            ui.monospace(dest.display().to_string());
            let found = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .map(|dir| dir.join("rsk-emu"))
                .find(|file| file.is_file());
            match found {
                Some(p) if p != dest => {
                    ui.colored_label(tone(ui, AMBER), format!("First on PATH: {}", p.display()));
                }
                None if installed => {
                    ui.label("Add $HOME/.local/bin to your shell PATH.");
                }
                _ => (),
            }
            if !installed && dest.symlink_metadata().is_ok() {
                ui.colored_label(tone(ui, AMBER), "Another command already uses this path.");
            } else if ui
                .button(if installed {
                    "Remove command-line tool"
                } else {
                    "Install command-line tool"
                })
                .clicked()
            {
                self.message = match prefs::install(&dest, installed) {
                    Ok(()) if installed => "Link removed.".into(),
                    Ok(()) => "Link created. Open a new terminal to check your PATH.".into(),
                    Err(e) => format!("{e:#}"),
                };
            }
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
#[path = "connection_tests.rs"]
mod tests;
