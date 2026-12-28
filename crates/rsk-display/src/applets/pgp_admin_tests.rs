// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use crate::applets::admin_tests::{back, row, taps};
use crate::tests::{Env, PIN, Pad, center, dev, nowhere, pin_entry};

#[test]
fn creation_dates_use_valid_utc_midnights_that_fit_the_card() {
    for (date, seconds) in [
        (b"19700102", 86_400),
        (b"20000229", 951_782_400),
        (b"20240229", 1_709_164_800),
        (b"21060207", 4_294_944_000),
    ] {
        assert_eq!(timestamp(date), Some(seconds));
    }
    for date in [
        b"".as_slice(),
        b"2024021",
        b"202402290",
        b"2024022A",
        b"19691231",
        b"19700101",
        b"21060208",
        b"21070201",
        b"20240001",
        b"20241301",
        b"20240100",
        b"20240431",
        b"21000229",
    ] {
        assert_eq!(timestamp(date), None, "{date:?}");
    }
}

#[test]
fn role_and_reference_prompts_match_the_card() {
    for (which, min, label) in [
        (Reference::User, 6, "OpenPGP user PIN"),
        (Reference::Admin, 8, "OpenPGP admin PIN"),
        (Reference::Reset, 8, "Reset code"),
    ] {
        assert_eq!((which.minimum(), which.title()), (min, label));
    }
    for (role, label) in [
        (Role::Sign, "Signature"),
        (Role::Decrypt, "Encryption"),
        (Role::Authenticate, "Authentication"),
    ] {
        assert_eq!(name(role), label);
    }
    let env = Env::new();
    for (index, label) in [
        (0, "Touch required"),
        (1, "Touch off"),
        (2, "Permanent until reset"),
    ] {
        let mut ui = env.ui(taps(&[row(index)]));
        assert_eq!(env.local(&mut ui).pgp_touch().map(policy), Some(label));
    }
}

#[test]
fn pin_errors_do_not_mask_card_or_storage_errors() {
    let env = Env::new();
    for (sw, title, lines) in [
        (
            Sw::retries(2),
            "Check PIN or code",
            &["Check remaining tries"][..],
        ),
        (
            Sw::SECURITY_STATUS_NOT_SATISFIED,
            "Check PIN or code",
            &["Check remaining tries"],
        ),
        (
            Sw::WRONG_LENGTH,
            "Size not supported",
            &["Check code length or", "certificate size"],
        ),
        (
            Sw::MEMORY_FAILURE,
            "Check card state",
            &["Review each slot before", "trying again"],
        ),
    ] {
        let mut ui = env.ui(taps(&[nowhere()]));
        assert!(!env.local(&mut ui).pgp_result(Err(sw)));
        assert_eq!(ui.hooks.card_changed, 1);
        let mut expected = env.ui(Pad::idle());
        rsk_ui::render_key_note(&mut expected.frame(), title, lines).unwrap();
        assert_eq!(ui.panel.raster_hash(), expected.panel.raster_hash());
    }
}

#[test]
fn dismissed_setup_never_asks_for_a_card_pin_or_prepares_the_card() {
    let env = Env::new();
    env.set_device_pin(PIN);
    for action in 0..3 {
        let cancel = center(rsk_ui::PIN_CANCEL_RECT);
        let mut ui = env.ui(taps(&[cancel]));
        let mut local = env.local(&mut ui);
        match action {
            0 => assert!(!local.pgp_prepare()),
            1 => assert_eq!(local.pgp_certificate(), None),
            _ => local.pgp_change(Action::DeleteCertificate, "Erase?", &[], true),
        }
        assert!(ui.touch.0.is_empty());
        assert_eq!(ui.hooks.card_changed, 0);
        assert!(!env.fs.borrow_mut().has_data(EF_PW3));
    }
}

#[test]
fn each_recovery_row_requests_the_right_code_before_any_write() {
    use Reference::{Admin, Reset, User};
    let env = Env::new();
    let cancel = center(rsk_ui::PIN_CANCEL_RECT);
    for (index, current, next) in [
        (0, User, Some(User)),
        (1, Admin, Some(Admin)),
        (2, Admin, Some(Reset)),
        (3, Admin, None),
        (4, Admin, Some(User)),
        (5, Reset, Some(User)),
    ] {
        let mut points = vec![row(index)];
        let digits = if index == 0 { PW1_DEFAULT } else { PW3_DEFAULT };
        points.extend(pin_entry(digits));
        points.push(if next.is_some() { cancel } else { back() });
        let mut ui = env.ui(taps(&points));
        env.local(&mut ui).pgp_pins();
        assert!(ui.touch.0.is_empty(), "row {index}");
        assert_eq!(ui.hooks.card_changed, 0);

        let mut expected = env.ui(taps(&[cancel, cancel]));
        assert!(env.local(&mut expected).pgp_code(current).is_none());
        assert!(
            ui.panel
                .frame_hashes
                .contains(&expected.panel.raster_hash()),
            "current code, row {index}"
        );
        if let Some(new) = next {
            assert!(env.local(&mut expected).pgp_new(new).is_none());
            assert_eq!(
                ui.panel.raster_hash(),
                expected.panel.raster_hash(),
                "new code, row {index}"
            );
        }
    }
}

#[test]
fn recovery_rows_require_the_right_reference_and_commit_only_the_confirmed_value() {
    let env = Env::new();
    let user = b"135791";
    let admin = b"13579113";
    let code = b"02468024";
    let edit = |index, old: &[u8], new: &[u8]| {
        let mut points = vec![row(1), row(index)];
        for digits in [old, new, new] {
            points.extend(pin_entry(digits));
        }
        let mut ui = env.ui(taps(&points));
        env.local(&mut ui).pgp_setup();
        assert!(ui.touch.0.is_empty(), "row {index}");
        assert_eq!(ui.hooks.card_changed, 1);
    };
    let apply = |old: &[u8], action| {
        panel::apply(
            &dev(),
            &mut env.fs.borrow_mut(),
            &mut *env.rng.borrow_mut(),
            old,
            action,
        )
    };
    edit(0, PW1_DEFAULT, user);
    apply(user, Action::ChangeUser(PW1_DEFAULT)).unwrap();
    edit(1, PW3_DEFAULT, admin);
    apply(admin, Action::ChangeAdmin(PW3_DEFAULT)).unwrap();
    edit(2, PW3_DEFAULT, code);
    assert!(env.fs.borrow_mut().has_data(EF_RC));
    edit(5, code, user);
    apply(user, Action::ChangeUser(PW1_DEFAULT)).unwrap();
    edit(4, PW3_DEFAULT, user);
    apply(user, Action::ChangeUser(PW1_DEFAULT)).unwrap();
}

#[test]
fn wrong_second_entry_and_cancelled_reset_leave_no_new_code() {
    let env = Env::new();
    let mut points = pin_entry(PW1_DEFAULT);
    points.extend(pin_entry(b"246802"));
    points.push(nowhere());
    let mut ui = env.ui(taps(&points));
    assert!(env.local(&mut ui).pgp_new(Reference::User).is_none());
    assert!(ui.touch.0.is_empty());
    let mut points = vec![row(3)];
    points.extend(pin_entry(PW3_DEFAULT));
    points.push(back());
    let mut ui = env.ui(taps(&points));
    env.local(&mut ui).pgp_pins();
    assert_eq!(ui.hooks.card_changed, 0);
    assert!(ui.touch.0.is_empty());
}

#[test]
fn card_setup_and_slot_commands_open_the_requested_views() {
    let env = Env::new();
    env.fs.borrow_mut().put(EF_CH_1, &[1, 2, 3]).unwrap();
    for mode in [0, 1] {
        let mut ui = env.ui(taps(&[row(3), row(mode), back()]));
        env.local(&mut ui).pgp_setup();
        assert!(ui.touch.0.is_empty());
        let mut expected = env.ui(taps(&[back()]));
        let mut local = env.local(&mut expected);
        if mode == 0 {
            local.public_qr(public_qr::Format::OpenPgp, &[1, 2, 3]);
        } else {
            local.key_bytes("Certificate 7F21", &[1, 2, 3]);
        }
        assert_eq!(ui.panel.raster_hash(), expected.panel.raster_hash());
    }
    for choice in [0, 2] {
        let mut ui = env.ui(taps(&[row(choice), back()]));
        env.local(&mut ui).pgp_setup();
        assert!(ui.touch.0.is_empty());
    }
    for points in [
        &[row(0), nowhere()][..],
        &[row(1), back()],
        &[row(2), center(rsk_ui::PIN_CANCEL_RECT)],
    ] {
        let mut ui = env.ui(taps(points));
        env.local(&mut ui).pgp_slot(Role::Sign, true);
        assert!(ui.touch.0.is_empty());
        assert_eq!(ui.hooks.card_changed, 0);
    }
    let mut ui = env.ui(taps(&[row(4), center(rsk_ui::PIN_CANCEL_RECT)]));
    env.local(&mut ui).pgp_setup();
    assert!(ui.touch.0.is_empty());
    assert!(env.fs.borrow_mut().has_data(EF_CH_1));
}

fn label() -> [rsk_ui::Point; 2] {
    [
        center(rsk_ui::t9_key_rect(0, 0)),
        center(rsk_ui::t9_key_rect(3, 2)),
    ]
}

#[test]
fn the_public_field_name_and_value_are_confirmed_before_applying() {
    let env = Env::new();
    for (index, title) in [
        (0, "Set public name?"),
        (1, "Set public login?"),
        (2, "Set language?"),
    ] {
        let mut points = vec![row(5), row(index)];
        points.extend(label());
        points.extend(pin_entry(PW3_DEFAULT));
        points.push(back());
        let mut ui = env.ui(taps(&points));
        env.local(&mut ui).pgp_setup();
        let mut expected = env.ui(Pad::idle());
        rsk_ui::render_key_confirm(
            &mut expected.frame(),
            title,
            &["1", "Visible to USB clients"],
            "Hold to confirm",
            rsk_ui::theme::ACCENT_FILL,
        )
        .unwrap();
        assert_eq!(ui.panel.raster_hash(), expected.panel.raster_hash());
        assert_eq!(ui.hooks.card_changed, 0);
    }
}

#[test]
fn certificate_cancellation_and_each_binding_follow_the_owner_decision() {
    let env = Env::new();
    let mut points = label().to_vec();
    points.extend(pin_entry(PW3_DEFAULT));
    points.extend(pin_entry(PW1_DEFAULT));
    points.push(back());
    let mut ui = env.ui(taps(&points));
    assert_eq!(env.local(&mut ui).pgp_certificate(), None);
    assert!(ui.touch.0.is_empty());
    assert_eq!(ui.hooks.card_changed, 0);
    assert!(!env.fs.borrow_mut().has_data(EF_CH_1));
    let mut answers = [true, false].into_iter();
    let mut presence = Bindings(|| answers.next().unwrap());
    assert!(matches!(
        presence.request(Confirm::new("Bind", &[], &[])),
        Presence::Confirmed
    ));
    assert!(matches!(
        presence.request(Confirm::new("Bind", &[], &[])),
        Presence::Declined
    ));
    assert_eq!(answers.len(), 0);
}

#[test]
fn after_generating_three_keys_only_the_first_row_opens_certificate_setup() {
    let mut points = vec![row(0), row(0)];
    points.extend(pin_entry(b"20240229"));
    points.extend(pin_entry(PW3_DEFAULT));
    for (choice, result) in [(0, None), (1, Some(()))] {
        let env = Env::new();
        let pad = Pad::taps_then_hold(&points, center(rsk_ui::DEL_HOLD_RECT))
            .then_taps(&[row(choice), back()]);
        let mut ui = env.ui(pad);
        assert_eq!(env.local(&mut ui).pgp_generate(None), result);
        assert_eq!(ui.hooks.card_changed, 1);
        let mut fs = env.fs.borrow_mut();
        assert!(fs.has_key(EF_PK_SIG) && fs.has_key(EF_PK_DEC) && fs.has_key(EF_PK_AUT));
        assert!(!fs.has_data(EF_CH_1));
    }
}

#[test]
fn each_algorithm_reaches_confirmation_before_generating_any_key() {
    let env = Env::new();
    for (index, label) in [
        "Ed25519", "P-256", "P-384", "RSA 2048", "RSA 3072", "RSA 4096",
    ]
    .into_iter()
    .enumerate()
    {
        let mut points = vec![row(index.min(3) as u16)];
        if index >= 3 {
            points.push(row((index - 3) as u16));
        }
        points.push(row(0));
        points.extend(pin_entry(b"20240229"));
        points.extend(pin_entry(PW3_DEFAULT));
        points.push(back());
        let mut ui = env.ui(taps(&points));
        assert_eq!(env.local(&mut ui).pgp_generate(Some(Role::Sign)), None);
        assert!(ui.touch.0.is_empty());
        assert!(ui.hooks.rsa_requests.is_empty());
        assert_eq!(ui.hooks.card_changed, 0);
        let mut expected = env.ui(Pad::idle());
        rsk_ui::render_key_confirm(
            &mut expected.frame(),
            "Generate keys?",
            &[
                "Signature",
                label,
                "Touch required",
                "20240229",
                "Keep a public copy",
            ],
            "Hold to confirm",
            rsk_ui::theme::ACCENT_FILL,
        )
        .unwrap();
        assert_eq!(
            ui.panel.raster_hash(),
            expected.panel.raster_hash(),
            "{label}"
        );
    }
}
