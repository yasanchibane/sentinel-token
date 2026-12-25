// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Boot-time screens: splash, the locked screen (with its breathe hint), and onboarding.

use super::*;

#[path = "boot_logo.rs"]
mod logo;

/// Keep the same USB guidance as Home without accepting any private Home data.
pub(super) fn locked<D: DrawTarget<Color = Rgb565>>(
    t: &mut D,
    status: StatusKind,
) -> Result<(), D::Error> {
    status_bar(t)?;
    home::status_header(t, status)?;
    if status == StatusKind::Idle {
        let top = home::HOME_CARD_TOP;
        group_card(t, top, 2)?;
        row_body(
            t,
            crate::row_rect(top, 0),
            Glyph::Usb,
            "USB connected",
            None,
            false,
            false,
        )?;
        row_body(
            t,
            crate::row_rect(top, 1),
            Glyph::Key,
            "Ready for sign-in",
            None,
            false,
            false,
        )?;
    }
    render_locked_breathe(t, 0)?;
    outline_button(t, crate::UNLOCK_RECT, "Unlock menus", theme::ACCENT)
}

const LOCKED_HINT_Y: i32 = 228;

/// The hint pulses from full opacity to half and back over the panel surface.
const BREATHE: [u8; 8] = [15, 13, 11, 9, 8, 9, 11, 13];

/// Repaint just the locked screen's "Menus locked" hint at breathe `phase`
/// (`0..BREATHE_PHASES`). The firmware steps `phase` on a timer to pulse the hint without
/// touching the rest of the locked frame.
pub fn render_locked_breathe<D: DrawTarget<Color = Rgb565>>(
    t: &mut D,
    phase: u8,
) -> Result<(), D::Error> {
    let level = BREATHE[usize::from(phase) % BREATHE.len()];
    let color = crate::aa::blend_coverage(theme::color(MUTED), theme::color(BG), level);
    text(
        t,
        "Menus locked",
        EgPoint::new(MIDX, LOCKED_HINT_Y),
        Role::Body,
        color,
    )
}

/// The first-run onboarding prompt on a fresh, PIN-less device: a lock mark, a short
/// heading, two explanatory lines, then a primary **Set a PIN** (filled, in
/// [`ONBOARD_SET_RECT`]) above a low-emphasis **Continue without PIN** (outlined, in
/// [`ONBOARD_SKIP_RECT`]). Each caption is painted inside the exact rect
/// [`crate::hit_onboard`] maps a tap to, so paint and hit-test can't disagree. The
/// secondary label uses the [`Role::Body`] font so the long "Continue without PIN"
/// fits the button without scrolling.
pub(super) fn onboard<D: DrawTarget<Color = Rgb565>>(t: &mut D) -> Result<(), D::Error> {
    const DIA: u32 = 64;
    let cx = MIDX;
    let circle_top = 36;
    let disc = match theme::Theme::current() {
        theme::Theme::Dark => theme::SURFACE,
        theme::Theme::Light => theme::TINT_BLUE,
    };
    crate::aa::filled_circle(
        t,
        EgPoint::new(cx - DIA as i32 / 2, circle_top),
        DIA,
        disc,
        theme::BG,
    )?;
    let cyc = circle_top + DIA as i32 / 2;
    glyph::draw(
        t,
        Glyph::Lock,
        Point::new((cx - 16) as u16, (cyc - 16) as u16),
        32,
        theme::ACCENT,
        disc,
    )?;
    text(
        t,
        "Protect device menus?",
        EgPoint::new(cx, 120),
        Role::Heading,
        FG,
    )?;
    text(
        t,
        "Use a separate device PIN.",
        EgPoint::new(cx, 146),
        Role::Body,
        MUTED,
    )?;
    // Keep the last body line clear of the Set button below it (its centre + the Body
    // font's descent must stay above ONBOARD_SET_RECT.y — guarded by a render test).
    text(
        t,
        "You can still sign in while locked.",
        EgPoint::new(cx, 164),
        Role::Body,
        MUTED,
    )?;
    button(t, ONBOARD_SET_RECT, "Set device PIN", theme::ACCENT_FILL)?;
    // Low-emphasis outline; the Body font keeps the long caption inside the button.
    crate::aa::rounded_rect(t, ONBOARD_SKIP_RECT, BTN_RADIUS, None, Some((MUTED, 2)), BG)?;
    text(
        t,
        "Continue without PIN",
        center(ONBOARD_SKIP_RECT),
        Role::Body,
        MUTED,
    )
}

pub(super) fn splash<D: DrawTarget<Color = Rgb565>>(t: &mut D) -> Result<(), D::Error> {
    logo::draw(t, EgPoint::new(MIDX - logo::SIDE as i32 / 2, 84))?;
    text(t, "RS-Key", EgPoint::new(MIDX, 184), Role::Ready, FG)?;
    text(
        t,
        "trusted display",
        EgPoint::new(MIDX, 216),
        Role::Body,
        MUTED,
    )
}

#[cfg(test)]
#[path = "boot_helper_tests.rs"]
mod helper_tests;
