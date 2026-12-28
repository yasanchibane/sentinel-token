// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use crate::applets::admin_tests::{back, taps};
use crate::tests::{Env, nowhere};

#[test]
fn each_scan_shows_its_page_number_and_whether_more_scans_are_needed() {
    let env = Env::new();
    let bytes = [0; PAGE + 1];
    for (size, title, page, total) in [
        (PAGE, "Public data", 1, 1),
        (PAGE + 1, "Scan in order", 1, 2),
        (PAGE + 1, "Scan in order", 2, 2),
    ] {
        let taps_before_exit = usize::from(page == 2);
        let mut ui = env.ui(taps(&[nowhere(), back()][1 - taps_before_exit..]));
        env.local(&mut ui).public_qr(Format::X509, &bytes[..size]);
        assert!(ui.touch.0.is_empty());
        let mut expected = env.ui(taps(&[]));
        rsk_ui::render_key_bytes(&mut expected.frame(), title, &[], page, total).unwrap();
        // The QR blit follows the title and page counter in a separate transfer.
        assert_eq!(
            ui.panel.frame_hashes.last(),
            Some(&expected.panel.raster_hash()),
            "{page}/{total}"
        );
    }
}

#[test]
fn each_export_page_draws_a_centered_matrix_with_a_white_quiet_zone() {
    let env = Env::new();
    let data = [0; PAGE + 1];
    let first = std::format!(
        "-----BEGIN CERTIFICATE-----\n{}",
        ("A".repeat(64) + "\n").repeat(13)
    );
    for (page, message) in [first.as_bytes(), b"AA==\n-----END CERTIFICATE-----\n"]
        .into_iter()
        .enumerate()
    {
        let mut ui = env.ui(taps(&[nowhere(), back()][1 - page..]));
        env.local(&mut ui).public_qr(Format::X509, &data);
        assert!(ui.touch.0.is_empty() && !ui.panel.oob);
        let mut temp = [0; MAX.buffer_len()];
        let mut modules = [0; MAX.buffer_len()];
        temp[..message.len()].copy_from_slice(message);
        let qr = QrCode::encode_binary(
            &mut temp,
            message.len(),
            &mut modules,
            QrCodeEcc::Low,
            Version::MIN,
            MAX,
            None,
            true,
        )
        .unwrap();
        let side = qr.size() + 8;
        let scale = 220 / side;
        let width = side * scale;
        let left = (i32::from(rsk_ui::PANEL_W) - width) / 2;
        let top = 166 - width / 2;
        let &(rect, count) = ui.panel.contiguous_blits.last().unwrap();
        assert_eq!(rect.top_left, EgPoint::new(left, top));
        assert_eq!(rect.size, Size::new_equal(width as u32));
        assert_eq!(count, (width * width) as usize);
        for y in 0..width {
            for x in 0..width {
                let expected = if qr.get_module(x / scale - 4, y / scale - 4) {
                    Rgb565::BLACK
                } else {
                    Rgb565::WHITE
                };
                let offset = (top + y) as usize * rsk_ui::PANEL_W as usize + (left + x) as usize;
                assert_eq!(
                    ui.panel.pixels()[offset],
                    expected,
                    "page {page} at {x},{y}"
                );
            }
        }
    }
}

#[test]
fn offline_qr_keeps_one_armor_envelope_across_pages() {
    let mut temp = [0; MAX.buffer_len()];
    let mut modules = [0; MAX.buffer_len()];
    for format in [
        Format::OpenPgp,
        Format::X509,
        Format::PublicKey,
        Format::Body,
    ] {
        let len = encode(format, &[0xff; PAGE], true, true, &mut temp).unwrap();
        assert!(
            QrCode::encode_binary(
                &mut temp,
                len,
                &mut modules,
                QrCodeEcc::Low,
                Version::MIN,
                MAX,
                None,
                true
            )
            .is_ok()
        );
    }
    let len = encode(Format::OpenPgp, &[0xfb, 0xff, 0xff], true, false, &mut temp).unwrap();
    assert_eq!(
        &temp[..len],
        b"-----BEGIN PGP PUBLIC KEY BLOCK-----\n\n+///\n"
    );
    let len = encode(Format::OpenPgp, &[0xff], false, true, &mut temp).unwrap();
    assert_eq!(&temp[..len], b"/w==\n-----END PGP PUBLIC KEY BLOCK-----\n");
    let len = encode(Format::Body, &[0xfb, 0xff], true, true, &mut temp).unwrap();
    assert_eq!(&temp[..len], b"+/8=\n");
}
