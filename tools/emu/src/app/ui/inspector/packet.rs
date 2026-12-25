// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation
)]

use super::*;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use minicbor::{Decoder, data::Type};
use rsk_usb::ctaphid::{CTAPHID_CBOR, HID_RPT_SIZE};
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Fields,
    Diagnostic,
    Json,
    Hex,
    Base64,
    Frames,
}

fn complete(row: &Value) -> Option<Vec<u8>> {
    if row.get("masked")? != false {
        return None;
    }
    let header = match row.get("protocol")?.as_str()? {
        "CTAPHID" => 1,
        "CCID" => 10,
        _ => return None,
    };
    let length = usize::try_from(row.get("length")?.as_u64()?)
        .ok()?
        .checked_add(header)?;
    let raw = row.get("raw")?.as_str()?;
    let bytes = raw
        .split_ascii_whitespace()
        .map(|b| {
            if b.len() != 2 {
                return None;
            }
            u8::from_str_radix(b, 16).ok()
        })
        .collect::<Option<Vec<_>>>()?;
    (bytes.len() == length).then_some(bytes)
}

fn value(d: &mut Decoder<'_>, depth: u8, output: &mut String) -> Option<()> {
    if depth > 16 {
        return None;
    }
    let ty = d.datatype().ok()?;
    match ty {
        Type::Bool => write!(output, "{}", d.bool().ok()?).ok()?,
        Type::Null => {
            d.null().ok()?;
            output.push_str("null");
        }
        Type::U8
        | Type::U16
        | Type::U32
        | Type::U64
        | Type::I8
        | Type::I16
        | Type::I32
        | Type::I64
        | Type::Int => write!(output, "{}", d.int().ok()?).ok()?,
        Type::Bytes => {
            output.push_str("h'");
            for byte in d.bytes().ok()? {
                write!(output, "{byte:02x}").ok()?;
            }
            output.push('\'');
        }
        Type::String => output.push_str(&serde_json::to_string(d.str().ok()?).ok()?),
        Type::Array | Type::Map => {
            let map = ty == Type::Map;
            let n = if map {
                d.map().ok()??
            } else {
                d.array().ok()??
            };
            output.push(if map { '{' } else { '[' });
            let indent = "  ".repeat(usize::from(depth));
            for i in 0..n {
                if i != 0 {
                    output.push(',');
                }
                write!(output, "\n{indent}  ").ok()?;
                value(d, depth + 1, output)?;
                if map {
                    output.push_str(": ");
                    value(d, depth + 1, output)?;
                }
            }
            if n > 0 {
                write!(output, "\n{indent}").ok()?;
            }
            output.push(if map { '}' } else { ']' });
        }
        _ => return None,
    }
    Some(())
}
fn diagnostic(bytes: &[u8]) -> Option<String> {
    let [CTAPHID_CBOR, _, body @ ..] = bytes else {
        return None;
    };
    let mut decoder = Decoder::new(body);
    let mut text = String::new();
    value(&mut decoder, 0, &mut text)?;
    (decoder.position() == body.len()).then_some(text)
}

fn public_fields(v: &Value) -> Option<String> {
    // Masked rows supply public summaries, never a partial byte stream for the decoder.
    let mut fields = Vec::new();
    if let Some(decoded) = v.get("decoded").and_then(Value::as_object) {
        for &(key, name) in requests::GET_INFO_FIELDS {
            if let Some(item) = decoded.get(name) {
                let data = if name == "aaguid" {
                    format!("h'{}'", item.as_str()?.replace(' ', ""))
                } else {
                    item.to_string()
                };
                fields.push(format!("  {key}: {data}  / {name} /"));
            }
        }
        if fields.is_empty() {
            for (name, item) in decoded {
                fields.push(format!("  {}: {item}", json!(name)));
            }
        }
    } else {
        for name in [
            "ctap_command",
            "rp_id",
            "algorithms",
            "extensions",
            "rk",
            "up",
            "uv",
            "credential_count",
        ] {
            if let Some(item) = v.get(name) {
                fields.push(format!("  {}: {item}", json!(name)));
            }
        }
    }
    (!fields.is_empty()).then(|| {
        format!(
            "/ Public fields only · masked or summarized /\n{{\n{}\n}}",
            fields.join(",\n")
        )
    })
}

fn frames(bytes: &[u8]) -> String {
    // The inspector receives reassembled messages. Padding and URB boundaries are unknown.
    let mut output = String::from("Payload by HID frame · derived from message length\n");
    let Some((cmd, mut payload)) = bytes.split_first() else {
        return output;
    };
    let _ = write!(output, "Command {cmd:02X}");
    for n in 0.. {
        let capacity = HID_RPT_SIZE - if n == 0 { 7 } else { 5 };
        let (part, rest) = payload.split_at(capacity.min(payload.len()));
        let _ = write!(output, "\n#{n}  ·  {} B\n", part.len());
        for b in part {
            let _ = write!(output, "{b:02X} ");
        }
        if rest.is_empty() {
            break;
        }
        payload = rest;
    }
    output
}

pub(super) fn show(ui: &mut Ui, v: &Value) -> bool {
    let hid = v.get("protocol").is_some_and(|p| p == "CTAPHID");
    let raw = v.get("raw").and_then(Value::as_str);
    let bytes = complete(v);
    let cbor = hid
        && raw
            .and_then(|h| h.split_ascii_whitespace().next())
            .and_then(|byte| u8::from_str_radix(byte, 16).ok())
            == Some(CTAPHID_CBOR);
    let id = ui.id().with("packet-format");
    let mut tab = ui
        .data(|d| d.get_temp::<Format>(id))
        .unwrap_or(Format::Fields);
    let formats = [
        (Format::Fields, "Details", true),
        (Format::Diagnostic, "CBOR diagnostic", cbor),
        (Format::Json, "JSON", true),
        (Format::Hex, "Hex", raw.is_some()),
        (Format::Base64, "Base64URL", bytes.is_some()),
        (Format::Frames, "HID frames", hid && bytes.is_some()),
    ];
    if !formats.iter().any(|&(f, _, enabled)| f == tab && enabled) {
        tab = Format::Fields;
    }
    let available = formats
        .iter()
        .filter(|(_, _, enabled)| *enabled)
        .map(|(f, name, _)| (*f, *name))
        .collect::<Vec<_>>();
    let width: f32 = available
        .iter()
        .map(|(_, name)| {
            ui.painter()
                .layout_no_wrap((*name).into(), small(), INK)
                .size()
                .x
                + 22.
        })
        .sum();
    if ui.available_width() + 22. >= width {
        let r = band(ui, 38.);
        tabs(ui, r, &mut tab, &available);
    } else {
        ui.horizontal_wrapped(|ui| {
            for &(f, name) in &available {
                ui.selectable_value(&mut tab, f, name);
            }
        });
    }
    ui.add_space(12.);
    ui.data_mut(|d| d.insert_temp(id, tab));
    let out = match tab {
        Format::Fields => return false,
        Format::Diagnostic if cbor => bytes
            .as_deref()
            .and_then(diagnostic)
            .or_else(|| public_fields(v)),
        Format::Diagnostic => None,
        Format::Json => Some(format!("{v:#}")),
        Format::Hex => raw.map(str::to_owned),
        Format::Base64 => bytes.map(|data| URL_SAFE_NO_PAD.encode(data)),
        Format::Frames => bytes.map(|data| frames(&data)),
    };
    if let Some(text) = out {
        if ui.button("Copy view").clicked() {
            ui.ctx().copy_text(text.clone());
        }
        ui.add_space(10.);
        egui::Frame::NONE
            .inner_margin(14.)
            .fill(tone(ui, HEAD))
            .stroke(egui::Stroke::new(1_f32, tone(ui, LINE)))
            .corner_radius(8.)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    egui::Label::new(egui::RichText::new(text).monospace())
                        .selectable(true)
                        .wrap(),
                );
            });
    } else {
        ui.weak("No complete, unmasked CBOR body is available.");
    }
    true
}
#[cfg(test)]
#[allow(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "Known packet sizes and fields in test fixtures."
)]
#[path = "packet_tests.rs"]
mod tests;
