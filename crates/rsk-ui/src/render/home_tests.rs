// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Pixel checks for the Home connection hint and activity ring.

use super::*;
use crate::render::tests::Rec;

#[test]
fn no_usb_data_shows_the_plug_and_the_complete_connection_hint() {
    let mut actual = Rec::new();
    home_body(
        &mut actual,
        &HomeView {
            status: StatusKind::NoUsbData,
            pin_set: true,
            passkeys: 7,
        },
    )
    .unwrap();

    let mut expected = Rec::new();
    glyph::draw(
        &mut expected,
        Glyph::Usb,
        Point::new(98, 72),
        44,
        theme::ACCENT,
        BG,
    )
    .unwrap();
    for (line, y, role, color) in [
        ("No USB data", 146, Role::Ready, FG),
        (
            "Connect to a computer or phone",
            181,
            Role::Body,
            theme::TEXT_2,
        ),
        ("with a USB data cable.", 201, Role::Body, theme::TEXT_2),
    ] {
        text(&mut expected, line, EgPoint::new(120, y), role, color).unwrap();
    }
    assert_eq!(actual.px, expected.px);
    assert!(!actual.oob && !expected.oob);
}

#[test]
fn status_arc_start_is_the_top_of_the_ring() {
    assert_eq!(STATUS_ARC_START, -90);
}

#[test]
fn status_ring_frames_match_their_kind_colours() {
    for (kind, mark) in [
        (StatusKind::Touch, theme::WARN),
        (StatusKind::Boot, theme::MUTED),
        (StatusKind::Processing, theme::ACCENT),
    ] {
        let mut actual = Rec::new();
        render_status_arc(&mut actual, kind, STATUS_ARC_START).unwrap();

        let mut expected = Rec::new();
        crate::aa::ring_arc(
            &mut expected,
            EgPoint::new(120, 92),
            50,
            3,
            -90,
            270,
            theme::BORDER_CARD,
            mark,
            BG,
        )
        .unwrap();

        assert_eq!(actual.px, expected.px, "{kind:?}");
        assert!(!actual.oob && !expected.oob, "{kind:?}");
    }
}
