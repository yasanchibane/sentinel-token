// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn inertia_preserves_flick_distance_and_stops_on_lock_or_stall() {
    let spin = || Board {
        spin: vec2(16., -8.),
        rotating: true,
        ..Default::default()
    };
    let mut slow = spin();
    let mut fast = spin();
    for _ in 0..60 {
        slow.coast(1. / 60.);
        fast.coast(1. / 120.);
        fast.coast(1. / 120.);
    }
    assert!((slow.angles - fast.angles).length() < 0.0001);
    assert!(slow.angles.x > 3. && slow.spin.length() < 0.5);
    slow.lock();
    assert!(!slow.coast(0.01));
    assert!(!fast.coast(0.5));
    let mut free = spin();
    for _ in 0..180 {
        free.coast(1. / 60.);
    }
    assert_eq!(free.spin, Vec2::ZERO);
}

#[test]
fn all_models_render_front_side_and_rear_without_sending_input() {
    for kind in [Kind::Display, Kind::One, Kind::Pico] {
        let model = Model::get(kind);
        let front = model.render([196, 236], Vec2::ZERO, None);
        for angle in [vec2(0.82, 0.44), vec2(std::f32::consts::PI, 0.)] {
            let view = model.render([196, 236], angle, None);
            assert!(view.pixels.iter().filter(|p| p.a() != 0).count() > 1500);
            assert_ne!(view.pixels, front.pixels);
        }
    }
}

#[test]
fn one_rear_exposes_ground_and_gpio_25_through_17() {
    let rear = Model::get(Kind::One).render([532, 1008], vec2(std::f32::consts::PI, 0.), None);
    // Sample inside the pad column. Ignore isolated gold pixels at the edges.
    let gold = |y| {
        let pixel = rear[(403, y)];
        pixel.r() > pixel.g() && pixel.g() > pixel.b() && pixel.g() > 100
    };
    let pads = (1..rear.height() - 12)
        .filter(|&y| !gold(y - 1) && (y..y + 12).all(gold))
        .count();
    assert_eq!(pads, 10);
}

#[test]
fn outside_hits_and_stale_releases_do_not_send_a_command() {
    let ctx = egui::Context::default();
    let mut device = Device::new("test.sock".into());
    device.status =
        json!({"session":"a","process":true,"actions":["press"],"attachment":1,"request":"q"});
    let tex = egui::ColorImage::filled([240, 320], Color32::WHITE);
    device.screen = Some(ctx.load_texture("panel", tex, Default::default()));
    let draw = |p: Pos2, pressed: bool, d: &mut Device| {
        let _ = ctx.run(
            egui::RawInput {
                focused: true,
                events: vec![
                    egui::Event::PointerMoved(p),
                    egui::Event::PointerButton {
                        pos: p,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    panel(
                        ui,
                        d,
                        Rect::from_min_size(egui::pos2(40., 40.), vec2(240., 320.)),
                    );
                });
            },
        );
    };
    let p = egui::pos2(150., 150.);
    assert!(device.can("press"));
    draw(p, false, &mut device);
    for p in [
        egui::pos2(39., 200.),
        egui::pos2(281., 200.),
        egui::pos2(135., 39.),
        egui::pos2(135., 361.),
    ] {
        draw(p, true, &mut device);
        assert!(device.contact.is_none());
        draw(p, false, &mut device);
    }
    draw(p, true, &mut device);
    assert!(device.contact.is_some());
    assert!(
        device.busy(),
        "pointer down must deliver contact before release"
    );
    device.contact = None;
    draw(p, false, &mut device);
    assert!(device.contact.is_none());
}

#[test]
fn led_preview_uses_the_selected_board_and_keeps_input_locked() {
    let ctx = egui::Context::default();
    configure(&ctx);
    let mut d = Device::new("test.sock".into());
    d.status = json!({"session":"a","process":true,"actions":["button"]});
    for pico in [false, true] {
        d.board.pico = Some(pico);
        d.board.edit_led();
        assert!(!d.can("button"));
        let draw = |d: &mut Device| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(940., 660.))),
                    ..Default::default()
                },
                |ctx| led_dialog(ctx, d, !pico),
            )
        };
        for _ in 0..3 {
            draw(&mut d);
        }
        let frame = draw(&mut d);
        for name in [face(false, pico).1, "Brightness", "Effect", "Done", "Touch"] {
            assert!(frame.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==name&&s.clip_rect.contains(t.pos))),"{name}");
        }
        assert!(!d.busy());
        d.board.lock();
        assert!(d.can("button"));
    }
}

#[test]
fn plated_holes_do_not_alternate_between_substrate_and_gold() {
    // At a shallow angle the wall of each via is wide enough to inspect.
    let model = Model::get(Kind::One);
    for angle in [0.61, 0.62, 0.63] {
        let view = model.render([640, 760], vec2(angle, 0.), None);
        let mut specks = 0;
        for row in view.pixels.as_chunks::<640>().0 {
            for group in row.windows(3) {
                let gold = |c: Color32| c.r() > 150 && c.b() < 125;
                let mid = group[1];
                if gold(group[0]) && gold(group[2]) && mid.r() < 125 && mid.a() == 255 {
                    specks += 1;
                }
            }
        }
        assert!(
            specks < 12,
            "{specks} single-pixel gaps in the plating at {angle}"
        );
    }
}
