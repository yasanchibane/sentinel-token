// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Offline export of public objects. QR pages carry consecutive Base64 lines.
use super::*;
use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};

const MAX: Version = Version::new(21);
// 13 complete Base64 lines leave room for both armor markers on one symbol.
const PAGE: usize = 48 * 13;
const _: () = assert!((17 + 4 * 21 + 8) * 2 <= rsk_ui::PANEL_W);

#[derive(Clone, Copy)]
pub(super) enum Format {
    OpenPgp,
    X509,
    Body,
    PublicKey,
}

fn encode(
    format: Format,
    chunk: &[u8],
    first: bool,
    last: bool,
    out: &mut [u8; MAX.buffer_len()],
) -> Option<usize> {
    let (begin, end) = match format {
        Format::OpenPgp => (
            "-----BEGIN PGP PUBLIC KEY BLOCK-----\n\n",
            "-----END PGP PUBLIC KEY BLOCK-----\n",
        ),
        Format::X509 => (
            "-----BEGIN CERTIFICATE-----\n",
            "-----END CERTIFICATE-----\n",
        ),
        Format::PublicKey => ("-----BEGIN PUBLIC KEY-----\n", "-----END PUBLIC KEY-----\n"),
        Format::Body => ("", ""),
    };
    let mut n = 0;
    if first {
        n = begin.len();
        out[..n].copy_from_slice(begin.as_bytes());
    }
    for line in chunk.chunks(48) {
        let size = rsk_crypto::base64url::encode(&mut out[n..], line).ok()?;
        for c in &mut out[n..n + size] {
            *c = match *c {
                b'-' => b'+',
                b'_' => b'/',
                other => other,
            };
        }
        n += size;
        let padding = (4 - size % 4) % 4;
        out[n..n + padding].fill(b'=');
        n += padding;
        out[n] = b'\n';
        n += 1;
    }
    if last {
        out[n..n + end.len()].copy_from_slice(end.as_bytes());
        n += end.len()
    }
    Some(n)
}

impl<'a, P, T, H, S, R> Local<'_, 'a, P, T, H, S, R>
where
    P: rsk_ui::scene::FrameTarget,
    T: TouchPad,
    H: Hooks,
    S: rsk_fs::Storage,
    R: rsk_sdk::Rng,
{
    #[inline(never)]
    pub(super) fn public_qr(&mut self, format: Format, data: &[u8]) {
        let mut temp = [0; MAX.buffer_len()];
        let mut modules = [0; MAX.buffer_len()];
        let count = data.len().div_ceil(PAGE);
        for (index, chunk) in data.chunks(PAGE).enumerate() {
            let Some(len) = encode(format, chunk, index == 0, index + 1 == count, &mut temp) else {
                return;
            };
            let Ok(qr) = QrCode::encode_binary(
                &mut temp,
                len,
                &mut modules,
                QrCodeEcc::Low,
                Version::MIN,
                MAX,
                None,
                true,
            ) else {
                self.key_note("QR unavailable", &["Use the hex view"]);
                return;
            };
            let title = if count == 1 {
                "Public data"
            } else {
                "Scan in order"
            };
            if rsk_ui::render_key_bytes(
                &mut self.frame(),
                title,
                &[],
                index as u16 + 1,
                count as u16,
            )
            .is_err()
            {
                return;
            }
            // Stream the matrix in a single blit. A direct blit invalidates the
            // panel's damage tags, so the next scene fully erases the matrix.
            let side = qr.size() + 8;
            let scale = 220 / side;
            let width = side * scale;
            let rect = Rectangle::new(
                EgPoint::new((i32::from(rsk_ui::PANEL_W) - width) / 2, 166 - width / 2),
                Size::new_equal(width as u32),
            );
            let pixels = (0..width * width).map(|p| {
                if qr.get_module((p % width) / scale - 4, (p / width) / scale - 4) {
                    Rgb565::BLACK
                } else {
                    Rgb565::WHITE
                }
            });
            if self.panel.fill_contiguous(&rect, pixels).is_err() || !self.next_key_page() {
                return;
            }
        }
    }
}

#[cfg(test)]
#[path = "public_qr_tests.rs"]
mod tests;
