// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::super::Panel;
use super::*;

fn identify(draw: impl FnOnce(&mut Template)) -> Screen {
    let mut pixels = Template::default();
    draw(&mut pixels);
    let mut frame = Frame(vec![0; 240 * 320]);
    for (p, value) in pixels.0 {
        frame.0[(p.y * 240 + p.x) as usize] = value;
    }
    frame.describe().expect("unrecognized firmware prompt")
}

#[test]
fn panel_inputs_follow_the_firmware_controls() {
    use rsk_ui::{ConfirmPrompt, PinPad, Screen as View, StatusKind};
    for (view, purpose) in [
        (View::Onboard, "onboarding"),
        (View::Locked(StatusKind::Idle), "unlock"),
        (View::Locked(StatusKind::NoUsbData), "unlock"),
        (
            View::Pin(PinPad::with_caption(0, "Device PIN", None)),
            "device",
        ),
        (View::Pin(PinPad::with_caption(0, "FIDO PIN", None)), "fido"),
        (
            View::Confirm(ConfirmPrompt::new("Sign in?", b"example.org", &[])),
            "hold",
        ),
    ] {
        let screen = identify(|p| rsk_ui::render(p, &view).unwrap());
        assert_eq!(screen.purpose, purpose);
    }
    let grant = ConfirmPrompt::new("Allow sign-in?", b"example.org", &[]);
    let screen = identify(|p| rsk_ui::render_permission(p, &grant, &["Sign in"], true).unwrap());
    assert_eq!(screen.purpose, "allow");
    let screen =
        identify(|p| rsk_ui::render_add_passkey(p, &grant.primary, &grant.secondary).unwrap());
    assert_eq!(screen.purpose, "save");
}

fn pin(footer: u8) -> Screen {
    Screen {
        kind: "pin",
        purpose: "fido",
        pad: Some([(1, 1); 10]),
        context: [footer; 32],
    }
}

#[test]
fn a_completed_sample_leaves_time_for_frame_chunks() {
    let mut panel = Panel::default();
    let read_finished = std::time::Instant::now();
    panel.sample(None, 1, "test", 1).unwrap();
    assert!(panel.next.is_some_and(|due| due > read_finished));
    panel.invalidate();
    assert!(panel.next.is_none());
}

#[test]
fn a_partial_pin_frame_never_gets_a_request_id() {
    let mut panel = Panel::default();
    for (footer, reports) in [(0, 3), (1, 5), (1, 5), (1, 6)] {
        panel.sample(Some(pin(footer)), reports, "test", 1).unwrap();
        assert!(panel.prompt.is_null());
    }
    panel.sample(Some(pin(1)), 7, "test", 1).unwrap();
    let ready = panel.prompt.clone();
    assert!(ready["request"].is_string());
    panel.sample(Some(pin(1)), 8, "test", 1).unwrap();
    assert_eq!(panel.prompt, ready);
    panel.sample(Some(pin(2)), 9, "test", 1).unwrap();
    assert!(panel.prompt.is_null());
    panel.invalidate();
    panel.sample(Some(pin(2)), 11, "test", 2).unwrap();
    assert!(panel.prompt.is_null());
    panel.sample(None, 12, "test", 2).unwrap();
    panel.sample(Some(pin(2)), 14, "test", 2).unwrap();
    assert!(panel.prompt.is_null());
}

#[test]
fn denial_waits_for_dismissal_before_accepting_an_identical_prompt() {
    let mut panel = Panel::default();
    for reports in [1, 3] {
        panel.sample(Some(pin(1)), reports, "test", 1).unwrap();
    }
    let first = panel.prompt["request"].clone();
    assert!(first.is_string());
    let mut observed = false;
    panel
        .consume("deny", |previous| {
            assert!(*previous == pin(1));
            observed = true;
            Ok(())
        })
        .unwrap();
    assert!(observed && panel.prompt.is_null());
    panel.sample(Some(pin(1)), 7, "test", 1).unwrap();
    assert!(panel.prompt.is_null());
    panel.sample(Some(pin(1)), 9, "test", 1).unwrap();
    assert!(panel.prompt["request"].is_string());
    assert_ne!(panel.prompt["request"], first);

    let result = panel.consume("deny", |_| anyhow::bail!("display offline"));
    assert!(result.is_err());
    for reports in [12, 14] {
        panel.sample(Some(pin(1)), reports, "test", 1).unwrap();
        assert!(panel.prompt.is_null());
    }
}
