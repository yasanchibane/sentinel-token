// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn display_contact_waits_for_release_without_freezing_the_workspace() {
    let mut device = Device::new("one".into());
    device.status = json!({"process":true,"actions":["press","frame","stop"],"touch_pending":true});
    assert!(!device.can("press"));
    assert!(device.can("frame") && device.can("stop"));
    device.status["touch_pending"] = json!(false);
    assert!(device.can("press"));
}

#[test]
fn export_is_distinct_from_a_local_or_external_attachment() {
    for (s, state) in [
        (
            json!({"host":false,"listening":true,"usb":false}),
            State::Export,
        ),
        (
            json!({"host":false,"listening":true,"usb":true}),
            State::External,
        ),
        (
            json!({"host":true,"listening":true,"usb":false}),
            State::Disconnected,
        ),
        (json!({"ready":true,"waiting":true}), State::Waiting),
        (
            json!({"ready":true,"waiting":true,"process":false}),
            State::Stopped,
        ),
        (json!({}), State::Starting),
    ] {
        assert!(State::from_status(&s) == state);
    }
}

#[test]
fn input_carries_the_exact_owner_attachment_and_prompt() {
    let s = json!({"session":"a","attachment":7,"request":"q"});
    for action in ["press", "deny", "touch"] {
        assert_eq!(
            command(&s, json!({"action":action})),
            json!({"action":action,"session":"a","attachment":7,"request":"q"})
        );
    }
    assert!(
        command(&s, json!({"action":"disconnect"}))
            .get("request")
            .is_none()
    );
}

#[test]
fn switching_keys_keeps_independent_tabs_and_replacing_an_owner_resets_input() {
    let mut desk = Desktop::default();
    let first = PathBuf::from("a.sock");
    desk.select(first.clone());
    let key = desk.devices.get_mut(&first).unwrap();
    key.status = json!({"session":"old"});
    key.contact = Some(session::Contact::new().0);
    key.tab = Tab::Events;
    desk.select("b.sock".into());
    assert!(desk.devices[&PathBuf::from("b.sock")].tab == Tab::Workspace);
    desk.select(first.clone());
    let key = desk.devices.get_mut(&first).unwrap();
    assert!(key.tab == Tab::Events);
    let status = json!({"session":"new","attachment":0});
    key.accept(
        &egui::Context::default(),
        Sample {
            status,
            prompt: Value::Null,
            rows: vec![],
            frame: None,
            error: None,
        },
    )
    .unwrap();
    assert!(key.contact.is_none());
}

#[test]
fn rgb565_has_no_channel_swap_or_lost_low_bits() {
    let mut raw = vec![0; panel::SIZE];
    raw[..8].copy_from_slice(&[0xf8, 0, 0x07, 0xe0, 0, 0x1f, 0xff, 0xff]);
    let frame = lcd::image(&raw);
    assert_eq!(frame.size, [240, 320]);
    assert_eq!(
        &frame.pixels[..4],
        &[
            egui::Color32::RED,
            egui::Color32::GREEN,
            egui::Color32::BLUE,
            egui::Color32::WHITE
        ]
    );
}

#[test]
fn failed_worker_still_has_a_restart_action_and_is_not_starting() {
    let mut device = Device::new("recover".into());
    device.status = json!({"process":true,"fault":true,"actions":["power-cycle","stop"]});
    assert!(matches!(device.state(), State::Unavailable));
    assert!(device.can("power-cycle"));
    assert!(!device.can("press"));
}

#[test]
fn a_new_breakpoint_opens_events_once_and_binds_takeover_to_the_observed_controller() {
    let mut device = Device::new("one".into());
    let ctx = egui::Context::default();
    let sample = || Sample {
        status: json!({"process":true,"session":"s","attachment":2,"paused":true,"pause_id":42,
            "controller":"python","control_epoch":3,"actions":["button","take-control","resume"]}),
        prompt: Value::Null,
        rows: vec![],
        frame: None,
        error: None,
    };
    device.accept(&ctx, sample()).unwrap();
    assert!(device.tab == Tab::Events);
    assert!(!device.can("button") && device.can("take-control") && device.can("resume"));
    assert_eq!(
        command(&device.status, json!({"action":"take-control"}))["control_epoch"],
        3
    );
    assert_eq!(
        command(&device.status, json!({"action":"resume"}))["pause_id"],
        42
    );
    device.tab = Tab::Workspace;
    device.accept(&ctx, sample()).unwrap();
    assert!(device.tab == Tab::Workspace);
}

#[test]
fn held_input_is_bound_to_the_observed_owner_request_and_attachment() {
    let ctx = egui::Context::default();
    for (field, value) in [
        ("session", json!("b")),
        ("request", json!("a/8")),
        ("attachment", json!(2)),
        ("controller", json!("sdk")),
        ("control_epoch", json!(3)),
        ("pause_id", json!(42)),
        ("bootloader", json!(true)),
    ] {
        let mut device = Device::new("one".into());
        device.status = json!({"session":"a","request":"a/7","attachment":1,"control_epoch":2});
        device.contact = Some(session::Contact::new().0);
        let mut status = device.status.clone();
        status[field] = value;
        device
            .accept(
                &ctx,
                Sample {
                    status,
                    prompt: Value::Null,
                    rows: vec![],
                    frame: None,
                    error: None,
                },
            )
            .unwrap();
        assert!(device.contact.is_none(), "{field} changed during press");
    }
}

#[test]
fn a_pause_without_a_lease_allows_the_manual_handoff() {
    let mut device = Device::new("one".into());
    device.status = json!({"process":true,"paused":true,"actions":["button","touch","resume"]});
    assert!(device.can("resume") && device.can("button") && device.can("touch"));
    device.status["controller"] = json!("sdk");
    assert!(device.can("resume") && !device.can("button") && !device.can("touch"));
}

#[test]
fn preview_polls_only_after_touch_and_stops_at_the_first_frame_or_error() {
    let mut replies = [None, Some(("new".to_owned(), vec![1])), None].into_iter();
    let mut read = || Ok(replies.next().unwrap());
    assert!(preview_after_touch(false, &mut read).unwrap().is_none());
    let mut count = 0;
    let frame = preview_after_touch(true, || {
        count += 1;
        if count == 1 { Ok(None) } else { read() }
    })
    .unwrap()
    .unwrap();
    assert_eq!(frame.0, "new");
    assert_eq!(count, 2);
    let mut errors = 0;
    assert!(
        preview_after_touch(true, || {
            errors += 1;
            bail!("expired")
        })
        .is_err()
    );
    assert_eq!(errors, 1);
}

#[test]
fn polling_does_not_spin_for_the_last_frame_before_a_deadline() {
    let ctx = egui::Context::default();
    let mut device = Device::new("one".into());
    let run = |device: &mut Device| {
        let input = egui::RawInput {
            predicted_dt: 0.25,
            ..Default::default()
        };
        ctx.run(input, |ctx| {
            device.next = Instant::now() + Duration::from_millis(100);
            device.update(ctx, true);
        })
        .viewport_output[&egui::ViewportId::ROOT]
            .repaint_delay
    };
    for _ in 0..4 {
        run(&mut device);
    }
    let delay = run(&mut device);
    assert!(
        !delay.is_zero() && delay <= Duration::from_millis(100),
        "scheduled {delay:?}"
    );
}

#[test]
fn unchanged_lcd_survives_prompt_recognition_without_reusing_a_contact() {
    let ctx = egui::Context::default();
    let mut device = Device::new("one".into());
    let mut status =
        json!({"process":true,"session":"s","attachment":1,"actions":["frame","press"]});
    let sample = |status, frame| Sample {
        status,
        frame,
        rows: vec![],
        prompt: Value::Null,
        error: None,
    };
    device
        .accept(
            &ctx,
            sample(status.clone(), Some(("one".into(), vec![0; panel::SIZE]))),
        )
        .unwrap();
    let first = device.screen.as_ref().unwrap().id();
    device.contact = Some(Contact::new().0);
    status["request"] = json!("s/1");
    device.accept(&ctx, sample(status.clone(), None)).unwrap();
    assert!(device.contact.is_none());
    assert_eq!(
        device.screen.as_ref().map(egui::TextureHandle::id),
        Some(first)
    );
    status["attachment"] = json!(2);
    device.accept(&ctx, sample(status, None)).unwrap();
    assert!(device.screen.is_none());
}
