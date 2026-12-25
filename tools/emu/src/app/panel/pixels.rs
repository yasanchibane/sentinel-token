// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Locate controls using only RGB565 display output. The font renderer is
//! shared with the firmware, so the templates follow its glyph metrics.
use embedded_graphics::{pixelcolor::Rgb565, prelude::*};
use rsk_ui::font::{self, Role};
use rsk_ui::theme::{
    APPROVE, BG, KEY_BG, MUTED, ON_ACTION, SURFACE, TEXT, TINT_BLUE, Theme, color,
};
use sha2::{Digest, Sha256};
use std::convert::Infallible;

#[derive(Default)]
struct Template(Vec<(Point, u16)>);
impl OriginDimensions for Template {
    fn size(&self) -> Size {
        Size::new(240, 320)
    }
}
impl DrawTarget for Template {
    type Color = Rgb565;
    type Error = Infallible;
    fn draw_iter<I: IntoIterator<Item = Pixel<Rgb565>>>(
        &mut self,
        iter: I,
    ) -> Result<(), Self::Error> {
        self.0
            .extend(iter.into_iter().map(|Pixel(p, c)| (p, c.into_storage())));
        Ok(())
    }
}
const CENTER: Point = Point::new(120, 160);
fn template(text: &str, role: Role, fg: Rgb565, bg: Rgb565) -> Template {
    let mut stamp = Template::default();
    let _ = font::centered(&mut stamp, text, CENTER, role, fg, bg);
    stamp.0.retain(|(_, c)| *c != color(bg).into_storage());
    stamp
}
type Pad = [(u32, u32); 10];
#[derive(Clone, PartialEq, Eq)]
pub struct Screen {
    pub kind: &'static str,
    pub purpose: &'static str,
    pub pad: Option<Pad>,
    context: [u8; 32],
}
pub struct Frame(Vec<u16>);
#[cfg(test)]
#[path = "pixels_tests.rs"]
mod tests;

impl Frame {
    pub fn from(data: &[u8]) -> Self {
        Self(
            data.as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_be_bytes(*pair))
                .collect(),
        )
    }
    fn matches(&self, stamp: &Template, shift: Point) -> bool {
        !stamp.0.is_empty()
            && stamp.0.iter().all(|(p, c)| {
                let pos = *p + shift;
                (0..240).contains(&pos.x)
                    && (0..320).contains(&pos.y)
                    && self.0.get((pos.y * 240 + pos.x) as usize) == Some(c)
            })
    }
    fn find(
        &self,
        text: &str,
        role: Role,
        fg: Rgb565,
        bg: Rgb565,
        top: usize,
        bottom: usize,
    ) -> bool {
        let stamp = template(text, role, fg, bg);
        let Some((point, color)) = stamp.0.iter().max_by_key(|(_, c)| c) else {
            return false;
        };
        (top * 240..bottom * 240).any(|i| {
            self.0[i] == *color
                && self.matches(
                    &stamp,
                    Point::new((i % 240) as i32, (i / 240) as i32) - *point,
                )
        })
    }
    fn keypad(&self) -> Option<Pad> {
        let mut keys = [(0, 0); 10];
        for (n, item) in keys.iter_mut().enumerate() {
            let stamp = template(&n.to_string(), Role::Strong, TEXT, KEY_BG);
            let mut cells = (0..9)
                .chain([10])
                .map(|index| (49 + index % 3 * 71, 108 + index / 3 * 55))
                .filter(|&(x, y)| self.matches(&stamp, Point::new(x, y) - CENTER));
            let (x, y) = cells.next()?;
            if cells.next().is_some() {
                return None;
            }
            *item = (x as u32, y as u32);
        }
        Some(keys)
    }
    pub(super) fn theme(&self) -> Theme {
        // The panel corner lies outside the status bar and all prompt controls.
        Theme::from_light(self.0.first() == Some(&Theme::Light.color(BG).into_storage()))
    }

    pub fn label(&self, text: &str) -> bool {
        self.theme().with(|| {
            if text == "Device PIN set" {
                self.find(text, Role::Body, TEXT, SURFACE, 0, 320)
            } else {
                self.find(text, Role::Body, MUTED, BG, 290, 320)
            }
        })
    }
    // The fill advances through the antialiased glyphs. Each ink pixel must
    // match the firmware on one of the two backgrounds at this exact position.
    fn approval(&self) -> bool {
        type Ink = std::sync::OnceLock<Vec<(usize, u16, u16)>>;
        static DARK: Ink = Ink::new();
        static LIGHT: Ink = Ink::new();
        let ink = match Theme::current() {
            Theme::Dark => &DARK,
            Theme::Light => &LIGHT,
        }
        .get_or_init(|| {
            let r = rsk_ui::ALLOW_RECT;
            let at = Point::new(i32::from(r.x + r.w / 2), i32::from(r.y + r.h / 2));
            let draw = |bg| {
                let mut stamp = Template::default();
                let _ = font::centered(
                    &mut stamp,
                    "Hold to approve",
                    at,
                    Role::BodyStrong,
                    ON_ACTION,
                    bg,
                );
                stamp.0
            };
            let wash = rsk_ui::theme::HOLD_ON_BLUE;
            draw(APPROVE)
                .into_iter()
                .zip(draw(wash))
                .filter(|((p, a), (q, b))| {
                    p == q
                        && *a != color(APPROVE).into_storage()
                        && *b != color(wash).into_storage()
                })
                .map(|((p, a), (_, b))| ((p.y * 240 + p.x) as usize, a, b))
                .collect()
        });
        !ink.is_empty()
            && ink
                .iter()
                .all(|&(i, a, b)| self.0.get(i).is_some_and(|&v| v == a || v == b))
    }
    pub fn describe(&self) -> Option<Screen> {
        self.theme().with(|| self.recognize())
    }

    fn recognize(&self) -> Option<Screen> {
        let heading = |text, start, end| self.find(text, Role::Heading, TEXT, BG, start, end);
        let (kind, purpose, pad, region) =
            if self.find("Unlock menus", Role::Strong, APPROVE, TINT_BLUE, 245, 305) {
                ("pin", "unlock", None, 0..0)
            } else if heading("Protect device menus?", 90, 145) {
                ("selection", "onboarding", None, 0..0)
            } else if self.find("Save", Role::Strong, ON_ACTION, APPROVE, 245, 305) {
                ("confirmation", "save", None, 35..220)
            } else if self.find("Allow", Role::Strong, ON_ACTION, APPROVE, 245, 305) {
                ("confirmation", "allow", None, 35..240)
            } else if self.approval() {
                ("confirmation", "hold", None, 35..220)
            } else {
                let (_, scope) = [
                    ("Device PIN", "device"),
                    ("FIDO PIN", "fido"),
                    ("PIV PIN", "piv"),
                    ("OpenPGP PIN", "openpgp"),
                ]
                .into_iter()
                .find(|(text, _)| heading(text, 0, 42))?;
                ("pin", scope, Some(self.keypad()?), 294..320)
            };
        let mut hash = Sha256::new();
        for pixel in &self.0[region.start * 240..region.end * 240] {
            hash.update(pixel.to_be_bytes())
        }
        Some(Screen {
            kind,
            purpose,
            pad,
            context: hash.finalize().into(),
        })
    }
}
