// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

fn entry(ui: &mut Ui, name: &str, value: &str) {
    ui.horizontal_top(|ui| {
        column(
            ui,
            166.,
            egui::Label::new(egui::RichText::new(name).color(tone(ui, SUB))),
        );
        ui.add(
            egui::Label::new(egui::RichText::new(value).monospace())
                .wrap()
                .selectable(true),
        );
    });
    ui.separator();
}

impl Editor {
    pub(super) fn review(&self, ui: &mut Ui) {
        let data = &self.data;
        let build = &data["build"];
        let usb = &data["usb"];
        let board = build["board"].as_str().unwrap_or("default");
        let board_name = hardware::BOARDS
            .iter()
            .find(|(_, id)| *id == board)
            .map_or(board, |(name, _)| *name);
        entry(ui, "Board", board_name);
        let channels = hardware::INTERFACES
            .into_iter()
            .filter_map(|(id, name)| {
                usb["interfaces"]
                    .as_array()
                    .is_none_or(|v| v.iter().any(|key| key == id))
                    .then_some(name)
            })
            .collect::<Vec<_>>();
        entry(ui, "USB interfaces", &channels.join(" · "));
        if let (Some(vid), Some(pid)) = (usb["vid"].as_u64(), usb["pid"].as_u64()) {
            entry(ui, "USB identity", &format!("{vid:04x}:{pid:04x}"));
        } else {
            entry(
                ui,
                "USB identity",
                usb["vidpid"].as_str().unwrap_or("RSKey"),
            );
        }
        let default = "Firmware default";
        let timeout = data["presence"]["timeout"]
            .as_u64()
            .map(|n| format!("{n} s"));
        entry(
            ui,
            "Presence timeout",
            timeout.as_deref().unwrap_or(default),
        );
        entry(
            ui,
            "Revision",
            build["revision"].as_str().unwrap_or("Bundled"),
        );
        let features = build.get("features").map(metadata::value);
        entry(ui, "Cargo features", features.as_deref().unwrap_or(default));
        let apps = data["management"]["enabled"].as_array().map(|list| {
            if list.is_empty() {
                "None".to_owned()
            } else {
                list.iter()
                    .filter_map(Value::as_str)
                    .map(app_label)
                    .collect::<Vec<_>>()
                    .join(" · ")
            }
        });
        entry(ui, "Applications", apps.as_deref().unwrap_or(default));
        let brightness = data["led"]["brightness"]
            .as_u64()
            .map(|n| format!("{n} / 255"));
        entry(
            ui,
            "Idle LED brightness",
            brightness.as_deref().unwrap_or(default),
        );
        let fields = CREDENTIALS
            .into_iter()
            .filter_map(|(app, key, label)| (!data[app][key].is_null()).then_some(label))
            .collect::<Vec<_>>();
        let names = fields.join(" · ");
        entry(
            ui,
            "Credentials",
            if names.is_empty() { "None" } else { &names },
        );
        if let Some(min) = data["fido"]["min_pin_length"].as_u64() {
            entry(ui, "FIDO PIN length", &format!("Minimum {min}"));
        }
        if let Some(always) = data["fido"]["always_uv"].as_bool() {
            entry(
                ui,
                "User verification",
                if always {
                    "Always verify"
                } else {
                    "On request"
                },
            );
        }
        if profile::literals(data) {
            ui.colored_label(
                tone(ui, AMBER),
                "This profile contains literal test values. Export only to a private file.",
            );
        } else {
            ui.weak("Valid changes save to the local profile library. Export a copy to use it elsewhere.");
        }
    }
}
