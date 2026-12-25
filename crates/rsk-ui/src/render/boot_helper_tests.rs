// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use crate::render::tests::Rec;

#[test]
fn the_lock_hint_stays_legible_during_the_whole_pulse() {
    for (phase, level) in [15, 13, 11, 9, 8, 9, 11, 13].into_iter().enumerate() {
        let mut actual = Rec::new();
        render_locked_breathe(&mut actual, phase as u8).unwrap();
        let mut expected = Rec::new();
        text(
            &mut expected,
            "Menus locked",
            EgPoint::new(120, 228),
            Role::Body,
            crate::aa::blend_coverage(theme::MUTED, theme::BG, level),
        )
        .unwrap();
        assert_eq!(actual.px, expected.px);
    }
}

#[test]
fn locked_frame_matches_its_geometry() {
    for status in [
        StatusKind::Idle,
        StatusKind::NoUsbData,
        StatusKind::Boot,
        StatusKind::Processing,
        StatusKind::Touch,
    ] {
        let mut actual = Rec::new();
        locked(&mut actual, status).unwrap();
        let mut expected = Rec::new();
        status_bar(&mut expected).unwrap();
        home::status_header(&mut expected, status).unwrap();
        if status == StatusKind::Idle {
            group_card(&mut expected, 130, 2).unwrap();
            row_body(
                &mut expected,
                crate::row_rect(130, 0),
                Glyph::Usb,
                "USB connected",
                None,
                false,
                false,
            )
            .unwrap();
            row_body(
                &mut expected,
                crate::row_rect(130, 1),
                Glyph::Key,
                "Ready for sign-in",
                None,
                false,
                false,
            )
            .unwrap();
        }
        render_locked_breathe(&mut expected, 0).unwrap();
        outline_button(
            &mut expected,
            Rect::new(14, 248, 212, 56),
            "Unlock menus",
            theme::ACCENT,
        )
        .unwrap();
        assert_eq!(actual.px, expected.px);
        assert!(!actual.oob);
    }
}

/// A full ramp cycle wraps: phase 8 is the brightest shade again, so the hint reads
/// `BREATHE[0]`, not `BREATHE[1]`. Pinned at the wrap so `%` and `/` cannot agree.
#[test]
fn locked_breathe_wraps_at_a_full_phase_cycle() {
    let mut actual = Rec::new();
    render_locked_breathe(&mut actual, 8).unwrap();

    let mut expected = Rec::new();
    text(
        &mut expected,
        "Menus locked",
        EgPoint::new(120, 228),
        Role::Body,
        theme::MUTED,
    )
    .unwrap();

    assert_eq!(actual.px, expected.px);
    assert!(!actual.oob && !expected.oob);
}

#[test]
fn onboard_frame_matches_its_geometry() {
    let mut actual = Rec::new();
    onboard(&mut actual).unwrap();

    let mut expected = Rec::new();
    crate::aa::filled_circle(
        &mut expected,
        EgPoint::new(88, 36),
        64,
        theme::SURFACE,
        theme::BG,
    )
    .unwrap();
    glyph::draw(
        &mut expected,
        Glyph::Lock,
        Point::new(104, 52),
        32,
        theme::ACCENT,
        theme::SURFACE,
    )
    .unwrap();
    text(
        &mut expected,
        "Protect device menus?",
        EgPoint::new(120, 120),
        Role::Heading,
        FG,
    )
    .unwrap();
    text(
        &mut expected,
        "Use a separate device PIN.",
        EgPoint::new(120, 146),
        Role::Body,
        MUTED,
    )
    .unwrap();
    text(
        &mut expected,
        "You can still sign in while locked.",
        EgPoint::new(120, 164),
        Role::Body,
        MUTED,
    )
    .unwrap();
    button(
        &mut expected,
        ONBOARD_SET_RECT,
        "Set device PIN",
        theme::ACCENT_FILL,
    )
    .unwrap();
    crate::aa::rounded_rect(
        &mut expected,
        ONBOARD_SKIP_RECT,
        BTN_RADIUS,
        None,
        Some((MUTED, 2)),
        BG,
    )
    .unwrap();
    text(
        &mut expected,
        "Continue without PIN",
        center(ONBOARD_SKIP_RECT),
        Role::Body,
        MUTED,
    )
    .unwrap();

    assert_eq!(actual.px, expected.px);
    assert!(!actual.oob && !expected.oob);
}

#[test]
fn splash_frame_matches_its_geometry() {
    let mut actual = Rec::new();
    splash(&mut actual).unwrap();

    let mut expected = Rec::new();
    logo::draw(&mut expected, EgPoint::new(84, 84)).unwrap();
    text(
        &mut expected,
        "RS-Key",
        EgPoint::new(120, 184),
        Role::Ready,
        FG,
    )
    .unwrap();
    text(
        &mut expected,
        "trusted display",
        EgPoint::new(120, 216),
        Role::Body,
        MUTED,
    )
    .unwrap();

    assert_eq!(actual.px, expected.px);
    assert!(!actual.oob && !expected.oob);
}
