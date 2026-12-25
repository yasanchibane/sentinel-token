// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use egui::{Align2, Color32, Stroke, TextureHandle};

#[derive(Debug, PartialEq, Eq)]
enum Phase {
    Unknown,
    Disconnected,
    Waiting,
    Pressed,
    Request,
    Response,
    Fault,
    Idle,
}

impl Phase {
    fn at(row: &Value) -> Self {
        let after = &row["after"];
        let event = row["event"].as_str();
        if event.is_none() || row["gap"].as_u64().unwrap_or(0) > 0 {
            return Self::Unknown;
        }
        if after["fault"] == true {
            return Self::Fault;
        }
        match event {
            Some("denied" | "cancelled" | "timeout") => Self::Fault,
            Some("disconnected" | "usb-lost") => Self::Disconnected,
            Some("confirmed" | "input") => Self::Pressed,
            Some("button") if row["down"] != false => Self::Pressed,
            _ if after["down"] == true => Self::Pressed,
            _ if after["waiting"] == true || after["presence_indicator"] == true => Self::Waiting,
            Some("usb-request") => Self::Request,
            Some("usb-response") => Self::Response,
            _ if after["usb"] == false => Self::Disconnected,
            _ => Self::Idle,
        }
    }
    fn lcd_status<'a>(&self, event: &'a Value) -> &'a str {
        event["status_code"]
            .as_str()
            .or_else(|| event["action"].as_str())
            .unwrap_or(match self {
                Self::Waiting if event["after"]["screen"] == "onboarding" => "Onboarding",
                Self::Request => "Host → Key",
                _ => "",
            })
    }
    fn color(&self, source: Color32) -> Color32 {
        match self {
            Self::Waiting => AMBER,
            Self::Pressed => GOOD,
            Self::Fault => BAD,
            Self::Disconnected | Self::Unknown => SUB,
            _ => source,
        }
    }
}

impl Inspector {
    fn reconstruction(&self) -> Option<panel::View> {
        use panel::View;
        let index = self.selected?;
        let event = self.rows.get(index)?;
        let after = &event["after"];
        if matches!(Phase::at(event), Phase::Unknown | Phase::Fault)
            || matches!(
                event["event"].as_str(),
                Some("lost" | "stopped" | "prompt-closed" | "disconnected" | "usb-lost")
            )
        {
            return None;
        }
        if after["waiting"] != true {
            return panel::Tab::from_event(event).map(View::Tab);
        }
        if after["screen"] == "onboarding" {
            return Some(View::Onboard);
        }
        // Old reports also carry the prompt purpose. Walk back only within
        // the same uninterrupted request, irrespective of active filters.
        let request = after["request"].as_str()?;
        for row in self.rows.range(..=index).rev() {
            if row["after"]["request"] != request
                || row["after"]["waiting"] != true
                || row["attachment"] != event["attachment"]
                || row["gap"].as_u64().unwrap_or(0) > 0
            {
                return None;
            }
            if matches!(row["event"].as_str(), Some("prompt" | "recording")) {
                return match row["purpose"].as_str()? {
                    "hold" => Some(View::Hold),
                    "save" => Some(View::Save),
                    "allow" => Some(View::Allow),
                    _ => None,
                };
            }
        }
        None
    }

    pub(in super::super) fn following(&self) -> bool {
        !self.saved() && self.follow && !self.filtering() && self.transport.clock.is_none()
    }
    pub(in super::super) fn monitor(
        &self,
        ui: &Ui,
        r: Rect,
        display: bool,
        pico: bool,
        screen: Option<&TextureHandle>,
        grid: bool,
    ) {
        board::dots(ui, r, grid);
        let live = self.following();
        let event = self
            .selected
            .and_then(|index| self.rows.get(index))
            .unwrap_or(&Value::Null);
        let phase = Phase::at(event);
        let source = stream::source(event);
        let color = phase.color(tint(category(event)));
        let name = if event.is_null() {
            "No event selected".into()
        } else {
            stream::title(event)
        };
        let historical = if !live && display {
            self.reconstruction()
        } else {
            None
        };
        let theme = rsk_ui::theme::Theme::from_light(event["light_panel"] == true);
        let rebuilt = historical.map(|view| board::screen_texture(ui, view, theme));
        let lcd_frame = if live { screen } else { rebuilt.as_ref() };
        let tag = if live && display && screen.is_some() {
            "Live display"
        } else if live {
            "Live events"
        } else if rebuilt.is_some() {
            "Reconstructed"
        } else {
            "Event view"
        };
        let a = inset(row(r, 8., 25.), 12.);
        fill(ui, a, SIDE);
        badge(ui, cell(a, 3., 112.), if live { GOOD } else { BLUE }, tag);
        right(ui, tail(a, 90.), &stream::elapsed(event), SUB);
        let bottom = if r.height() > 260. { 68. } else { 48. };
        let scene = inset(row(r, 39., (r.height() - bottom - 44.).max(1.)), 14.);
        let object = board::miniature(ui, scene, display, pico, lcd_frame);
        let detail = match phase {
            Phase::Unknown if !event.is_null() => "Gap in recording".into(),
            Phase::Waiting => "Waiting for input".into(),
            Phase::Disconnected => "USB disconnected".into(),
            _ => {
                let info = event["result"]
                    .as_str()
                    .or_else(|| event["action"].as_str())
                    .or_else(|| event["purpose"].as_str())
                    .unwrap_or(match phase {
                        Phase::Request => "Host → Key",
                        Phase::Response => "Key → Host",
                        Phase::Pressed => "User input",
                        _ => source,
                    });
                if info == source {
                    source.into()
                } else {
                    format!("{source}  ·  {info}")
                }
            }
        };
        if display {
            if lcd_frame.is_none() {
                let lcd = board::panel_rect(object);
                fill(ui, lcd, Color32::from_rgb(12, 15, 19));
                if lcd.width() > 48. {
                    let p = ui.painter().with_clip_rect(lcd.intersect(ui.clip_rect()));
                    let font = (lcd.width() * 0.1).clamp(10., 17.);
                    let op = event["operation"].as_str().unwrap_or(&name);
                    let text =
                        p.layout(op.into(), strong(font), Color32::WHITE, lcd.width() * 0.92);
                    let top = lcd.center() - vec2(0., text.size().y * 0.5);
                    p.galley(top - vec2(text.size().x * 0.5, 0.), text, Color32::WHITE);
                    p.text(
                        top - vec2(0., 12.),
                        Align2::CENTER_BOTTOM,
                        source,
                        mono(),
                        color,
                    );
                    let action = phase.lcd_status(event);
                    p.text(
                        lcd.center() + vec2(0., lcd.height() * 0.31),
                        Align2::CENTER_CENTER,
                        action,
                        mono(),
                        color,
                    );
                }
            }
        } else if !matches!(phase, Phase::Unknown | Phase::Disconnected) {
            let (button, led, size) = board::button_points(object, pico);
            let rad = (object.width() * 0.045).max(2.);
            for (factor, opacity) in [(3.2, 0.12), (1.8, 0.24), (1., 1.)] {
                ui.painter()
                    .circle_filled(led, rad * factor, color.gamma_multiply(opacity));
            }
            if matches!(phase, Phase::Waiting | Phase::Pressed) {
                let radius = size * object.width() * 0.55;
                ui.painter().circle(
                    button,
                    radius,
                    color.gamma_multiply(0.2),
                    Stroke::new(1.8_f32, color),
                );
            }
        }
        let caption = footer(r, bottom);
        fill(ui, caption, SIDE);
        let a = inset(caption, 14.);
        let half = bottom * 0.5;
        label(ui, row(a, 2., half), name, strong(14.), INK);
        label(ui, row(a, half - 2., half), detail, small(), color);
    }
}

#[cfg(test)]
#[path = "monitor_tests.rs"]
mod tests;
