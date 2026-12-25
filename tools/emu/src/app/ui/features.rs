// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use profile::cache::{self, Features};

fn description(name: &str) -> (&'static str, &'static str) {
    match name {
        "always-uv" => ("Verification", "Require user verification by default"),
        "strong-pin" => ("Verification", "Apply stronger PIN rules"),
        "pinplus" => ("Verification", "Enable PIN+ support"),
        "strict-up" => ("Verification", "Apply strict presence checks"),
        "strict-config" => ("Verification", "Require confirmation for configuration"),
        "fips-profile" => ("Verification", "Select the FIPS policy profile"),
        "advertise-pqc" => ("Algorithms", "Advertise post-quantum algorithms"),
        "composite-pqc" => ("Algorithms", "Enable composite signatures"),
        "pqc-attestation" => ("Algorithms", "Provision ML-DSA-44 enterprise attestation"),
        "pqc-long-attestation" => ("Algorithms", "Experimental long EA replies (custom client)"),
        "pqc-self-attestation" => (
            "Algorithms",
            "Allow self-attestation for both ML-DSA-87 variants",
        ),
        "preview-sign" => ("Algorithms", "Enable preview signing"),
        "largeblob-ext" => ("Extensions", "CTAP 2.3 largeBlob extension"),
        "ea-conformance-rpid" => ("Conformance", "Enterprise attestation test RP"),
        "fido-conformance" => ("Conformance", "FIDO test configuration"),
        _ => ("Other", "Device build option"),
    }
}
pub fn picker(ui: &mut Ui, selection: &mut String, expanded: bool, map: Option<&Features>) -> bool {
    let Some(map) = map else {
        ui.weak("Check prerequisites or load the revision's sources to list available features.");
        return ui
            .add(
                editor::input(selection, ui.available_width())
                    .hint_text("Feature names, comma separated"),
            )
            .changed();
    };
    let mut names: Vec<_> = map.keys().collect();
    names.sort_by_key(|s| description(s).0);
    let mut explicit: Vec<String> = selection
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let mut changed = false;
    let id = ui.id().with("feature-filters");
    let (mut search, mut active_only, mut manual) = ui
        .data(|d| d.get_temp::<(String, bool, bool)>(id))
        .unwrap_or_default();
    let deps = cache::expand(map, &explicit);
    let required = deps.as_ref().map_or(0, |all| {
        all.iter().filter(|n| !explicit.contains(n)).count()
    });
    let summary = if explicit.is_empty() {
        "Default firmware".to_owned()
    } else {
        format!("{} selected · {required} required", explicit.len())
    };
    let render = |ui: &mut Ui| {
        let head = band(ui, 38.);
        label(ui, head, "Cargo features", body(), INK);
        label(ui, rest(head, 116.), &summary, small(), SUB);
        if link(ui, tail(head, 136.), "Reset to defaults") {
            explicit.clear();
            search.clear();
            active_only = false;
            manual = false;
            changed = true;
            return;
        }
        let bar = band(ui, 34.);
        let width = bar.width() - 248.;
        if manual {
            changed |= ui
                .place(
                    cell(bar, 0., bar.width() - 130.),
                    editor::input(selection, bar.width() - 130.)
                        .hint_text("Feature names, comma separated"),
                )
                .changed();
        } else {
            ui.scope(|ui| {
                ui.visuals_mut().extreme_bg_color = tone(ui, FIELD);
                super::input(ui, cell(bar, 0., width), &mut search, "Find a feature");
            });
            let mode = if active_only {
                "Show all"
            } else {
                "Show active"
            };
            if button(ui, cell(bar, width + 8., 110.), mode, Icon::None).clicked() {
                active_only = !active_only;
            }
        }
        let toggle = if manual { "Show list" } else { "Edit as text" };
        if button(ui, tail(bar, 122.), toggle, Icon::None).clicked() {
            manual = !manual;
        }
        ui.add_space(10.);
        if let Err(e) = &deps {
            ui.colored_label(
                tone(ui, AMBER),
                format!("Unavailable features · {e}. Edit the selection or reset to defaults."),
            );
        }
        if manual {
            return;
        }
        let needle = search.trim().to_ascii_lowercase();
        ui.spacing_mut().item_spacing.y = 0.;
        let mut section = "";
        for name in names {
            let (group, help) = description(name);
            let mut active = explicit.contains(name);
            let required_by = map.iter().find(|(flag, list)| {
                explicit.contains(flag) && list.contains(name) && *flag != name
            });
            let implied = !active && required_by.is_some();
            active |= implied;
            if (active_only && !active)
                || ![name.as_str(), group, help]
                    .iter()
                    .any(|s| s.to_ascii_lowercase().contains(&needle))
            {
                continue;
            }
            if section != group {
                section = group;
                let r = band(ui, 34.);
                fill(ui, r, SIDE);
                label(ui, inset(r, 12.), group, strong(13.), INK);
            }
            let r = band(ui, 38.);
            let split = (r.width() * 0.42).max(215.);
            let mut check = child(ui, name, cell(r, 12., split - 20.));
            if implied {
                check.disable();
            }
            if check
                .with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.checkbox(&mut active, egui::RichText::new(name).monospace())
                })
                .inner
                .changed()
            {
                if active {
                    explicit.push(name.clone());
                } else {
                    explicit.retain(|v| v != name);
                }
                changed = true;
            }
            let text = if let Some((flag, _)) = required_by
                && implied
            {
                format!("Required by {flag}")
            } else {
                help.to_owned()
            };
            let desc = rest(r, split);
            label(ui, desc, &text, small(), SUB);
            ui.interact(desc, ui.id().with(("help", name)), egui::Sense::hover())
                .on_hover_text(text);
            line(ui, r);
        }
        if section.is_empty() {
            ui.weak("No matching features");
        }
        ui.add_space(8.);
        ui.weak("Changes apply to new builds. Dependencies are selected automatically.");
    };
    if expanded {
        ui.scope(render);
    } else {
        egui::CollapsingHeader::new("Cargo features")
            .id_salt("build_options")
            .show(ui, render);
    }
    ui.data_mut(|d| d.insert_temp(id, (search, active_only, manual)));
    if changed && !manual {
        explicit.sort();
        *selection = explicit.join(",");
    }
    changed
}
