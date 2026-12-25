// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

pub(super) const BOARDS: [(&str, &str); 3] = [
    ("RP2350-One", "default"),
    ("Touch LCD 2.8″", profile::DISPLAY),
    ("Touch LCD 2.8″ v2 (Picoem)", profile::DISPLAY_V2),
];
pub(super) const INTERFACES: [(&str, &str); 3] =
    [("fido", "FIDO HID"), ("ccid", "CCID"), ("otp", "OTP HID")];

// Keep optional fields absent until the user actually changes a default.
fn remove(data: &mut Value, section: &str, key: &str) {
    if let Some(table) = data[section].as_object_mut() {
        table.remove(key);
        if table.is_empty()
            && let Some(doc) = data.as_object_mut()
        {
            doc.remove(section);
        }
    }
}

fn identity(ui: &mut egui::Ui, data: &mut Value) {
    let mut preset = if data["usb"]["vid"].is_number() {
        "Custom"
    } else {
        data["usb"]["vidpid"].as_str().unwrap_or("RSKey")
    }
    .to_owned();
    let previous = preset.clone();
    ui.horizontal(|ui| {
        editor::column(ui, 176., egui::Label::new("USB identity"));
        for (id, name) in [
            ("RSKey", "RS-Key"),
            ("Yubikey5", "YubiKey 5"),
            ("Custom", "Custom"),
        ] {
            ui.selectable_value(&mut preset, id.into(), name);
        }
        if preset != previous {
            for key in ["vidpid", "vid", "pid"] {
                remove(data, "usb", key);
            }
            if preset == "Custom" {
                let (vid, pid) = profile::Usb::default().ids();
                data["usb"]["vid"] = json!(vid);
                data["usb"]["pid"] = json!(pid);
            } else {
                data["usb"]["vidpid"] = json!(preset);
            }
        }
        if preset == "Custom" {
            ui.spacing_mut().interact_size = vec2(68., 32.);
            for key in ["vid", "pid"] {
                let mut n = data["usb"][key].as_u64().unwrap_or_default();
                ui.label(key.to_uppercase());
                if ui
                    .add(
                        egui::DragValue::new(&mut n)
                            .hexadecimal(4, false, true)
                            .range(1..=65535),
                    )
                    .changed()
                {
                    data["usb"][key] = json!(n);
                }
            }
        }
    });

    for (section, key, label) in [
        ("identity", "chip_id", "Chip ID (16 hex digits)"),
        ("usb", "manufacturer", "Manufacturer"),
        ("usb", "product", "Product"),
        ("usb", "serial", "Serial (native only)"),
    ] {
        let mut field = data[section][key].as_str().unwrap_or_default().to_owned();
        ui.horizontal(|ui| {
            editor::column(ui, 176., egui::Label::new(label));
            if ui
                .add(editor::input(&mut field, ui.available_width()))
                .changed()
            {
                if field.is_empty() {
                    remove(data, section, key);
                } else {
                    data[section][key] = json!(field);
                }
            }
        });
    }
}

pub(super) fn show(ui: &mut egui::Ui, data: &mut Value) {
    let mut board = data["build"]["board"]
        .as_str()
        .unwrap_or("default")
        .to_owned();
    let previous = board.clone();
    ui.horizontal_wrapped(|ui| {
        editor::column(ui, 176., egui::Label::new("Board"));
        for (name, value) in BOARDS {
            ui.selectable_value(&mut board, value.into(), name);
        }
    });
    if board != previous {
        data["build"]["board"] = json!(board);
    }
    ui.separator();
    identity(ui, data);
    let mut selected = vec![];
    let mut changed = false;
    ui.horizontal(|ui| {
        editor::column(ui, 176., egui::Label::new("USB interfaces"));
        for (key, name) in INTERFACES {
            let mut on = data["usb"]["interfaces"]
                .as_array()
                .is_none_or(|a| a.iter().any(|v| v == key));
            let prev = on;
            ui.toggle_value(&mut on, name);
            changed |= on != prev;
            if on {
                selected.push(key);
            }
        }
        ui.add_space(6.);
        ui.weak("Keep FIDO or CCID enabled.\nCard profiles require CCID.");
    });
    if changed {
        data["usb"]["interfaces"] = json!(selected);
    }
    ui.separator();
    let mut timeout = data["presence"]["timeout"].as_u64().unwrap_or(30);
    let mut custom = data["presence"]["timeout"].is_number();
    let r = band(ui, 34.);
    let previous = custom;
    switch(ui, r, "Custom presence timeout", &mut custom);
    if previous && !custom {
        remove(data, "presence", "timeout");
    }
    if custom {
        ui.place(
            cell(r, 182., 105.),
            egui::DragValue::new(&mut timeout)
                .range(10..=255)
                .suffix(" s"),
        );
        data["presence"]["timeout"] = json!(timeout);
    }
}
