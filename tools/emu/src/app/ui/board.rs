// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

mod led;
mod model;

use super::*;
use egui::{Color32, Key, Pos2, TextureHandle, Vec2};
use model::Model;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Display,
    One,
    Pico,
}

#[derive(Default)]
pub(super) struct Board {
    pub rotating: bool,
    pub pico: Option<bool>,
    pub rear: bool,
    flat: Option<bool>,
    zoom: Option<u16>,
    pub angles: Vec2,
    spin: Vec2,
    pub pulse: Option<Instant>,
    render: Option<([usize; 2], TextureHandle)>,
    lights: led::Preview,
    panel: Option<Rect>,
    ripple: Option<(Instant, Pos2)>,
}
impl Board {
    pub fn lock(&mut self) {
        self.rotating = false;
        self.rear = false;
        self.render = None;
        self.lights.editing = None;
        self.angles = Vec2::ZERO;
        self.spin = Vec2::ZERO;
        self.pulse = None;
        self.ripple = None;
    }
    pub fn changed(&mut self) {
        if let Some((dims, _)) = &mut self.render {
            *dims = [0, 0];
        }
    }
    fn coast(&mut self, dt: f32) -> bool {
        if self.spin.length_sq() < 0.0009 || !(0.0..0.18).contains(&dt) {
            self.spin = Vec2::ZERO;
            return false;
        }
        // Integrate exponential drag so a flick travels equally far at 60 and 120 Hz.
        const DRAG: f32 = 3.85;
        let decay = (-DRAG * dt).exp();
        self.angles += self.spin * ((1. - decay) / DRAG);
        self.spin *= decay;
        self.changed();
        true
    }
    pub fn edit_led(&mut self) {
        self.lock();
        self.lights.editing = Some(0);
    }
    pub fn modal(&self) -> bool {
        self.lights.editing.is_some()
    }
    pub fn accepts_input(&self) -> bool {
        !self.rotating && !self.rear && !self.modal()
    }
}

fn picture(ui: &Ui, tex: &TextureHandle, rect: Rect) {
    ui.painter().image(
        tex.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
        Color32::WHITE,
    );
}

fn orbit(ui: &mut Ui, d: &mut Device, model: &Model, r: Rect) {
    let res = ui
        .interact(
            ui.clip_rect(),
            ui.id().with("orbit"),
            egui::Sense::click_and_drag(),
        )
        .on_hover_cursor(egui::CursorIcon::Grab);
    let (focused, dt, velocity) = ui.input(|i| (i.focused, i.unstable_dt, i.pointer.velocity()));
    let sensitivity = std::f32::consts::PI / (r.height() * 0.55).max(145.);
    let rotate = |delta: Vec2| vec2(delta.x, -delta.y) * sensitivity;
    let inertia = ui.style().animation_time > 0. && focused && ui.is_enabled();
    if !inertia || res.is_pointer_button_down_on() {
        d.board.spin = Vec2::ZERO;
    }
    if res.double_clicked() {
        d.board.spin = Vec2::ZERO;
        d.board.angles = Vec2::ZERO;
        d.board.changed();
    } else if res.dragged_by(egui::PointerButton::Primary) {
        let diff = res.drag_delta();
        if diff != Vec2::ZERO {
            d.board.angles += rotate(diff);
            d.board.changed();
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if inertia && res.drag_stopped_by(egui::PointerButton::Primary) {
        let v = rotate(velocity);
        if v.length() > 0.45 {
            d.board.spin = v.normalized() * v.length().min(24.);
            ui.ctx().request_repaint();
        }
    } else if d.board.coast(dt) {
        ui.ctx().request_repaint();
    }
    let factor = ui
        .ctx()
        .pixels_per_point()
        .min(1152. / r.height().max(r.width()));
    let size = (r.size() * factor).round().max(Vec2::splat(1.));
    let dims = [size.x as usize, size.y as usize];
    if d.board.render.as_ref().is_none_or(|(s, _)| *s != dims) {
        let pixels = model.render(dims, d.board.angles, d.frame());
        if let Some((size, tex)) = &mut d.board.render {
            tex.set(pixels, egui::TextureOptions::LINEAR);
            *size = dims;
        } else {
            d.board.render = Some((
                dims,
                ui.ctx()
                    .load_texture("orbit", pixels, egui::TextureOptions::LINEAR),
            ));
        }
    }
    if let Some((_, tex)) = &d.board.render {
        picture(ui, tex, r);
    }
}
pub(super) fn screen_texture(
    ui: &Ui,
    view: panel::View,
    theme: rsk_ui::theme::Theme,
) -> TextureHandle {
    let id = egui::Id::new(("lcd template", view, theme));
    if let Some(texture) = ui.ctx().data(|data| data.get_temp::<TextureHandle>(id)) {
        return texture;
    }
    let tex = ui.ctx().load_texture(
        "lcd template",
        lcd::image(view.pixels(theme)),
        egui::TextureOptions::LINEAR,
    );
    ui.ctx().data_mut(|data| data.insert_temp(id, tex.clone()));
    tex
}

fn splash(ui: &Ui, r: Rect) {
    picture(
        ui,
        &screen_texture(ui, panel::View::Splash, rsk_ui::theme::Theme::Dark),
        r,
    );
}

fn panel(ui: &mut Ui, d: &mut Device, image: Rect) {
    if d.board.panel.replace(image) != Some(image) {
        d.contact = None;
    }
    fill(ui, image, FIELD);
    let Some(tex) = d.screen.as_ref() else {
        d.contact = None;
        if d.active() && d.fault.is_none() {
            // A restored key can boot into either palette. Wait for its own splash.
            if !d.started && d.status["build"]["origin"] != "snapshot" {
                splash(ui, image);
            }
        } else {
            label(ui, inset(image, 12.), "Display unavailable", small(), SUB);
        }
        return;
    };
    picture(ui, tex, image);
    if d.fault.is_some() || !ui.input(|i| i.focused) || !ui.is_enabled() {
        d.contact = None;
        return;
    }
    let input = ui
        .interact(
            image.intersect(ui.clip_rect()),
            ui.id().with(("screen", workspace::input_id(d))),
            egui::Sense::click_and_drag(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let (pressed, released) =
        ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released()));
    if pressed
        && (input.is_pointer_button_down_on() || input.clicked())
        && let Some(p) = input.interact_pointer_pos()
        && image.contains(p)
    {
        d.touch(ui.ctx(), Some(workspace::point(image, p)));
        if let Some(contact) = &d.contact
            && ui.style().animation_time > 0.
        {
            d.board.ripple = Some((contact.start, p));
        }
    }
    let outside = d.prompt["purpose"] == "hold"
        && input.interact_pointer_pos().is_some_and(|p| {
            let [x, y] = workspace::point(image, p);
            !rsk_ui::ALLOW_RECT.contains(rsk_ui::Point::new(x as u16, y as u16))
        });
    if released || outside || !input.is_pointer_button_down_on() || !ui.rect_contains_pointer(image)
    {
        d.contact = None;
    } else if !pressed {
        d.touch(ui.ctx(), None);
    }
    if let Some((at, center)) = d.board.ripple.take()
        && ui.style().animation_time > 0.
    {
        let t = at.elapsed().as_secs_f32() / 0.14;
        if t < 1. {
            ui.painter()
                .with_clip_rect(image.intersect(ui.clip_rect()))
                .circle(
                    center,
                    6. + 10. * t,
                    BLUE.gamma_multiply(0.13 * (1. - t)),
                    egui::Stroke::new(1.4_f32, BLUE.gamma_multiply(0.75 * (1. - t))),
                );
            d.board.ripple = Some((at, center));
            ui.ctx().request_repaint();
        }
    }
}

pub(super) fn led_dialog(ctx: &egui::Context, d: &mut Device, pico: bool) {
    if d.board.modal() {
        let name = d.name().to_owned();
        d.board
            .lights
            .edit(ctx, d.board.pico.unwrap_or(pico), &name);
    }
}
pub(super) fn button_points(r: Rect, pico: bool) -> (Pos2, Pos2, f32) {
    let point = |x, y| r.min + r.size() * vec2(x, y);
    if pico {
        (point(0.18, 0.77), point(0.886, 0.557), 0.29)
    } else {
        (point(0.256, 0.645), point(0.5, 0.445), 0.21)
    }
}
fn boot(ui: &mut Ui, d: &mut Device, r: Rect, pico: bool, keys: bool) {
    let (center, led, size) = button_points(r, pico);
    let waiting = d.status["waiting"] == true;
    if d.active() {
        let state = if waiting {
            rsk_led::STATUS_TOUCH
        } else if d.activity.is_some() {
            rsk_led::STATUS_PROCESSING
        } else if d.state() == State::Starting {
            rsk_led::STATUS_BOOT
        } else {
            rsk_led::STATUS_IDLE
        };
        d.board
            .lights
            .draw(ui, led, 0.035 * r.width(), usize::from(state), pico);
    }
    if let Some(at) = d.board.pulse.take()
        && ui.style().animation_time > 0.
    {
        let t = at.elapsed().as_secs_f32() / 0.28;
        if t < 1. {
            let strength = (std::f32::consts::PI * t).sin();
            let color = tone(ui, BLUE);
            ui.painter().circle(
                center,
                r.width() * size * (0.47 + 0.18 * t),
                color.gamma_multiply(0.35 * strength),
                egui::Stroke::new(2_f32, color.gamma_multiply(strength)),
            );
            d.board.pulse = Some(at);
            ui.ctx().request_repaint();
        }
    }
    let confirm = waiting
        && d.status["request"].is_string()
        && d.status["request"] == d.prompt["request"]
        && session::enabled(&d.prompt, "touch")
        && d.can("touch");
    if !confirm && (waiting || !d.can("button")) {
        return;
    }
    let rect = Rect::from_center_size(center, Vec2::splat((size * r.width()).max(24.)));
    let res = click(
        ui,
        rect,
        ("boot", workspace::input_id(d)),
        if confirm {
            "Confirm presence"
        } else {
            "Click BOOT"
        },
    );
    if confirm || res.hovered() || res.has_focus() {
        let color = tone(ui, if confirm { AMBER } else { BLUE });
        ui.painter().circle(
            center,
            rect.width() * 0.5,
            color.gamma_multiply(0.16),
            egui::Stroke::new(1.7_f32, color),
        );
    }
    let space =
        confirm && keys && shell::tapped(ui.ctx(), Key::Space) && !ui.input(|i| i.key_down(Key::R));
    if res
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
        || space
    {
        if confirm {
            d.send(ui.ctx(), "Responding…", json!({"action":"touch"}));
        } else {
            d.send(
                ui.ctx(),
                "Sending gesture…",
                json!({"action":"button","gesture":"click"}),
            );
        }
    }
}

fn tools(ui: &mut Ui, d: &mut Device, r: Rect, prefs: Preferences, display: bool, keys: bool) {
    let rom = d.status["bootloader"] == true;
    let state = &mut d.board;
    let wide = r.width() >= 298.;
    let dock = Rect::from_center_size(
        r.center(),
        vec2(
            if rom {
                240.
            } else if wide {
                298.
            } else {
                263.
            },
            if prefs.view == View::Focus { 41. } else { 35. },
        ),
    );
    let boxed = display || prefs.view == View::Workbench;
    ui.painter()
        .rect_filled(dock, 9, tone(ui, if boxed { BG } else { SIDE }));
    if boxed {
        outline(ui, dock, BORDER);
    }
    let a = dock.shrink(4.);
    let zoom = state.zoom.unwrap_or(prefs.zoom);
    for (x, n, ic, v) in [
        (0., "Zoom out", Icon::Minus, zoom.saturating_sub(10)),
        (78., "Zoom in", Icon::Add, zoom + 10),
    ] {
        if tool(ui, cell(a, x, 28.), n, ic).clicked() {
            state.zoom = Some(v.clamp(60, 160));
        }
    }
    let level = cell(a, 28., 50.);
    let res = click(ui, level, "fit", "Fit board");
    ui.painter().text(
        level.center(),
        egui::Align2::CENTER_CENTER,
        format!("{zoom}%"),
        egui::FontId::monospace(12.),
        tone(ui, if res.hovered() { BLUE } else { SUB }),
    );
    if res.on_hover_text("Fit board").clicked() {
        state.zoom = Some(100);
    }
    vertical(ui, cell(a.shrink2(vec2(0., 6.)), 110., 1.));
    let rotate = control(
        ui,
        cell(a, 115., if wide { 88. } else { 74. }),
        if state.rotating { "Lock" } else { "Rotate" },
        if state.rotating {
            Icon::Refresh
        } else {
            Icon::Lock
        },
        egui::Color32::TRANSPARENT,
    );
    if rotate.clicked()
        || keys
            && (shell::tapped(ui.ctx(), Key::R)
                || state.rotating && shell::tapped(ui.ctx(), Key::Escape))
    {
        let free = !state.rotating;
        state.lock();
        state.rotating = free;
        d.contact = None;
    }
    let menu = cell(a, if wide { 204. } else { 188. }, 24.);
    let opts = tool(ui, menu, "Board view", Icon::More);
    egui::Popup::menu(&opts).show(|ui| {
        ui.set_min_width(188.);
        for (rear, name) in [(false, "Front"), (true, "Back")] {
            if ui
                .selectable_label(
                    !state.rotating
                        && state.rear == rear
                        && (rom || !display || !state.flat.unwrap_or(prefs.flat)),
                    name,
                )
                .clicked()
            {
                state.lock();
                state.rear = rear;
                state.flat = Some(false);
                ui.close();
            }
        }
        if display {
            if !rom
                && ui
                    .selectable_label(
                        !state.rotating && state.flat.unwrap_or(prefs.flat),
                        "Screen only",
                    )
                    .clicked()
            {
                state.lock();
                state.flat = Some(true);
                ui.close();
            }
        } else {
            ui.separator();
            for (pico, name) in [(false, "RP2350-One"), (true, "Token2 Pico")] {
                if ui
                    .selectable_label(state.pico.unwrap_or(prefs.pico) == pico, name)
                    .clicked()
                {
                    state.lock();
                    state.pico = Some(pico);
                    ui.close();
                }
            }
            if !rom && ui.button("Board LED…").clicked() {
                state.lock();
                state.lights.editing = Some(0);
                ui.close();
            }
        }
        ui.separator();
        let mut zoom = state.zoom.unwrap_or(prefs.zoom);
        if ui
            .add(
                egui::Slider::new(&mut zoom, 60..=160)
                    .step_by(10.)
                    .suffix("%"),
            )
            .changed()
        {
            state.zoom = Some(zoom);
        }
        if ui.button("Fit").clicked() {
            state.zoom = Some(100);
            ui.close();
        }
        d.contact = None;
    });
    if rom {
        return;
    }
    if !display
        && control(
            ui,
            tail(a, if wide { 61. } else { 42. }),
            "LED",
            if wide { Icon::Light } else { Icon::None },
            Color32::TRANSPARENT,
        )
        .on_hover_text("Board LED preview")
        .clicked()
    {
        state.lock();
        state.lights.editing = Some(0);
    }
    if display
        && tool(
            ui,
            tail(a, 40.),
            if state.flat.unwrap_or(prefs.flat) {
                "Show board"
            } else {
                "Screen only"
            },
            Icon::Expand,
        )
        .clicked()
    {
        state.lock();
        state.flat = Some(!state.flat.unwrap_or(prefs.flat));
        d.contact = None;
    }
}

pub(super) fn dots(ui: &Ui, r: Rect, grid: bool) {
    fill(ui, r, SIDE);
    if grid {
        let color = tone(ui, BORDER).gamma_multiply(0.82);
        for y in (10..r.height() as usize).step_by(20) {
            for x in (10..r.width() as usize).step_by(20) {
                ui.painter()
                    .circle_filled(r.min + vec2(x as f32, y as f32), 0.87, color);
            }
        }
    }
}

pub(super) const CHOICES: [(Kind, &str, &str); 3] = [
    (Kind::One, "RP2350-One", "BOOT button"),
    (Kind::Pico, "Token2 Pico", "BOOT button"),
    (Kind::Display, "Touch LCD 2.8″", "240 × 320"),
];

pub(super) fn face(display: bool, pico: bool) -> (Kind, &'static str) {
    if display {
        (Kind::Display, "RP2350-Touch-LCD-2.8")
    } else if pico {
        (Kind::Pico, "Token2 Pico")
    } else {
        (Kind::One, "RP2350-One")
    }
}
pub(super) fn miniature(
    ui: &Ui,
    r: Rect,
    display: bool,
    pico: bool,
    screen: Option<&TextureHandle>,
) -> Rect {
    let (kind, _) = face(display, pico);
    let tex = Model::get(kind).texture(ui.ctx(), false);
    let scale = (r.width() / tex.size_vec2().x).min(r.height() / tex.size_vec2().y);
    let object = Rect::from_center_size(r.center(), tex.size_vec2() * scale);
    picture(ui, &tex, object);
    if display {
        if let Some(frame) = screen {
            picture(ui, frame, panel_rect(object));
        } else {
            splash(ui, panel_rect(object));
        }
    }
    object
}

pub(super) fn display_model(s: &Value) -> bool {
    s["panel"] == true
        || (s["bootloader"] == true && s["build"]["board"].as_str().is_some_and(|b| b != "default"))
}

pub(super) fn preview(ui: &Ui, r: Rect, display: bool, pico: bool, backend: &str) {
    dots(ui, r, true);
    let (_, name) = face(display, pico);
    let area = row(r, 31., r.height() - 112.);
    miniature(ui, inset(area, 20.), display, pico, None);
    ui.painter().text(
        footer(r, 65.).center(),
        egui::Align2::CENTER_CENTER,
        format!("{name}  ·  {backend}"),
        egui::FontId::monospace(12.),
        tone(ui, SUB),
    );
    vertical(ui, r);
}

pub(super) fn panel_rect(object: Rect) -> Rect {
    Rect::from_min_size(
        object.min + object.size() * vec2(88. / 1040., 114. / 1500.),
        object.size() * vec2(864. / 1040., 1153. / 1500.),
    )
}
pub(super) fn show(ui: &mut Ui, d: &mut Device, r: Rect, prefs: Preferences, keys: bool) {
    let rom = d.status["bootloader"] == true;
    let display = display_model(&d.status);
    let focus = prefs.view == View::Focus;
    let pico = d.board.pico.unwrap_or(prefs.pico);
    let (kind, name) = face(display, pico);
    let dock = !display || rom;
    let top = if focus {
        r.height() * if dock { 0.10 } else { 0.09 }
    } else {
        56.
    };
    let bottom = if focus {
        if dock {
            (r.height() * 0.21).clamp(128., 184.)
        } else {
            r.height() * 0.13
        }
    } else if dock {
        104.
    } else {
        72.
    };
    let tools_height = if focus { bottom } else { 54. };
    let stage = if focus {
        r
    } else {
        row(r, top, r.height() - top - bottom)
    };
    dots(ui, stage, prefs.grid);
    if focus {
        for x in [r.left() + 36., r.right() - 36.] {
            for y in [r.top() + 36., r.bottom() - 36.] {
                icon(ui, egui::pos2(x, y), Icon::Add, MUTED);
            }
        }
    } else {
        let head = inset(row(r, 0., top), 20.);
        label(
            ui,
            head,
            if rom {
                "BOOTSEL"
            } else if display {
                "Device display"
            } else {
                "Device button"
            },
            strong(16.),
            INK,
        );
        right(
            ui,
            head,
            if rom {
                "PICOBOOT · MSC"
            } else if display {
                "240 × 320"
            } else {
                "BOOT"
            },
            MUTED,
        );
    }
    let bar = if focus {
        let start = if dock { bottom * 0.26 } else { bottom * 0.5 };
        row(r, r.height() - bottom + start - 21., 42.)
    } else {
        row(stage, stage.height() - tools_height, 37.)
    };
    tools(ui, d, bar, prefs, display, keys);
    let flat = !rom && display && d.board.flat.unwrap_or(prefs.flat) && !d.board.rotating;
    let gestures = !rom
        && !display
        && d.board.accepts_input()
        && session::enabled(&d.status, "button")
        && d.status["waiting"] != true;
    let area = if focus {
        row(r, top, r.height() - top - bottom)
    } else {
        row(stage, 8., stage.height() - tools_height - 16.)
    };
    let mut canvas = child(ui, "board", area);
    let zoom = d.board.zoom.unwrap_or(prefs.zoom) as f32 / 100.;
    if rom || !d.board.accepts_input() {
        d.contact = None;
    }
    if d.board.rotating {
        orbit(
            &mut canvas,
            d,
            Model::get(kind),
            Rect::from_center_size(area.center(), area.size() * zoom),
        );
    } else {
        let tex = (!flat).then(|| Model::get(kind).texture(ui.ctx(), d.board.rear));
        let size = tex
            .as_ref()
            .map_or(vec2(240., 320.), TextureHandle::size_vec2);
        let scale = (area.width() * 0.94 / size.x)
            .min(area.height() * 0.94 / size.y)
            .max(0.01)
            * zoom;
        let drawn = size * scale;
        let extent = drawn.max(area.size());
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .scroll_source(
                egui::scroll_area::ScrollSource::SCROLL_BAR
                    | egui::scroll_area::ScrollSource::MOUSE_WHEEL,
            )
            .show(&mut canvas, |canvas| {
                let rect = band(canvas, extent.y);
                canvas.set_min_width(extent.x);
                let object = Rect::from_center_size(rect.min + extent * 0.5, drawn);
                if let Some(tex) = tex {
                    let shadow = egui::epaint::Shadow {
                        offset: [0, 14],
                        blur: 35,
                        spread: 0,
                        color: Color32::from_black_alpha(if ui.visuals().dark_mode {
                            90
                        } else {
                            32
                        }),
                    };
                    let mut footprint = object;
                    if kind == Kind::One {
                        footprint.set_top(object.top() + object.height() * 0.28);
                    }
                    canvas.painter().add(shadow.as_shape(footprint, 14));
                    picture(canvas, &tex, object);
                }
                if rom {
                    if display && !d.board.rear {
                        fill(canvas, panel_rect(object), FIELD);
                    }
                } else if d.board.accepts_input() {
                    if display {
                        let image = if flat { object } else { panel_rect(object) };
                        panel(canvas, d, image);
                    } else {
                        boot(canvas, d, object, pico, keys);
                    }
                }
            });
    }
    let caption = if d.board.rotating {
        "Drag to rotate  ·  Input locked"
    } else if d.board.rear {
        "Back  ·  Input locked"
    } else if flat {
        "240 × 320  ·  RGB565"
    } else {
        name
    };
    let at = if focus {
        row(r, 0., top)
    } else {
        row(r, r.height() - bottom + 8., 32.)
    };
    let font = egui::FontId::monospace(12.);
    let size = ui
        .painter()
        .layout_no_wrap(caption.into(), font.clone(), SUB)
        .size()
        .x;
    let tag = Rect::from_center_size(at.center(), vec2(size + if focus { 26. } else { 0. }, 30.));
    if focus {
        fill(ui, tag.expand(4.), SIDE);
        icon(ui, tag.left_center() + vec2(8., 0.), Icon::Chip, SUB);
    }
    label(ui, tail(tag, size + 1.), caption, font, SUB);
    let cy = if focus {
        r.bottom() - bottom * 0.35
    } else {
        r.bottom() - 39.
    };
    if rom {
        let center = egui::pos2(r.center().x, cy);
        if focus {
            ui.painter().text(
                center,
                egui::Align2::CENTER_CENTER,
                "USB bootloader · RP2350",
                mono(),
                tone(ui, SUB),
            );
        } else {
            ui.painter().text(
                center,
                egui::Align2::CENTER_CENTER,
                workspace::boot_info(&d.status),
                mono(),
                tone(ui, BLUE),
            );
            ui.painter().text(
                center + vec2(0., 21.),
                egui::Align2::CENTER_CENTER,
                "Restart to boot from flash.",
                small(),
                tone(ui, SUB),
            );
        }
    } else if gestures {
        let mut controls = child(
            ui,
            "button",
            Rect::from_center_size(egui::pos2(r.center().x, cy), vec2(222., 36.)),
        );
        if !d.can("button") {
            controls.disable();
        }
        for (i, (name, gesture)) in [("Click BOOT", "click"), ("Hold", "hold")]
            .into_iter()
            .enumerate()
        {
            let a = cell(controls.max_rect(), i as f32 * 115., 107.);
            if button(&mut controls, a, name, Icon::None).clicked() {
                d.send(
                    ui.ctx(),
                    "Sending gesture…",
                    if i == 1 {
                        json!({"action":"button","gesture":gesture,"duration":prefs.hold_ms})
                    } else {
                        json!({"action":"button","gesture":gesture})
                    },
                );
            }
        }
    } else if dock && d.state() == State::Waiting && d.board.accepts_input() {
        let size = if focus {
            vec2(320., 62.)
        } else {
            vec2(263., 39.)
        };
        let dock = Rect::from_center_size(egui::pos2(r.center().x, cy), size);
        if focus {
            ui.painter().rect_filled(dock, 10, tone(ui, BG));
            outline(ui, dock, LINE);
        }
        workspace::response(ui, d, if focus { dock.shrink(7.) } else { dock }, keys);
    } else if dock && !focus {
        let status = if d.state() == State::Waiting {
            "Input locked"
        } else if d.status["build"]["presence"] == "auto" {
            "Auto-confirm (test only)"
        } else {
            "No input requested"
        };
        ui.painter().text(
            egui::pos2(r.center().x, cy),
            egui::Align2::CENTER_CENTER,
            status,
            small(),
            tone(ui, SUB),
        );
    }
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
