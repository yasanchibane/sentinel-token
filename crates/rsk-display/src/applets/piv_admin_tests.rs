// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use crate::applets::admin_tests::{back, row, taps};
use crate::tests::{Env, Pad, center, dev, nowhere, pin_entry};

fn protected() -> Env {
    let env = Env::new();
    scan_files(&dev(), &mut env.fs.borrow_mut(), &mut *env.rng.borrow_mut()).unwrap();
    assert_eq!(
        rsk_piv::protect_mgm_key(&dev(), &mut env.fs.borrow_mut(), &mut *env.rng.borrow_mut()),
        Sw::OK
    );
    env
}

fn algo(i: u16) -> rsk_ui::Point {
    center(rsk_ui::row_rect(rsk_ui::PIV_KEYGEN_PICK_TOP, i))
}

#[test]
fn a_retired_menu_row_and_its_detail_refer_to_the_same_slot() {
    let env = Env::new();
    let slot = 0x94;
    env.fs
        .borrow_mut()
        .put(cert_fid_for_slot(slot).unwrap(), &[0x70, 1, 1])
        .unwrap();
    let mut ui = env.ui(taps(&[row(3), row(3), back()]));
    env.local(&mut ui).choose_retired();
    let mut expected = env.ui(Pad::idle());
    rsk_ui::render_key_menu(
        &mut expected.frame(),
        "Choose slot",
        &[
            ("91", "Empty"),
            ("92", "Empty"),
            ("93", "Empty"),
            ("94", "Cert"),
            ("95", "Empty"),
        ],
    )
    .unwrap();
    assert!(
        ui.panel
            .frame_hashes
            .contains(&expected.panel.raster_hash())
    );
    let detail = env.local(&mut expected).load_piv_slot(slot);
    rsk_ui::render_piv_slot(&mut expected.frame(), &detail).unwrap();
    assert_eq!(ui.panel.raster_hash(), expected.panel.raster_hash());
}

#[test]
fn slot_details_ignore_unrelated_taps_and_never_edit_attestation() {
    let env = Env::new();
    for (slot, point) in [
        (SLOT_SIGNATURE, nowhere()),
        (SLOT_ATTESTATION, center(rsk_ui::KEY_ACTION)),
    ] {
        let mut ui = env.ui(taps(&[point, back()]));
        env.local(&mut ui).run_piv_slot(slot);
        let mut expected = env.ui(Pad::idle());
        let detail = env.local(&mut expected).load_piv_slot(slot);
        rsk_ui::render_piv_slot(&mut expected.frame(), &detail).unwrap();
        assert_eq!(ui.panel.raster_hash(), expected.panel.raster_hash());
    }
}

#[test]
fn generation_confirms_the_slot_and_exact_policy_before_writing() {
    let env = protected();
    for (pin, touch, pin_text, touch_text) in [
        (0, 0, "PIN always", "Touch always"),
        (1, 1, "PIN always", "Touch cached"),
        (2, 2, "PIN once", "No touch"),
        (3, 0, "No PIN", "Touch always"),
    ] {
        let mut points = vec![algo(0), row(pin), row(touch)];
        points.extend(pin_entry(&DEFAULT_PIN[..PIN_MIN_LEN]));
        points.push(back());
        let mut ui = env.ui(taps(&points));
        env.local(&mut ui).manage_piv(SLOT_SIGNATURE);
        let mut expected = env.ui(Pad::idle());
        rsk_ui::render_key_confirm(
            &mut expected.frame(),
            "Generate key?",
            &["PIV 9C", "NIST P-256", pin_text, touch_text, "Empty slot"],
            "Hold to confirm",
            rsk_ui::theme::ACCENT_FILL,
        )
        .unwrap();
        assert_eq!(ui.panel.raster_hash(), expected.panel.raster_hash());
        assert!(!info::read_slot(&mut env.fs.borrow_mut(), SLOT_SIGNATURE).present);
    }
}

#[test]
fn cancelling_either_setup_prompt_cannot_provision_the_slot() {
    let env = Env::new();
    for i in [1, 0] {
        let mut points = vec![algo(0), row(1), row(0), row(i)];
        if i == 0 {
            points.push(center(rsk_ui::PIN_CANCEL_RECT));
        }
        let mut ui = env.ui(taps(&points));
        env.local(&mut ui).manage_piv(SLOT_SIGNATURE);
        assert!(ui.touch.0.is_empty());
        assert!(!panel::protected(&mut env.fs.borrow_mut()).unwrap());
        assert_eq!(ui.hooks.card_changed, 0);
    }
}

#[test]
fn failed_changes_distinguish_retries_blocked_pin_and_storage_faults() {
    let env = Env::new();
    for (sw, title, lines) in [
        (
            Sw::retries(1),
            "Wrong PIV PIN",
            &["Check remaining tries"][..],
        ),
        (
            Sw::PIN_BLOCKED,
            "PIV PIN blocked",
            &["Use your PUK in", "Security / PIV PIN"],
        ),
        (
            Sw::MEMORY_FAILURE,
            "PIV change failed",
            &["Check the slot and PIN"],
        ),
    ] {
        let mut ui = env.ui(taps(&[nowhere()]));
        env.local(&mut ui).piv_result(Err(sw));
        let mut expected = env.ui(Pad::idle());
        rsk_ui::render_key_note(&mut expected.frame(), title, lines).unwrap();
        assert_eq!(ui.panel.raster_hash(), expected.panel.raster_hash());
        assert_eq!(ui.hooks.card_changed, 1);
    }
}

#[test]
fn a_failed_rsa_search_stops_before_writing_a_slot() {
    let env = protected();
    let mut points = vec![algo(4), algo(0), row(0), row(1)];
    points.extend(pin_entry(&DEFAULT_PIN[..PIN_MIN_LEN]));
    let mut ui = env.ui(Pad::taps_then_hold(&points, center(rsk_ui::DEL_HOLD_RECT)));
    env.local(&mut ui).manage_piv(SLOT_SIGNATURE);
    assert_eq!(ui.hooks.rsa_requests, [2048]);
    assert_eq!(ui.hooks.card_changed, 0);
    assert!(!info::read_slot(&mut env.fs.borrow_mut(), SLOT_SIGNATURE).present);
}

#[test]
fn certificate_and_key_actions_keep_their_own_bytes_and_deletion_targets() {
    let env = protected();
    let slot = SLOT_SIGNATURE;
    panel::apply(
        &dev(),
        &mut env.fs.borrow_mut(),
        &mut *env.rng.borrow_mut(),
        slot,
        &DEFAULT_PIN,
        Action::Generate {
            algo: ALGO_ED25519,
            pin: PINPOLICY_ALWAYS,
            touch: TOUCHPOLICY_ALWAYS,
            replace: false,
            rsa: None,
        },
    )
    .unwrap();
    let mut public = [0; rsk_piv::MAX_OBJECT];
    let len = panel::public_key(&dev(), &mut env.fs.borrow_mut(), slot, &mut public).unwrap();
    let mut ui = env.ui(taps(&[row(0), algo(2), row(0), row(2)]));
    let state = info::read_slot(&mut env.fs.borrow_mut(), slot);
    assert!(matches!(
        env.local(&mut ui).piv_edit(slot, state),
        Some(Edit::Key { replace: true, .. })
    ));
    for cert in [false, true] {
        if cert {
            env.fs
                .borrow_mut()
                .put(cert_fid_for_slot(slot).unwrap(), &[0x70, 2, 0x30, 0])
                .unwrap();
        }
        let state = info::read_slot(&mut env.fs.borrow_mut(), slot);
        let mut ui = env.ui(taps(&[row(1)]));
        let edit = env.local(&mut ui).piv_edit(slot, state);
        assert!(matches!(
            (cert, edit),
            (true, Some(Edit::RemoveCertificate)) | (false, Some(Edit::RemoveKey))
        ));
        for action in 0..3 {
            let mut ui = env.ui(taps(&[row(if cert { 0 } else { 2 }), row(action), back()]));
            assert!(env.local(&mut ui).piv_edit(slot, state).is_none());
            assert!(ui.touch.0.is_empty());
            let mut expected = env.ui(taps(&[back()]));
            let (body, title, label, format) = if cert {
                (
                    &[0x30, 0][..],
                    "Certificate",
                    "Cert SHA-256",
                    public_qr::Format::X509,
                )
            } else {
                (
                    &public[..len],
                    "Public key",
                    "SPKI SHA-256",
                    public_qr::Format::PublicKey,
                )
            };
            let mut local = env.local(&mut expected);
            match action {
                0 => local.key_bytes(label, &rsk_crypto::sha256(body)),
                1 => local.key_bytes(title, body),
                _ => local.public_qr(format, body),
            }
            assert_eq!(ui.panel.raster_hash(), expected.panel.raster_hash());
        }
    }
}
