// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use rsk_led::*;

const STATES: [&str; N_STATUS] = ["Idle", "Processing", "Touch", "Boot"];
const COLORS: [(&str, Color32); 5] = [
    ("Off", Color32::TRANSPARENT),
    ("Red", Color32::from_rgb(255, 102, 94)),
    ("Green", Color32::from_rgb(99, 240, 162)),
    ("Blue", Color32::from_rgb(88, 174, 255)),
    ("Yellow", Color32::from_rgb(255, 207, 89)),
];
const EFFECTS: [&str; 5] = ["Legacy", "Vapor", "Bounce", "Flow", "Sparkle"];

pub(super) struct Preview {
    leds: LedConfig,
    pub editing: Option<usize>,
}
impl Default for Preview {
    fn default() -> Self {
        Self {
            leds: LedConfig {
                steady: false,
                status: std::array::from_fn(|i| default_status(i as u8)),
            },
            editing: None,
        }
    }
}
impl Preview {
    fn colors(&mut self, ui: &mut Ui, index: usize) {
        let bar = band(ui, 48.);
        label(ui, bar, "Color", body(), INK);
        for (n, &(name, swatch)) in COLORS.iter().enumerate() {
            let mut candidate = self.leds;
            candidate.status[index].color = n as u8;
            let mut checked = candidate;
            checked.enforce_touch_invariants();
            let available = checked == candidate;
            let r = cell(tail(bar, 170.), 34. * n as f32, 32.).shrink2(vec2(0., 8.));
            let mut field = child(ui, name, r);
            if !available {
                field.disable();
            }
            let res = click(&mut field, r, name, name);
            let p = ui.painter();
            if n == 0 {
                p.circle_stroke(r.center(), 11., egui::Stroke::new(1_f32, tone(ui, BORDER)));
                icon(
                    ui,
                    r.center(),
                    Icon::Minus,
                    if available { SUB } else { BORDER },
                );
            } else {
                p.circle_filled(
                    r.center(),
                    11.,
                    swatch.gamma_multiply(if available { 1. } else { 0.25 }),
                );
            }
            if self.leds == candidate || res.has_focus() || res.hovered() {
                p.circle_stroke(r.center(), 14., egui::Stroke::new(1.5_f32, tone(ui, BLUE)));
                if self.leds == candidate && n != 0 {
                    icon(ui, r.center(), Icon::Check, ON_ACTION);
                }
            }
            if res.on_hover_text(name).clicked() {
                self.leds = candidate;
            }
        }
        line(ui, bar);
    }

    fn controls(&mut self, ui: &mut Ui, index: usize, pico: bool) {
        let lamp = band(ui, 70.);
        let r = cell(lamp, 0., 46.).shrink2(vec2(0., 12.));
        ui.painter().rect_filled(r, 9, tone(ui, SIDE));
        outline(ui, r, LINE);
        self.draw(ui, r.center(), 10., index, pico);
        label(
            ui,
            rest(row(lamp, 10., 24.), 60.),
            STATES[index],
            strong(16.),
            INK,
        );
        let help = [
            "Ready for a request",
            "Processing a request",
            "Waiting for input",
            "Starting the device",
        ];
        label(
            ui,
            rest(row(lamp, 35., 23.), 60.),
            help[index],
            small(),
            SUB,
        );
        if pico {
            let r = band(ui, 48.);
            label(ui, r, "Color", body(), INK);
            right(ui, r, "White · Token2 Pico", SUB);
            line(ui, r);
        } else {
            self.colors(ui, index);
        }
        let touch = index == usize::from(STATUS_TOUCH);
        let min = if touch { TOUCH_MIN_BRIGHTNESS } else { 0 };
        let cfg = &mut self.leds.status[index];
        let r = band(ui, 48.);
        label(ui, r, "Brightness", body(), INK);
        ui.place(
            field_rect(r, 184.),
            egui::Slider::new(&mut cfg.brightness, min..=255),
        );
        line(ui, r);
        let r = band(ui, 48.);
        label(ui, r, "Effect", body(), INK);
        if pico {
            right(ui, r, if touch { "Blink" } else { "Pulse" }, SUB);
        } else {
            dropdown(
                ui,
                field_rect(r, 196.),
                "effect",
                EFFECTS[usize::from(cfg.effect)],
                |ui| {
                    for (n, label) in EFFECTS.iter().enumerate() {
                        ui.selectable_value(&mut cfg.effect, n as u8, *label);
                    }
                },
            );
        }
        line(ui, r);
        ui.add_space(12.);
        if touch {
            ui.weak(format!(
                "Touch has a reserved color and a minimum brightness of {TOUCH_MIN_BRIGHTNESS}."
            ));
        } else if !pico {
            ui.weak("Bounce and Flow look steady on a single LED.");
        }
        ui.add_space(8.);
        ui.weak("This preview lasts until the key stops. Set idle brightness in a CCID profile to provision a new key.");
    }

    pub fn edit(&mut self, ctx: &egui::Context, pico: bool, name: &str) {
        let Some(mut index) = self.editing else {
            return;
        };
        let modal = dialog(ctx, "led").show(ctx, |ui| {
            ui.set_width(796.);
            if modal_title(ui, "Board LED") {
                self.editing = None;
                return;
            }
            ui.add_space(12.);
            let area = band(ui, 416.);
            let stage = cell(area, 0., 282.);
            dots(ui, stage, true);
            vertical(ui, stage);
            let mut settings = child(ui, "preview", rest(area, 310.));
            let header = band(&mut settings, 40.);
            label(&settings, cell(header, 0., 330.), name, strong(15.), INK);
            right(&settings, header, "Per-key preview", SUB);
            let a = band(&mut settings, 44.);
            tabs(
                &mut settings,
                a,
                &mut index,
                &[
                    (0, STATES[0]),
                    (1, STATES[1]),
                    (2, STATES[2]),
                    (3, STATES[3]),
                ],
            );
            self.controls(&mut settings, index, pico);
            self.editing = Some(index);
            let object = miniature(ui, inset(row(stage, 38., 306.), 18.), false, pico, None);
            let (_, led, _) = button_points(object, pico);
            self.draw(ui, led, 0.035 * object.width(), index, pico);
            ui.painter().text(
                footer(stage, 54.).center(),
                egui::Align2::CENTER_CENTER,
                face(false, pico).1,
                mono(),
                tone(ui, SUB),
            );
            ui.add_space(8.);
            ui.separator();
            let r = band(ui, 36.);
            if link(ui, cell(r, 0., 100.), "Reset LED") {
                self.leds = Self::default().leds;
            }
            if control(ui, tail(r, 78.), "Done", Icon::None, PRIMARY).clicked() {
                self.editing = None;
            }
        });
        if modal.should_close() {
            self.editing = None;
        }
    }
    pub fn draw(&self, ui: &Ui, at: egui::Pos2, r: f32, index: usize, pico: bool) {
        let cfg = self.leds.status[index];
        if cfg.brightness == 0 || cfg.color == 0 {
            return;
        }
        let color = if pico {
            Color32::from_rgb(255, 254, 230)
        } else {
            COLORS[usize::from(cfg.color)].1
        };
        let t = ui.input(|i| i.time) as f32;
        let effect = if !pico {
            cfg.effect
        } else if index == usize::from(STATUS_TOUCH) {
            EFFECT_LEGACY
        } else {
            EFFECT_VAPOR
        };
        let animated = ui.style().animation_time > 0.;
        let strength = match effect {
            _ if !animated => 1.,
            EFFECT_LEGACY => {
                if t.fract() < 0.5 {
                    1.
                } else {
                    0.
                }
            }
            EFFECT_VAPOR => 0.78 + 0.22 * (t * 2.).sin(),
            EFFECT_SPARKLE => 0.76 + 0.24 * (t * 9.).sin(),
            _ => 1.,
        };
        if animated && matches!(effect, EFFECT_LEGACY | EFFECT_VAPOR | EFFECT_SPARKLE) {
            ui.ctx().request_repaint_after(Duration::from_millis(70));
        }
        let a = (0.28 + 0.72 * (cfg.brightness as f32 / 255.).sqrt()) * strength;
        for (size, opacity) in [(2.6, 0.12), (1.6, 0.3), (1., 1.)] {
            ui.painter()
                .circle_filled(at, r * size, color.gamma_multiply(a * opacity));
        }
    }
}
