// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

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
}
