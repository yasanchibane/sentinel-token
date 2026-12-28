// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use crate::tests::{Env, Pad, center, nowhere};
use std::collections::VecDeque;

pub(super) fn row(index: u16) -> rsk_ui::Point {
    center(rsk_ui::row_rect(rsk_ui::PK_LIST_TOP, index))
}

pub(super) fn back() -> rsk_ui::Point {
    center(rsk_ui::TITLE_BACK_RECT)
}

/// Already debounced taps. An unexpected extra dialog must fail immediately.
pub(super) struct Taps(pub VecDeque<rsk_ui::Point>);

pub(super) fn taps(points: &[rsk_ui::Point]) -> Taps {
    Taps(points.iter().copied().collect())
}

impl TouchPad for Taps {
    fn read(&mut self) -> Option<rsk_ui::Point> {
        Some(self.0.pop_front().expect("unexpected touch request"))
    }

    fn wait_release_until(&mut self, _: Instant) {}
}

#[test]
fn public_bytes_are_paged_in_order_and_back_stops_the_export() {
    let env = Env::new();
    let data: [u8; 181] = core::array::from_fn(|i| i as u8);
    let mut reference = env.ui(Pad::idle());
    let pages: Vec<_> = data
        .chunks(90)
        .enumerate()
        .map(|(i, part)| {
            rsk_ui::render_key_bytes(&mut reference.frame(), "DER", part, i as u16 + 1, 3).unwrap();
            reference.panel.raster_hash()
        })
        .collect();
    for count in 1..=3 {
        let mut points = vec![nowhere(); count];
        points[count - 1] = back();
        let mut ui = env.ui(taps(&points));
        env.local(&mut ui).key_bytes("DER", &data);
        assert_eq!(ui.panel.raster_hash(), pages[count - 1]);
        assert!(ui.touch.0.is_empty());
    }
}

#[test]
fn sleep_and_pending_host_work_preempt_a_page_tap() {
    let env = Env::new();
    for sleep in [true, false] {
        let mut ui = env.ui(taps(&[nowhere()]));
        if sleep {
            ui.hooks.press_wake(1);
        } else {
            ui.hooks.host_pending = true;
        }
        assert!(!env.local(&mut ui).next_key_page());
        assert_eq!(ui.asleep, sleep);
        assert_eq!(ui.touch.0.len(), 1);
    }
}

#[test]
fn the_back_arrow_cancels_both_kinds_of_key_hold() {
    let env = Env::new();
    for erase in [true, false] {
        let mut ui = env.ui(taps(&[back()]));
        assert!(!env.local(&mut ui).key_hold("Key", &["Slot"], erase));
        let mut expected = env.ui(Pad::idle());
        let (button, color) = if erase {
            ("Hold to erase", rsk_ui::theme::DANGER_FILL)
        } else {
            ("Hold to confirm", rsk_ui::theme::ACCENT_FILL)
        };
        rsk_ui::render_key_confirm(&mut expected.frame(), "Key", &["Slot"], button, color).unwrap();
        assert_eq!(ui.panel.raster_hash(), expected.panel.raster_hash());
    }
}

#[test]
fn a_key_notice_has_to_reach_the_panel_before_it_can_be_dismissed() {
    let env = Env::new();
    let mut ui = env.ui(taps(&[nowhere()]));
    env.local(&mut ui).key_note("Public key", &["No data"]);
    let mut reference = env.ui(Pad::idle());
    rsk_ui::render_key_note(&mut reference.frame(), "Public key", &["No data"]).unwrap();
    assert_eq!(ui.panel.raster_hash(), reference.panel.raster_hash());
    assert!(ui.touch.0.is_empty());
}
