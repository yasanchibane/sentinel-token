// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use std::io::{Cursor, Read};
use std::sync::OnceLock;

type Point = [f32; 3];

struct Face {
    corners: [usize; 3],
    paint: [u8; 4],
}
struct Mesh {
    points: Vec<Point>,
    faces: Vec<Face>,
}

pub(super) struct Model {
    name: &'static str,
    size: [usize; 2],
    mesh: OnceLock<Mesh>,
    textures: [OnceLock<egui::ColorImage>; 2],
    scale: f32,
}

fn sample(tex: &egui::ColorImage, x: f32, y: f32) -> Color32 {
    let x = (x - 0.5).clamp(0., (tex.width() - 1) as f32);
    let y = (y - 0.5).clamp(0., (tex.height() - 1) as f32);
    let (i, j) = (x as usize, y as usize);
    let right = (i + 1).min(tex.width() - 1);
    let row = |k| tex[(i, k)].lerp_to_gamma(tex[(right, k)], x - i as f32);
    row(j).lerp_to_gamma(row((j + 1).min(tex.height() - 1)), y - j as f32)
}

// The PCB mesh extrudes each laminate separately. A plated through-hole
// also has a full-height barrel exactly on those walls. Keep only the outer
// wall where it spans the others, before projecting into floating-point depth.
fn exposed(vertices: &[[i16; 3]], faces: &mut Vec<Face>) {
    let wall = |f: &Face| {
        let mut xy = f.corners.map(|i| [vertices[i][0], vertices[i][1]]);
        xy.sort_unstable();
        if xy[0] == xy[2] || (xy[0] != xy[1] && xy[1] != xy[2]) {
            return None;
        }
        let mut z = f.corners.map(|i| vertices[i][2]);
        z.sort_unstable();
        Some(([xy[0], xy[2]], (z[0], z[2])))
    };
    let mut spans = std::collections::HashMap::new();
    for (edge, span) in faces.iter().filter_map(wall) {
        spans.entry(edge).or_insert_with(Vec::new).push(span);
    }
    faces.retain(|f| {
        wall(f).is_none_or(|(edge, (low, high))| {
            !spans[&edge]
                .iter()
                .any(|&(a, b)| a <= low && high <= b && (a < low || high < b))
        })
    });
}

impl Model {
    pub fn get(kind: Kind) -> &'static Self {
        static CACHE: [OnceLock<Model>; 3] = [const { OnceLock::new() }; 3];
        CACHE[kind as usize].get_or_init(|| {
            let (name, size, scale) = match kind {
                Kind::Display => ("lcd", [728, 1050], 14.),
                Kind::One => ("one", [532, 1008], 28.),
                Kind::Pico => ("pico", [416, 1376], 32.),
            };
            Self {
                name,
                size,
                scale,
                mesh: OnceLock::new(),
                textures: Default::default(),
            }
        })
    }

    // Only immutable assets linked into the executable reach this decoder.
    fn unpack(file: &str) -> Vec<u8> {
        let mut archive = zip::ZipArchive::new(Cursor::new(
            include_bytes!("../assets/boards.zip").as_slice(),
        ))
        .expect("board assets");
        let mut bytes = Vec::new();
        archive
            .by_name(file)
            .expect("board part")
            .read_to_end(&mut bytes)
            .expect("board data");
        bytes
    }

    // The locked view needs just one face. Defer the mesh until the first rotation.
    fn face(&self, rear: bool) -> &egui::ColorImage {
        self.textures[usize::from(rear)].get_or_init(|| {
            let suffix = if rear { "Back" } else { "" };
            egui::ColorImage::from_rgba_unmultiplied(
                self.size,
                &Self::unpack(&format!("{}{suffix}.rgba", self.name)),
            )
        })
    }

    fn mesh(&self) -> &Mesh {
        self.mesh.get_or_init(|| {
            let mesh = Self::unpack(self.name);
            let count = u32::from_le_bytes(mesh[..4].try_into().unwrap()) as usize;
            let (vertices, faces) = mesh[8..].split_at(6 * count);
            let word = |a: &[u8]| u16::from_le_bytes([a[0], a[1]]);
            let vertices: Vec<_> = vertices
                .as_chunks::<6>()
                .0
                .iter()
                .map(|p| [0, 2, 4].map(|i| word(&p[i..]) as i16))
                .collect();
            let mut faces = faces
                .as_chunks::<10>()
                .0
                .iter()
                .map(|f| Face {
                    corners: [0, 2, 4].map(|i| usize::from(word(&f[i..]))),
                    paint: f[6..].try_into().unwrap(),
                })
                .collect();
            exposed(&vertices, &mut faces);
            let points = vertices
                .into_iter()
                .map(|p| p.map(|x| f32::from(x) / 500.))
                .collect();
            Mesh { points, faces }
        })
    }

    pub fn texture(&self, ctx: &egui::Context, rear: bool) -> egui::TextureHandle {
        let id = egui::Id::new(("board", self.size, rear));
        if let Some(t) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
            return t;
        }
        let tex = ctx.load_texture(
            "board",
            self.face(rear).clone(),
            egui::TextureOptions::LINEAR,
        );
        ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
        tex
    }

    pub fn render(
        &self,
        size: [usize; 2],
        angles: egui::Vec2,
        lcd: Option<&egui::ColorImage>,
    ) -> egui::ColorImage {
        let (s, c) = angles.x.sin_cos();
        let (v, u) = angles.y.sin_cos();
        let [w, h] = size;
        let mut image = egui::ColorImage::filled(size, Color32::TRANSPARENT);
        let mut extent = self.size.map(|n| n as f32 / (2. * self.scale));
        let mesh = self.mesh();
        let textures = [self.face(false), self.face(true)];
        let mut points: Vec<_> = mesh
            .points
            .iter()
            .map(|&[x, y, z]| {
                let z1 = c * z - s * x;
                let p = [c * x + s * z, u * y - v * z1, v * y + u * z1];
                for i in 0..2 {
                    extent[i] = extent[i].max(p[i].abs());
                }
                p
            })
            .collect();
        let scale = (w as f32 / extent[0]).min(h as f32 / extent[1]) * 0.47;
        for [x, y, _] in &mut points {
            *x = w as f32 * 0.5 + *x * scale;
            *y = h as f32 * 0.5 - *y * scale;
        }
        // Each strip owns its depth buffer. Never share writable pixels between workers.
        let paint = |first: usize, pixels: &mut [Color32]| {
            let end = first + pixels.len() / w;
            let mut depth = vec![f32::NEG_INFINITY; pixels.len()];
            for f in &mesh.faces {
                let [[x, y, z], [x1, y1, z1], [x2, y2, z2]] = f.corners.map(|i| points[i]);
                if y.min(y1).min(y2) >= end as f32 || y.max(y1).max(y2) < first as f32 {
                    continue;
                }
                let (dx, dy, dz, ex, ey, ez) = (x1 - x, y1 - y, z1 - z, x2 - x, y2 - y, z2 - z);
                let det = dx * ey - dy * ex;
                if det.abs() < 0.015 {
                    continue;
                }
                let bounds = |a: f32, b: f32, c: f32, max: usize| {
                    a.min(b).min(c).ceil() as usize..=(a.max(b).max(c) as usize).min(max - 1)
                };
                let xs = bounds(x, x1, x2, w);
                let [a, b, c] = f.corners.map(|i| mesh.points[i]);
                let rear = a[2] + b[2] + c[2] <= 0.;
                let tex = textures[usize::from(rear)];
                let nx = (dy * ez - dz * ey) * scale;
                let ny = (dz * ex - dx * ez) * scale;
                let light = 0.69
                    + 0.35 * (det - 0.36 * nx - 0.5 * ny).abs()
                        / (nx * nx + ny * ny + det * det).sqrt();
                let mix = (f.paint[3] as f32 - 130.).max(0.) / 125.;
                let sx = if rear { -self.scale } else { self.scale };
                let ys = bounds(y, y1, y2, end);
                for j in (*ys.start()).max(first)..=*ys.end() {
                    for i in xs.clone() {
                        let (px, py) = (i as f32 - x, j as f32 - y);
                        let u = (px * ey - py * ex) / det;
                        let v = (py * dx - px * dy) / det;
                        if u < -0.00001 || v < -0.00001 || u + v > 1.00001 {
                            continue;
                        }
                        let index = (j - first) * w + i;
                        let z = z + u * dz + v * ez;
                        if z < depth[index] {
                            continue;
                        }
                        depth[index] = z;
                        let coord = |k: usize| a[k] + u * (b[k] - a[k]) + v * (c[k] - a[k]);
                        let tx = coord(0) * sx + tex.width() as f32 * 0.5;
                        let ty = tex.height() as f32 * 0.5 - coord(1) * self.scale;
                        let sample = if mix <= 0. {
                            Color32::TRANSPARENT
                        } else if !rear
                            && self.size == [728, 1050]
                            && (62.0..666.).contains(&tx)
                            && (80.0..887.).contains(&ty)
                        {
                            lcd.map_or(Color32::BLACK, |panel| {
                                sample(
                                    panel,
                                    (tx - 62.) * panel.width() as f32 / 604.,
                                    (ty - 80.) * panel.height() as f32 / 807.,
                                )
                            })
                        } else {
                            sample(tex, tx, ty)
                        };
                        let channel = |k: usize| {
                            let base = f.paint[k] as f32 * light;
                            // Color32 is premultiplied. At drill edges the uncovered
                            // fraction shows the metal below the texture.
                            (base + mix * (sample[k] as f32 - base * sample.a() as f32 / 255.))
                                as u8
                        };
                        pixels[index] = Color32::from_rgb(channel(0), channel(1), channel(2));
                    }
                }
            }
        };
        let strips = if w * h < 300_000 {
            1
        } else {
            static THREADS: OnceLock<usize> = OnceLock::new();
            *THREADS
                .get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get().min(4)))
        };
        let rows = h.div_ceil(strips);
        std::thread::scope(|scope| {
            let mut chunks = image.pixels.chunks_mut(rows * w);
            if let Some(top) = chunks.next() {
                let paint = &paint;
                for (i, pixels) in chunks.enumerate() {
                    scope.spawn(move || paint((i + 1) * rows, pixels));
                }
                paint(0, top);
            }
        });
        image
    }
}
