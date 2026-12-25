// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Expand the panel's big-endian RGB565 pixels for the desktop texture.
use super::{egui, panel};
use egui::Color32;

pub(super) fn image(bytes: &[u8]) -> egui::ColorImage {
    let pixels = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| {
            let v = u16::from_be_bytes(pair);
            Color32::from_rgb(
                ((v >> 11) * 255 / 31) as u8,
                (((v >> 5) & 63) * 255 / 63) as u8,
                ((v & 31) * 255 / 31) as u8,
            )
        })
        .collect();
    egui::ColorImage::new([panel::WIDTH, panel::HEIGHT], pixels)
}

#[cfg(test)]
#[path = "lcd_tests.rs"]
mod tests;
