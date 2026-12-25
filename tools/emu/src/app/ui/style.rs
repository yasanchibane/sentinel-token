// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

mod icons;
use super::egui::{self, *};
pub(super) use icons::{Icon, icon};

const fn rgb(n: u32) -> Color32 {
    let [_, r, g, b] = n.to_be_bytes();
    Color32::from_rgb(r, g, b)
}
pub(super) const BG: Color32 = rgb(0x1b1c1c);
pub(super) const SIDE: Color32 = rgb(0x202121);
pub(super) const HEAD: Color32 = rgb(0x242525);
pub(super) const BAR: Color32 = rgb(0x262727);
pub(super) const FIELD: Color32 = rgb(0x171818);
pub(super) const EDIT: Color32 = rgb(0x272828);
pub(super) const RAISED: Color32 = rgb(0x282929);
pub(super) const LINE: Color32 = rgb(0x343535);
pub(super) const BORDER: Color32 = rgb(0x444745);
pub(super) const INK: Color32 = rgb(0xe7e8e5);
pub(super) const SUB: Color32 = rgb(0xa9adaa);
pub(super) const MUTED: Color32 = rgb(0x909590);
pub(super) const BLUE: Color32 = rgb(0x8db9dc);
pub(super) const GOOD: Color32 = rgb(0x86c9a7);
pub(super) const AMBER: Color32 = rgb(0xe8b56c);
pub(super) const BAD: Color32 = rgb(0xeb9a96);
pub(super) const PRIMARY: Color32 = rgb(0x8ebadd);
pub(super) const PICK: Color32 = rgb(0x273949);
pub(super) const ALERT: Color32 = rgb(0x332d23);
pub(super) const RED_LINE: Color32 = rgb(0x382a29);
pub(super) const GREEN_LINE: Color32 = rgb(0x23332a);

pub(super) const VIOLET: Color32 = rgb(0xc0a1df);
pub(super) const TEAL: Color32 = rgb(0x7dcaca);
pub(super) const ON_ACTION: Color32 = rgb(0x13202b);

pub(super) fn palette(dark: bool, role: Color32) -> Color32 {
    if dark {
        return role;
    }
    rgb(match role {
        BG => 0xfafcfe,
        SIDE => 0xffffff,
        HEAD => 0xf3f6fa,
        BAR => 0xf5f8fc,
        FIELD => 0xeff4f9,
        EDIT => 0xf2f6fb,
        RAISED => 0xf7f9fc,
        LINE => 0xdde4ec,
        BORDER => 0xc4ced8,
        INK => 0x172636,
        SUB => 0x485a6d,
        MUTED => 0x586b7d,
        BLUE => 0x095baf,
        GOOD => 0x167153,
        VIOLET => 0x765291,
        TEAL => 0x157578,
        AMBER => 0x88510e,
        BAD => 0xa33841,
        PRIMARY => 0x1168c5,
        PICK => 0xe4effc,
        ALERT => 0xfff3d9,
        RED_LINE => 0xffeded,
        GREEN_LINE => 0xddf7e9,
        ON_ACTION => 0xffffff,
        _ => return role,
    })
}
pub(super) fn tone(ui: &Ui, role: Color32) -> Color32 {
    palette(ui.visuals().dark_mode, role)
}

pub(super) fn configure(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let paths = if cfg!(target_os = "macos") {
        [
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/Menlo.ttc",
        ]
    } else if cfg!(windows) {
        [
            "C:/Windows/Fonts/segoeui.ttf",
            "C:/Windows/Fonts/consola.ttf",
        ]
    } else {
        [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        ]
    };
    for (name, family, path) in [
        ("system", FontFamily::Proportional, paths[0]),
        ("code", FontFamily::Monospace, paths[1]),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.into(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, name.into());
        }
    }
    let strong = FontFamily::Name("Geist Semibold".into());
    fonts.families.insert(
        strong.clone(),
        fonts.families[&FontFamily::Proportional].clone(),
    );
    for (name, family, bytes) in [
        (
            "Geist",
            FontFamily::Proportional,
            include_bytes!("assets/Geist.ttf").as_slice(),
        ),
        (
            "Geist Mono",
            FontFamily::Monospace,
            include_bytes!("assets/GeistMono.ttf").as_slice(),
        ),
        (
            "Geist Semibold",
            strong,
            include_bytes!("assets/Geist-SemiBold.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, name.into());
    }
    ctx.set_fonts(fonts);
    for theme in [Theme::Light, Theme::Dark] {
        ctx.style_mut_of(theme, |s| {
            let color = |role| palette(theme == Theme::Dark, role);
            s.animation_time = 0.;
            s.text_styles.insert(TextStyle::Body, body());
            s.text_styles.insert(TextStyle::Button, body());
            s.text_styles.insert(TextStyle::Heading, title());
            s.text_styles.insert(TextStyle::Monospace, mono());
            s.text_styles.insert(TextStyle::Small, small());
            s.spacing.item_spacing = vec2(8., 8.);
            s.spacing.interact_size.y = 26.;
            s.spacing.button_padding = vec2(10., 5.);
            s.spacing.icon_width = 14.;
            s.spacing.icon_width_inner = 8.;
            s.spacing.icon_spacing = 6.;
            s.spacing.scroll = egui::style::ScrollStyle::thin();
            let v = &mut s.visuals;
            v.panel_fill = color(BG);
            v.window_fill = color(BG);
            v.window_corner_radius = CornerRadius::same(15);
            s.spacing.window_margin = Margin::same(22);
            s.spacing.menu_margin = Margin::same(8);
            v.extreme_bg_color = color(FIELD);
            v.faint_bg_color = color(HEAD);
            v.selection.bg_fill = color(PICK);
            v.selection.stroke = Stroke::new(1_f32, color(BLUE));
            v.hyperlink_color = color(BLUE);
            v.error_fg_color = color(BAD);
            v.warn_fg_color = color(AMBER);
            v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, color(LINE));
            v.widgets.noninteractive.fg_stroke = Stroke::new(1_f32, color(INK));
            for (a, fill, edge) in [
                (&mut v.widgets.inactive, color(RAISED), color(BORDER)),
                (&mut v.widgets.hovered, color(PICK), color(MUTED)),
                (&mut v.widgets.active, color(BORDER), color(BLUE)),
                (&mut v.widgets.open, color(PICK), color(BORDER)),
            ] {
                a.bg_fill = fill;
                a.weak_bg_fill = fill;
                a.bg_stroke = Stroke::new(1_f32, edge);
                a.fg_stroke = Stroke::new(1_f32, color(INK));
                a.corner_radius = CornerRadius::same(7);
                a.expansion = 0.;
            }
        });
    }
}
pub(super) fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Geist Semibold".into()))
}
pub(super) fn body() -> FontId {
    FontId::proportional(14.)
}
pub(super) fn title() -> FontId {
    FontId::proportional(24.)
}
pub(super) fn small() -> FontId {
    FontId::proportional(13.)
}
pub(super) fn mono() -> FontId {
    FontId::monospace(13.)
}
pub(super) fn fill(ui: &Ui, r: Rect, c: Color32) {
    ui.painter().rect_filled(r, 0, tone(ui, c));
}
pub(super) fn line(ui: &Ui, r: Rect) {
    fill(
        ui,
        Rect::from_min_size(r.left_bottom() - vec2(0., 1.), vec2(r.width(), 1.)),
        LINE,
    );
}
pub(super) fn vertical(ui: &Ui, r: Rect) {
    fill(
        ui,
        Rect::from_min_size(r.right_top() - vec2(1., 0.), vec2(1., r.height())),
        LINE,
    );
}
pub(super) fn band(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover())
        .0
}
pub(super) fn inset(r: Rect, x: f32) -> Rect {
    r.shrink2(vec2(x, 0.))
}
pub(super) fn cell(r: Rect, x: f32, w: f32) -> Rect {
    Rect::from_min_size(r.min + vec2(x, 0.), vec2(w.max(1.), r.height()))
}
pub(super) fn child(ui: &mut Ui, id: impl std::hash::Hash, r: Rect) -> Ui {
    let mut area = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(r)
            .layout(Layout::top_down(Align::Min)),
    );
    area.set_clip_rect(r.intersect(ui.clip_rect()));
    area.spacing_mut().item_spacing.y = 0.;
    area
}
pub(super) fn label(ui: &Ui, r: Rect, s: impl AsRef<str>, font: FontId, color: Color32) -> f32 {
    let color = tone(ui, color);
    let mut job = egui::text::LayoutJob::simple_singleline(s.as_ref().to_owned(), font, color);
    job.wrap.max_width = r.width().max(1.);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let sz = galley.size();
    ui.painter()
        .galley(r.left_center() - vec2(0., sz.y / 2.), galley, color);
    sz.x
}
pub(super) fn right(ui: &Ui, r: Rect, text: &str, color: Color32) {
    ui.painter().text(
        r.right_center(),
        Align2::RIGHT_CENTER,
        text,
        small(),
        tone(ui, color),
    );
}
pub(super) fn header(ui: &Ui, r: Rect, name: &str) {
    fill(ui, r, HEAD);
    line(ui, r);
    label(ui, inset(r, 16.), name, body(), INK);
}
pub(super) fn click(ui: &mut Ui, r: Rect, id: impl std::hash::Hash, name: &str) -> Response {
    let res = ui
        .interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, res.enabled(), name));
    res
}
pub(super) fn outline(ui: &Ui, r: Rect, c: Color32) {
    ui.painter()
        .rect_stroke(r, 7, Stroke::new(1_f32, tone(ui, c)), StrokeKind::Inside);
}

pub(super) fn combo(id: &str, width: f32, text: &str) -> ComboBox {
    ComboBox::from_id_salt(id)
        .width(width)
        .truncate()
        .selected_text(text)
        .icon(|ui, rect, _, open| {
            icon(ui, rect.center(), Icon::Down, if open { BLUE } else { SUB });
        })
}

// A placed widget fills its allocation. Leave the row's divider outside it.
pub(super) fn field_rect(row: Rect, width: f32) -> Rect {
    let field = super::tail(row, width.min(row.width()));
    Rect::from_center_size(field.center(), vec2(field.width(), field.height().min(34.)))
}

pub(super) fn dropdown(
    ui: &mut Ui,
    rect: Rect,
    id: &str,
    text: &str,
    options: impl FnOnce(&mut Ui),
) {
    ui.place(rect, |ui: &mut Ui| {
        ui.spacing_mut().interact_size.y = rect.height();
        combo(id, rect.width(), text)
            .show_ui(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.;
                ui.spacing_mut().interact_size.y = 30.;
                ui.with_layout(Layout::top_down_justified(Align::Min), options);
            })
            .response
    });
}

pub(super) fn button(ui: &mut Ui, r: Rect, name: &str, symbol: Icon) -> Response {
    control(ui, r, name, symbol, RAISED)
}
pub(super) fn control(ui: &mut Ui, r: Rect, name: &str, symbol: Icon, bg: Color32) -> Response {
    let res = click(ui, r, name, name);
    let light = matches!(bg, PRIMARY | AMBER | BAD);
    let fg = if light {
        ON_ACTION
    } else if bg == Color32::TRANSPARENT {
        SUB
    } else {
        INK
    };
    let hot = res.hovered() || res.has_focus();
    let p = ui.painter();
    let t = motion(ui, res.id, hot);
    let base = tone(ui, bg).lerp_to_gamma(
        if light {
            tone(ui, bg).gamma_multiply(0.9)
        } else {
            tone(ui, PICK)
        },
        t,
    );
    p.rect_filled(r, 7, base);
    if res.has_focus() {
        outline(ui, r, BLUE);
    } else if !light && bg != Color32::TRANSPARENT {
        outline(ui, r, if hot { MUTED } else { BORDER });
    }
    if name.is_empty() {
        icon(ui, r.center(), symbol, fg);
        return res;
    }
    let f = if light { strong(13.) } else { small() };
    let width = p.layout_no_wrap(name.into(), f.clone(), fg).size().x;
    let dx = if symbol == Icon::None { 0. } else { 21. };
    let mut x = ((r.width() - width - dx) * 0.5).max(0.);
    if matches!(symbol, Icon::Folder | Icon::Add) && r.width() > 138. {
        x = 12.;
    }
    if dx > 0. {
        icon(ui, r.left_center() + vec2(x + 7., 0.), symbol, fg);
    }
    label(ui, cell(r, x + dx, r.width() - x - dx), name, f, fg);
    res
}
pub(super) fn link(ui: &mut Ui, r: Rect, name: &str) -> bool {
    let res = click(ui, r, name, name);
    let color = if res.hovered() { INK } else { BLUE };
    right(ui, cell(r, 0., r.width() - 18.), name, color);
    icon(ui, r.right_center() - vec2(5., 0.), Icon::Next, color);
    if res.has_focus() {
        outline(ui, r, BLUE);
    }
    res.clicked()
}
pub(super) fn input(ui: &mut Ui, r: Rect, text: &mut String, hint: &str) -> Response {
    ui.place(
        r,
        TextEdit::singleline(text)
            .hint_text(hint)
            .min_size(r.size())
            .desired_width(r.width() - 16.)
            .margin(egui::Margin::symmetric(8, 7)),
    )
}
pub(super) fn dialog(ctx: &Context, id: impl std::hash::Hash) -> Modal {
    Modal::new(Id::new(id))
        .frame(
            Frame::window(&ctx.style())
                .inner_margin(Margin::symmetric(24, 18))
                .corner_radius(16),
        )
        .backdrop_color(Color32::from_rgba_unmultiplied(11, 15, 21, 115))
}
pub(super) fn modal_title(ui: &mut Ui, name: &str) -> bool {
    let head = band(ui, 38.);
    label(
        ui,
        cell(head, 0., head.width() - 38.),
        name,
        strong(20.),
        INK,
    );
    let close_rect = super::tail(head, 32.);
    let close = tool(
        &mut child(ui, "modal-title", head),
        close_rect,
        "Close",
        Icon::Close,
    )
    .clicked();
    let border = band(ui, 1.);
    line(ui, border.expand2(vec2(24., 0.)));
    close
}
pub(super) fn tool(ui: &mut Ui, r: Rect, name: &str, glyph: Icon) -> Response {
    let res = click(ui, r, name, name);
    if res.hovered() {
        ui.painter().rect_filled(r, 6, tone(ui, RAISED));
    }
    if res.has_focus() {
        outline(ui, r, BLUE);
    }
    icon(
        ui,
        r.center(),
        glyph,
        if res.hovered() { BLUE } else { SUB },
    );
    res.on_hover_text(name)
}

pub(super) fn tabs<T: Copy + PartialEq>(
    ui: &mut Ui,
    r: Rect,
    active: &mut T,
    choices: &[(T, &str)],
) {
    line(ui, r);
    let mut x = 0.;
    for &(tab, name) in choices {
        let w = ui
            .painter()
            .layout_no_wrap(name.into(), small(), INK)
            .size()
            .x;
        let a = cell(r, x, w);
        let res = click(ui, a, name, name);
        if res.clicked() {
            *active = tab;
        }
        if res.has_focus() {
            outline(ui, a, BLUE);
        }
        let current = *active == tab;
        if current {
            fill(ui, super::footer(a, 2.), BLUE);
        }
        label(
            ui,
            a,
            name,
            small(),
            if current {
                BLUE
            } else if res.hovered() {
                INK
            } else {
                SUB
            },
        );
        x += w + 22.;
    }
}
pub(super) fn motion(ui: &Ui, id: Id, active: bool) -> f32 {
    if ui.style().animation_time == 0. {
        return f32::from(active);
    }
    ui.ctx().animate_bool(id, active)
}

pub(super) fn switch(ui: &mut Ui, r: Rect, name: &str, on: &mut bool) {
    let res = click(ui, r, name, name);
    if res.clicked() {
        *on = !*on;
    }
    let track = Rect::from_center_size(r.right_center() - vec2(17., 0.), vec2(34., 20.));
    let t = motion(ui, res.id, *on);
    ui.painter()
        .rect_filled(track, 10, tone(ui, HEAD).lerp_to_gamma(tone(ui, BLUE), t));
    ui.painter().rect_stroke(
        track,
        10,
        Stroke::new(
            1_f32,
            tone(
                ui,
                if res.has_focus() || res.hovered() {
                    BLUE
                } else {
                    BORDER
                },
            ),
        ),
        StrokeKind::Inside,
    );
    ui.painter().circle_filled(
        track.center() + vec2(14. * t - 7., 0.),
        6.,
        tone(ui, if *on { ON_ACTION } else { SUB }),
    );
    label(ui, super::cell(r, 0., r.width() - 45.), name, body(), INK);
}
pub(super) fn counter(ui: &Ui, r: Rect, text: &str) {
    let h = Rect::from_center_size(r.center(), vec2(r.width(), 21.));
    ui.painter().rect_filled(h, 5, tone(ui, HEAD));
    ui.painter().text(
        h.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::monospace(11.5),
        tone(ui, SUB),
    );
}
pub(super) fn selected(ui: &Ui, r: Rect, res: &Response, active: bool) {
    if active {
        fill(ui, r, PICK);
        fill(ui, cell(r, 0., 2.), BLUE);
    } else if res.hovered() {
        fill(ui, r, RAISED);
    }
    if res.has_focus() {
        outline(ui, r, BLUE);
    }
}
