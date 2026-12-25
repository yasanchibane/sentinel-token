// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn touches_cover_every_pixel_in_a_scaled_or_native_frame() {
    for scale in [0.5, 1.0, 1.5, 2.0] {
        let r = Rect::from_min_size(egui::pos2(21., 41.), vec2(240., 320.) * scale);
        assert_eq!(point(r, r.min), [0, 0]);
        assert_eq!(point(r, r.center()), [120, 160]);
        assert_eq!(point(r, r.max), [239, 319]);
        assert_eq!(point(r, r.right_top()), [239, 0]);
        assert_eq!(point(r, r.left_bottom()), [0, 319]);
    }
}

#[test]
fn stopped_owner_never_advertises_the_last_live_attachment() {
    let mut device = Device::new("one".into());
    device.status = json!({"name":"one","process":false,"ready":true,"usb":true,"attachment":2,
        "backend":"native","transport":"usbip","panel":false,"record":"/old",
        "series":{"count":10,"completed":4}});
    let ctx = egui::Context::default();
    configure(&ctx);
    let frame = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            show(
                ui,
                &mut device,
                Rect::from_min_size(egui::Pos2::ZERO, vec2(1200., 872.)),
                Preferences::default(),
                false,
            );
        });
    });
    let text = frame
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.galley.text()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(text.contains(&"Stopped"), "{text:?}");
    assert!(
        !text.iter().any(
            |s| s.contains("attached") || matches!(*s, "Active" | "4 / 10" | "Manual presence")
        ),
        "{text:?}"
    );
}

#[test]
fn rom_keeps_the_board_visible_and_never_prompts_for_a_touch() {
    let ctx = egui::Context::default();
    configure(&ctx);
    for (board, caption) in [
        ("default", "Token2 Pico"),
        (profile::DISPLAY, "RP2350-Touch-LCD-2.8"),
    ] {
        for view in [View::Focus, View::Workbench] {
            let mut device = Device::new("virtual".into());
            device.status = json!({"name":"lab","process":true,"backend":"picoem","bootloader":true,
                "build":{"board":board},"panel":false,"host":false,"export_port":2345,"actions":["power-cycle"]});
            let frame = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    show(
                        ui,
                        &mut device,
                        Rect::from_min_size(egui::Pos2::ZERO, vec2(940., 556.)),
                        Preferences {
                            view,
                            pico: true,
                            ..Default::default()
                        },
                        false,
                    );
                });
            });
            let has = |value: &str| {
                frame.shapes.iter().any(
                    |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains(value)),
                )
            };
            assert!(has(caption), "Missing BOOTSEL board {caption}");
            assert!(has("BOOTSEL") && has("127.0.0.1:2345"));
            assert!(
                has("100%") && has("Rotate"),
                "Missing BOOTSEL view controls"
            );
            assert!(!has("Click BOOT") && !has("LED") && !has("Waiting for display"));
            assert!(!has("Press BOOT") && !has("Ready for requests") && !device.busy());
            if view == View::Focus {
                assert!(has("Restart firmware"));
            }
        }
    }
}
