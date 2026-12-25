// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Icon {
    None,
    Mark,
    Lock,
    Pointer,
    Touch,
    Card,
    Hash,
    Clock,
    List,
    Test,
    Down,
    Minus,
    Expand,
    Keyboard,
    Gear,
    Arrow,
    Back,
    Forward,
    Pause,
    Add,
    Folder,
    Key,
    Display,
    Refresh,
    More,
    Run,
    Link,
    Unlink,
    Record,
    Copy,
    Check,
    Alert,
    Next,
    Window,
    Chip,
    Focus,
    Workbench,
    Timeline,
    Settings,
    Light,
    Dark,
    Profiles,
    Close,
    Board,
    Usb,
}
pub(in super::super) fn icon(ui: &Ui, at: Pos2, i: Icon, c: Color32) {
    let p = ui.painter();
    let c = tone(ui, c);
    let edge = Stroke::new(1.4_f32, c);
    let a = |x, y| at + vec2(x, y);
    let path = |pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| a(x, y)).collect(),
            edge,
        ));
    };
    match i {
        Icon::None => (),
        Icon::Mark => {
            for dx in [-3., 4.] {
                p.add(Shape::line(
                    (0..=14)
                        .map(|k| {
                            a(
                                dx - 2.2 * (1. - ((k as f32 - 7.) / 7.).powi(2)),
                                k as f32 - 7.,
                            )
                        })
                        .collect(),
                    Stroke::new(3.2_f32, c),
                ));
            }
        }
        Icon::Lock => {
            p.rect_stroke(
                Rect::from_center_size(a(0., 2.5), vec2(12., 9.)),
                2,
                edge,
                StrokeKind::Inside,
            );
            path(&[
                (-3., -2.),
                (-3., -5.),
                (-1., -7.),
                (1., -7.),
                (3., -5.),
                (3., -2.),
            ]);
            p.circle_filled(a(0., 2.), 0.9, c);
        }
        Icon::Pointer => {
            path(&[(-3., -3.), (7., 1.), (2., 2.), (0., 7.), (-3., -3.)]);
            for x in [-1., 1.] {
                path(&[(-3. + x * 3., -3.), (-3. + x * 5., -3.)]);
                path(&[(-3., -3. + x * 3.), (-3., -3. + x * 5.)]);
            }
            path(&[(-6., -6.), (-7.5, -7.5)]);
        }
        Icon::Touch => path(&[
            (-3., 2.),
            (-3., -6.),
            (-2., -7.),
            (-1., -6.),
            (-1., -1.),
            (2., -1.),
            (6., 1.),
            (6., 4.),
            (4., 7.),
            (-2., 7.),
            (-7., 2.),
            (-6., 1.),
            (-3., 2.),
        ]),
        Icon::Card => {
            p.rect_stroke(
                Rect::from_center_size(at, vec2(14., 11.)),
                2,
                edge,
                StrokeKind::Inside,
            );
            path(&[(-6., -2.), (6., -2.)]);
        }
        Icon::Hash => {
            for x in [-2.5, 2.5] {
                path(&[(x + 1., -6.), (x - 1., 6.)]);
                path(&[(-6., x), (6., x)]);
            }
        }
        Icon::List => {
            for y in [-5., 0., 5.] {
                path(&[(-3., y), (6., y)]);
                p.circle_filled(a(-6., y), 0.9, c);
            }
        }
        Icon::Clock => {
            p.circle_stroke(at, 6., edge);
            path(&[(0., -3.), (0., 0.), (3., 2.)]);
        }
        Icon::Test => {
            path(&[(-3., -6.), (3., -6.)]);
            path(&[
                (-2., -6.),
                (-2., -1.),
                (-6., 5.),
                (-5., 6.),
                (5., 6.),
                (6., 5.),
                (2., -1.),
                (2., -6.),
            ]);
            path(&[(-4., 2.), (4., 2.)]);
        }
        Icon::Down => path(&[(-5., -2.), (0., 3.), (5., -2.)]),
        Icon::Minus => path(&[(-5., 0.), (5., 0.)]),
        Icon::Expand => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    path(&[(x * 3., y * 6.), (x * 6., y * 6.), (x * 6., y * 3.)]);
                }
            }
        }
        Icon::Keyboard => {
            p.rect_stroke(
                Rect::from_center_size(at, vec2(15., 11.)),
                2,
                edge,
                StrokeKind::Inside,
            );
            for x in [-4., -1.3, 1.3, 4.] {
                p.circle_filled(a(x, -1.7), 0.65, c);
            }
            path(&[(-3., 2.), (3., 2.)]);
        }
        Icon::Gear => {
            p.circle_stroke(at, 2.3, edge);
            p.add(Shape::closed_line(
                (0..32)
                    .map(|i| {
                        at + Vec2::angled((i as f32 + 0.5) * std::f32::consts::TAU / 32.)
                            * if i % 4 == 0 || i % 4 == 3 { 7. } else { 5.5 }
                    })
                    .collect(),
                edge,
            ));
        }
        Icon::Arrow => {
            path(&[(-6., 0.), (6., 0.)]);
            path(&[(1., -5.), (6., 0.), (1., 5.)]);
        }
        Icon::Back | Icon::Forward => {
            let s = if i == Icon::Back { -1. } else { 1. };
            path(&[(-6. * s, -6.), (3. * s, 0.), (-6. * s, 6.), (-6. * s, -6.)]);
            path(&[(6. * s, -6.), (6. * s, 6.)]);
        }
        Icon::Pause => {
            for x in [-2.5, 2.5] {
                path(&[(x, -5.), (x, 5.)]);
            }
        }
        Icon::Chip => {
            for size in [11., 5.] {
                p.rect_stroke(
                    Rect::from_center_size(at, vec2(size, size)),
                    1,
                    edge,
                    StrokeKind::Inside,
                );
            }
            for d in [-3., 0., 3.] {
                for side in [-1., 1.] {
                    path(&[(side * 5., d), (side * 7., d)]);
                    path(&[(d, side * 5.), (d, side * 7.)]);
                }
            }
        }
        Icon::Window | Icon::Workbench | Icon::Board => {
            p.rect_stroke(
                Rect::from_center_size(at, vec2(14., 13.)),
                2,
                edge,
                StrokeKind::Inside,
            );
            match i {
                Icon::Window => {
                    path(&[(-6., -2.), (6., -2.)]);
                    for x in [-4., -1.] {
                        p.circle_filled(a(x, -4.), 0.65, c);
                    }
                }
                Icon::Board => {
                    for side in [-1., 1.] {
                        p.circle_stroke(a(side * 3., side * 2.), 1.4, edge);
                        path(&[
                            (side * 1.6, side * 2.),
                            (-side * 3., side * 2.),
                            (-side * 3., side * 6.),
                        ]);
                    }
                }
                _ => path(&[(-2., -6.), (-2., 6.)]),
            }
        }
        Icon::Focus => {
            p.circle_stroke(at, 2.4, edge);
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    path(&[(3. * x, 6. * y), (6. * x, 6. * y), (6. * x, 3. * y)]);
                }
            }
        }
        Icon::Timeline => {
            for (x, y) in [(-6., -5.), (-3., 0.), (0., 5.)] {
                path(&[(x, y), (x + 7., y)]);
            }
        }
        Icon::Settings => {
            for (x, y) in [(-2., -4.), (2., 0.), (-3., 4.)] {
                path(&[(-6., y), (6., y)]);
                path(&[(x, y - 1.5), (x, y + 1.5)]);
            }
        }
        Icon::Light => {
            p.circle_stroke(at, 3., edge);
            for j in 0..8 {
                let dir = Vec2::angled(j as f32 * std::f32::consts::FRAC_PI_4);
                p.line_segment([at + dir * 5., at + dir * 7.], edge);
            }
        }
        Icon::Dark => path(&[
            (0., -6.),
            (-4., -5.),
            (-6., -1.),
            (-5., 3.),
            (-2., 6.),
            (3., 6.),
            (6., 2.),
            (2., 2.),
            (-1., -1.),
            (0., -6.),
        ]),
        Icon::Profiles => {
            path(&[(-7., -3.), (0., -6.), (7., -3.), (0., 0.), (-7., -3.)]);
            for y in [0., 3.] {
                path(&[(-7., y), (0., y + 3.), (7., y)]);
            }
        }
        Icon::Close => {
            path(&[(-5., -5.), (5., 5.)]);
            path(&[(-5., 5.), (5., -5.)]);
        }
        Icon::Usb => {
            path(&[(-5., 5.), (5., -5.), (2., -5.)]);
            path(&[(5., -5.), (5., -2.)]);
            path(&[(-3., 3.), (-3., -2.), (-1., -4.)]);
            path(&[(-1., 1.), (3., 1.), (5., -1.)]);
            p.circle_stroke(a(-5., 5.), 1., edge);
        }

        Icon::Add => {
            path(&[(-5., 0.), (5., 0.)]);
            path(&[(0., -5.), (0., 5.)]);
        }
        Icon::Folder => path(&[
            (-6., -4.),
            (-2., -4.),
            (0., -2.5),
            (6., -2.5),
            (6., 5.),
            (-6., 5.),
            (-6., -4.),
        ]),
        Icon::Key => {
            p.circle_stroke(a(-3., -3.), 2.5, edge);
            path(&[(-1., -1.), (5., 5.), (6., 4.)]);
            path(&[(2., 2.), (4., 0.)]);
        }
        Icon::Display => {
            p.rect_stroke(
                Rect::from_center_size(at, vec2(10., 13.)),
                2,
                edge,
                StrokeKind::Inside,
            );
            path(&[(-2., 4.), (2., 4.)]);
        }
        Icon::Refresh => {
            p.add(Shape::line(
                (0..=23)
                    .map(|k| at + Vec2::angled(0.25 + k as f32 * 0.215) * 5.5)
                    .collect(),
                edge,
            ));
            path(&[(4., -6.), (4., -2.), (0., -2.)]);
        }
        Icon::Run => path(&[(-4., -6.), (5., 0.), (-4., 6.), (-4., -6.)]),
        Icon::More => {
            for x in [-5., 0., 5.] {
                p.circle_filled(a(x, 0.), 1., c);
            }
        }
        Icon::Record => {
            p.circle_stroke(at, 5., edge);
        }
        Icon::Alert => {
            path(&[(0., -6.), (6., 5.), (-6., 5.), (0., -6.)]);
            path(&[(0., -2.), (0., 1.)]);
            p.circle_filled(a(0., 3.), 0.7, c);
        }
        Icon::Copy => {
            for n in [-1.5, 1.5] {
                p.rect_stroke(
                    Rect::from_center_size(a(n, n), vec2(8., 9.)),
                    1,
                    edge,
                    StrokeKind::Inside,
                );
            }
        }
        Icon::Link | Icon::Unlink => {
            path(&[(-6., 3.), (-3., 6.), (-1., 4.)]);
            path(&[(1., -4.), (3., -6.), (6., -3.)]);
            if i == Icon::Unlink {
                path(&[(-5., -5.), (5., 5.)]);
            } else {
                path(&[(-3., 3.), (3., -3.)]);
            }
        }
        Icon::Check => path(&[(-5., 0.), (-2., 3.), (5., -4.)]),
        Icon::Next => path(&[(-2., -4.), (2., 0.), (-2., 4.)]),
    }
}
