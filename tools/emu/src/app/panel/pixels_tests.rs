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

#[test]
fn approval_progress_preserves_the_request_until_release_or_a_different_prompt() {
    let mut panel = Panel::default();
    let mut prompt = serde_json::Value::Null;
    for (n, progress) in [0, 0, 120, 310, 540, 790, 0].into_iter().enumerate() {
        let screen = identify(|p| {
            let view = rsk_ui::ConfirmPrompt::new("Sign in?", b"example.org", &[]);
            rsk_ui::render(p, &rsk_ui::Screen::Confirm(view)).unwrap();
            rsk_ui::render_hold_fill(
                p,
                rsk_ui::ALLOW_RECT,
                "Hold to approve",
                0,
                progress,
                800,
                APPROVE,
            )
            .unwrap();
        });
        panel.sample(Some(screen), n as u64 * 2, "s", 1).unwrap();
        if n == 1 {
            prompt = panel.prompt["request"].clone();
            assert!(prompt.is_string());
        }
        assert_eq!(panel.prompt["request"], prompt);
    }
    let different = identify(|p| {
        let view = rsk_ui::ConfirmPrompt::new("Sign in?", b"other.example", &[]);
        rsk_ui::render(p, &rsk_ui::Screen::Confirm(view)).unwrap();
    });
    panel.sample(Some(different), 20, "s", 1).unwrap();
    assert!(panel.prompt.is_null());
}

#[test]
fn historical_tabs_require_a_complete_match_and_exclude_personal_data() {
    for theme in [Theme::Dark, Theme::Light] {
        reference_frames(theme);
    }
}

fn reference_frames(theme: Theme) {
    use super::super::{Tab, View};
    for tab in [Tab::Home, Tab::Apps, Tab::Passkeys, Tab::Settings] {
        let mut pixels = View::Tab(tab).pixels(theme).to_vec();
        assert_eq!(Tab::identify(&pixels, theme), Some(tab));
        pixels[0] ^= 1;
        assert!(Tab::identify(&pixels, theme).is_none());
    }
    for (view, purpose) in [
        (View::Onboard, "onboarding"),
        (View::Save, "save"),
        (View::Hold, "hold"),
        (View::Allow, "allow"),
    ] {
        assert_eq!(
            Frame::from(view.pixels(theme)).describe().unwrap().purpose,
            purpose
        );
        assert!(Tab::identify(view.pixels(theme), theme).is_none());
    }
}
