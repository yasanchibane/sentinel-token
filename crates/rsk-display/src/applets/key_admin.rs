// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

impl<'a, P, T, H, S, R> Local<'_, 'a, P, T, H, S, R>
where
    P: rsk_ui::scene::FrameTarget,
    T: TouchPad,
    H: Hooks,
    S: rsk_fs::Storage,
    R: rsk_sdk::Rng,
{
    pub(super) fn key_menu(&mut self, title: &str, rows: &[(&str, &str)]) -> Option<u16> {
        rsk_ui::render_key_menu(&mut self.frame(), title, rows).ok()?;
        self.shown = None;
        match self.pick_row(rsk_ui::PK_LIST_TOP, rows.len() as u16) {
            Pick::Row(i) => Some(i),
            Pick::Leave | Pick::Back => None,
        }
    }

    pub(crate) fn key_note(&mut self, title: &str, lines: &[&str]) {
        if rsk_ui::render_key_note(&mut self.frame(), title, lines).is_ok() {
            self.hold_notice();
        }
    }

    pub(super) fn key_hold(&mut self, title: &str, lines: &[&str], destructive: bool) -> bool {
        let (label, fill) = if destructive {
            ("Hold to erase", rsk_ui::theme::DANGER_FILL)
        } else {
            ("Hold to confirm", rsk_ui::theme::ACCENT_FILL)
        };
        if rsk_ui::render_key_confirm(&mut self.frame(), title, lines, label, fill).is_err() {
            return false;
        }
        self.shown = None;
        self.touch
            .wait_release(Instant::now(), Duration::from_millis(MENU_INACTIVITY_MS));
        self.hold_to_confirm(label, fill)
    }

    pub(super) fn key_bytes(&mut self, title: &str, data: &[u8]) {
        const BYTES: usize = 90;
        let pages = data.len().div_ceil(BYTES) as u16;

        for (i, chunk) in data.chunks(BYTES).enumerate() {
            if rsk_ui::render_key_bytes(&mut self.frame(), title, chunk, i as u16 + 1, pages)
                .is_err()
            {
                return;
            }
            if !self.next_key_page() {
                return;
            }
        }
    }

    pub(super) fn next_key_page(&mut self) -> bool {
        self.shown = None;
        let idle = Duration::from_millis(MENU_INACTIVITY_MS);
        let start = Instant::now();
        self.touch.wait_release(start, idle);
        loop {
            if self.sleep_button_pressed()
                || self.hooks.host_request_pending_after(start)
                || start.elapsed() >= idle
            {
                return false;
            }
            if let Some(p) = self.touch.read() {
                return !rsk_ui::hit_title_back(p);
            }
            block_for(Duration::from_millis(TOUCH_POLL_MS));
        }
    }
}
